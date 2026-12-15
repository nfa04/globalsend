//! Uses NetworkManager. Only one hotspot connection of this program exists at a time.

use super::{Credentials, Hosted, Hotspot};
use crate::{Error, ErrorKind};
use std::process::{Output, Stdio};
use std::sync::Mutex;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub const CONNECTION_NAME: &str = "globalsend-direct";
const VIRTUAL_AP: &str = "gs-ap0";
/// The zone NetworkManager puts shared connections in. It rejects incoming connections.
const FIREWALL_ZONE: &str = "nm-shared";

#[async_trait::async_trait]
pub trait Runner: Send + Sync + 'static {
    async fn run(
        &self,
        program: &str,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<Output>;
}

pub struct Processes;

#[async_trait::async_trait]
impl Runner for Processes {
    async fn run(
        &self,
        program: &str,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<Output> {
        let mut child = Command::new(program)
            .args(args)
            // The messages are matched, so they must not be translated.
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take()
            && let Some(input) = input
        {
            stdin.write_all(input.as_bytes()).await?;
        }
        child.wait_with_output().await
    }
}

#[derive(Default)]
struct Restore {
    /// The connection that was active before.
    previous: Option<String>,
    /// A virtual AP interface created so the primary Wi-Fi stays connected.
    virtual_ap: Option<String>,
    opened_port: Option<String>,
}

pub struct Linux<R = Processes> {
    runner: R,
    restore: Mutex<Restore>,
    concurrent_ap: std::sync::OnceLock<bool>,
}

impl Default for Linux {
    fn default() -> Self {
        Self::new(Processes)
    }
}

impl<R: Runner> Linux<R> {
    pub fn new(runner: R) -> Self {
        Self {
            runner,
            restore: Mutex::default(),
            concurrent_ap: std::sync::OnceLock::new(),
        }
    }

    #[cfg(test)]
    fn with_concurrent_ap(runner: R, concurrent: bool) -> Self {
        let lock = std::sync::OnceLock::new();
        let _ = lock.set(concurrent);
        Self {
            runner,
            restore: Mutex::default(),
            concurrent_ap: lock,
        }
    }

    async fn nmcli(&self, args: &[&str], input: Option<&str>) -> Result<Output, Error> {
        self.runner
            .run("nmcli", args, input)
            .await
            .map_err(|e| Error::with(ErrorKind::Hotspot, format!("nmcli: {e}")))
    }

    async fn wifi_device(&self) -> Result<String, Error> {
        let devices = self
            .nmcli(&["-t", "-f", "DEVICE,TYPE", "device"], None)
            .await?;
        String::from_utf8_lossy(&devices.stdout)
            .lines()
            .find_map(|line| line.strip_suffix(":wifi").map(str::to_owned))
            .ok_or_else(|| Error::with(ErrorKind::Hotspot, "No Wi-Fi adapter"))
    }

    async fn start_virtual_ap(
        &self,
        device: &str,
        credentials: &Credentials,
        properties: &[&str],
    ) -> Result<(), Error> {
        // Left over if the program was killed.
        let _ = self
            .runner
            .run("iw", &["dev", VIRTUAL_AP, "del"], None)
            .await;

        let created = self
            .runner
            .run(
                "iw",
                &["dev", device, "interface", "add", VIRTUAL_AP, "type", "__ap"],
                None,
            )
            .await
            .map_err(|e| Error::with(ErrorKind::Hotspot, format!("iw: {e}")))?;
        check(created)?;

        self.restore.lock().unwrap().virtual_ap = Some(VIRTUAL_AP.to_owned());
        self.delete().await?;
        let mut ap_props: Vec<String> = properties.iter().map(|s| (*s).to_owned()).collect();
        if let Some((band, channel)) = self.active_channel(device).await {
            ap_props.extend([
                "802-11-wireless.band".to_owned(),
                band.to_owned(),
                "802-11-wireless.channel".to_owned(),
                channel.to_string(),
            ]);
        }
        let ap_prop_refs: Vec<&str> = ap_props.iter().map(String::as_str).collect();
        let result = self.bring_up(VIRTUAL_AP, credentials, &ap_prop_refs).await;
        if result.is_err() {
            self.leave().await;
        }
        result
    }

    async fn active_channel(&self, device: &str) -> Option<(&'static str, u32)> {
        let info = self.runner.run("iw", &["dev", device, "info"], None).await.ok()?;
        if !info.status.success() {
            return None;
        }
        parse_iw_channel(&String::from_utf8_lossy(&info.stdout))
    }

    async fn remove_virtual_ap(&self) {
        let ap = self.restore.lock().unwrap().virtual_ap.take();
        if let Some(ap) = ap {
            let _ = self.runner.run("iw", &["dev", &ap, "del"], None).await;
        }
    }

    async fn activate(&self, credentials: &Credentials, properties: &[&str]) -> Result<(), Error> {
        let device = self.wifi_device().await?;

        let active = self
            .nmcli(
                &[
                    "-t",
                    "-f",
                    "UUID,DEVICE,NAME",
                    "connection",
                    "show",
                    "--active",
                ],
                None,
            )
            .await?;
        for line in String::from_utf8_lossy(&active.stdout).lines() {
            let mut fields = line.splitn(3, ':');
            if let (Some(uuid), Some(on), Some(name)) =
                (fields.next(), fields.next(), fields.next())
                && on == device
                && name != CONNECTION_NAME
            {
                self.restore.lock().unwrap().previous = Some(uuid.to_owned());
            }
        }

        // Left over if the program was killed.
        self.delete().await?;
        let result = self.bring_up(&device, credentials, properties).await;
        if result.is_err() {
            self.leave().await;
        }
        result
    }

    async fn bring_up(
        &self,
        ifname: &str,
        credentials: &Credentials,
        properties: &[&str],
    ) -> Result<(), Error> {
        let secured = !credentials.password.is_empty();
        let mut add = vec![
            "connection",
            "add",
            "type",
            "wifi",
            "ifname",
            ifname,
            "con-name",
            CONNECTION_NAME,
            "autoconnect",
            "no",
            "ssid",
            &credentials.ssid,
        ];
        add.extend_from_slice(properties);
        if secured {
            add.extend_from_slice(&["wifi-sec.key-mgmt", "wpa-psk"]);
        }
        check(self.nmcli(&add, None).await?)?;

        // The password goes through stdin, other users can see the arguments of a process.
        let mut up = vec!["--wait", "30", "connection", "up", "id", CONNECTION_NAME];
        let input =
            secured.then(|| format!("802-11-wireless-security.psk:{}\n", credentials.password));
        if secured {
            up.extend_from_slice(&["passwd-file", "/dev/stdin"]);
        }
        check(self.nmcli(&up, input.as_deref()).await?)
    }

    async fn delete(&self) -> Result<(), Error> {
        self.nmcli(&["connection", "delete", "id", CONNECTION_NAME], None)
            .await?;
        Ok(())
    }

    /// Returns the command to run manually if the port could not be opened.
    async fn open_firewall(&self, port: u16) -> Option<String> {
        let zone = format!("--zone={FIREWALL_ZONE}");
        let add = format!("--add-port={port}/tcp");
        // No firewalld, or it is not running.
        let state = self
            .runner
            .run("firewall-cmd", &["--state"], None)
            .await
            .ok()?;
        if !state.status.success() {
            return None;
        }
        // Not permanent, and gone after an hour in case the program is killed.
        let result = self
            .runner
            .run("firewall-cmd", &[&zone, &add, "--timeout=3600"], None)
            .await
            .ok()?;
        if result.status.success() {
            self.restore.lock().unwrap().opened_port = Some(format!("{port}/tcp"));
            return None;
        }
        tracing::warn!(
            "Could not open the firewall: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        Some(format!("sudo firewall-cmd {zone} {add}"))
    }
}

#[async_trait::async_trait]
impl<R: Runner> Hotspot for Linux<R> {
    fn can_host(&self) -> bool {
        true
    }

    fn can_host_concurrently(&self) -> bool {
        *self.concurrent_ap.get_or_init(|| {
            if !has_cap_net_admin() {
                return false;
            }
            let probe = || {
                std::process::Command::new("iw")
                    .arg("list")
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .is_some_and(|o| supports_concurrent_ap(&String::from_utf8_lossy(&o.stdout)))
            };
            match tokio::runtime::Handle::try_current() {
                Ok(handle)
                    if matches!(
                        handle.runtime_flavor(),
                        tokio::runtime::RuntimeFlavor::MultiThread
                    ) =>
                {
                    tokio::task::block_in_place(probe)
                }
                _ => probe(),
            }
        })
    }

    async fn start(&self, port: u16) -> Result<Hosted, Error> {
        let credentials = Credentials::generate()?;
        let properties = ["802-11-wireless.mode", "ap", "ipv4.method", "shared"];
        if self.can_host_concurrently()
            && let Ok(device) = self.wifi_device().await
            && self
                .start_virtual_ap(&device, &credentials, &properties)
                .await
                .is_ok()
        {
            return Ok(Hosted {
                firewall_command: self.open_firewall(port).await,
                credentials,
            });
        }
        self.activate(&credentials, &properties).await?;
        Ok(Hosted {
            firewall_command: self.open_firewall(port).await,
            credentials,
        })
    }

    async fn stop(&self) {
        let port = self.restore.lock().unwrap().opened_port.take();
        if let Some(port) = port {
            let args = [
                format!("--zone={FIREWALL_ZONE}"),
                format!("--remove-port={port}"),
            ];
            let _ = self
                .runner
                .run("firewall-cmd", &[&args[0], &args[1]], None)
                .await;
        }
        self.leave().await;
    }

    async fn join(&self, credentials: &Credentials) -> Result<(), Error> {
        credentials.validate()?;
        self.activate(credentials, &[]).await
    }

    async fn leave(&self) {
        let _ = self.delete().await;
        self.remove_virtual_ap().await;
        let previous = self.restore.lock().unwrap().previous.take();
        if let Some(previous) = previous {
            let _ = self
                .nmcli(&["connection", "up", "uuid", &previous], None)
                .await;
        }
    }
}

fn parse_iw_channel(iw_info: &str) -> Option<(&'static str, u32)> {
    for line in iw_info.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("channel ") {
            let mut parts = rest.split_whitespace();
            let channel: u32 = parts.next()?.parse().ok()?;
            let freq_str = parts.next()?.trim_start_matches('(');
            let freq_mhz: u32 = freq_str.parse().ok()?;
            let band = if freq_mhz >= 5000 { "a" } else { "bg" };
            return Some((band, channel));
        }
    }
    None
}

fn has_cap_net_admin() -> bool {
    const CAP_NET_ADMIN_BIT: u64 = 1 << 12;
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return false;
    };
    status
        .lines()
        .find_map(|line| line.strip_prefix("CapEff:"))
        .and_then(|hex| u64::from_str_radix(hex.trim(), 16).ok())
        .is_some_and(|caps| caps & CAP_NET_ADMIN_BIT != 0)
}

fn supports_concurrent_ap(iw_list: &str) -> bool {
    let mut in_combinations = false;
    let mut current = String::new();

    for line in iw_list.lines() {
        let trimmed = line.trim();
        if trimmed == "valid interface combinations:" {
            in_combinations = true;
            current.clear();
            continue;
        }
        if !in_combinations {
            continue;
        }
        if !line.starts_with(char::is_whitespace) && !trimmed.is_empty() {
            if combination_supports_concurrent_ap(&current) {
                return true;
            }
            in_combinations = false;
            current.clear();
            continue;
        }
        if trimmed.starts_with('*') {
            if combination_supports_concurrent_ap(&current) {
                return true;
            }
            current = trimmed.to_owned();
        } else if !trimmed.is_empty() {
            current.push(' ');
            current.push_str(trimmed);
        }
    }
    combination_supports_concurrent_ap(&current)
}

fn combination_supports_concurrent_ap(combo: &str) -> bool {
    let mut total: u32 = 0;
    let mut managed_limit: u32 = 0;
    let mut ap_limit: u32 = 0;
    let mut shared_limit: Option<u32> = None;

    let mut clauses = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in combo.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                clauses.push(&combo[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    clauses.push(&combo[start..]);

    for clause in clauses {
        let clause = clause.trim();
        if let Some(rest) = clause.strip_prefix("total") {
            if let Some(num) = rest.trim().strip_prefix("<=") {
                total = num.trim().parse().unwrap_or(0);
            }
            continue;
        }
        if let Some(start) = clause.find("#{")
            && let Some(end) = clause[start + 2..].find('}')
        {
            let types_str = &clause[start + 2..start + 2 + end];
            let after = clause[start + 2 + end + 1..].trim();
            let limit: u32 = after
                .strip_prefix("<=")
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            if limit == 0 {
                continue;
            }
            let mut has_managed = false;
            let mut has_ap = false;
            for token in types_str.split(|c: char| c.is_whitespace() || c == ',') {
                match token.trim() {
                    "managed" => has_managed = true,
                    "AP" => has_ap = true,
                    _ => {}
                }
            }
            if has_managed && has_ap {
                shared_limit = Some(shared_limit.unwrap_or(0).max(limit));
            } else if has_managed {
                managed_limit = managed_limit.max(limit);
            } else if has_ap {
                ap_limit = ap_limit.max(limit);
            }
        }
    }

    total >= 2 && (shared_limit.is_some_and(|n| n >= 2) || (managed_limit >= 1 && ap_limit >= 1))
}

fn check(output: Output) -> Result<(), Error> {
    if output.status.success() {
        return Ok(());
    }
    let error = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let kind = if error.contains("Not authorized") {
        ErrorKind::PermissionDenied
    } else {
        ErrorKind::Hotspot
    };
    Err(Error::with(kind, error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::sync::Arc;

    /// Command line and stdin.
    type Calls = Arc<Mutex<Vec<(String, Option<String>)>>>;

    #[derive(Clone, Default)]
    struct Fake {
        calls: Calls,
        fail_up: bool,
        fail_iw_add: bool,
    }

    #[async_trait::async_trait]
    impl Runner for Fake {
        async fn run(
            &self,
            program: &str,
            args: &[&str],
            input: Option<&str>,
        ) -> std::io::Result<Output> {
            let line = format!("{program} {}", args.join(" "));
            self.calls
                .lock()
                .unwrap()
                .push((line.clone(), input.map(str::to_owned)));
            let stdout = match () {
                _ if line.ends_with("DEVICE,TYPE device") => "lo:loopback\nwlan0:wifi\n",
                _ if line.ends_with("--active") => "abc-123:wlan0:Home\n",
                _ if line == "iw dev wlan0 info" => "\tchannel 36 (5180 MHz), width: 80 MHz\n",
                _ => "",
            };
            let failed = (self.fail_up && line.contains("connection up id"))
                || (self.fail_iw_add && program == "iw" && line.contains("interface add"));
            Ok(Output {
                status: ExitStatusExt::from_raw(if failed { 1 << 8 } else { 0 }),
                stdout: stdout.into(),
                stderr: if failed {
                    b"Not authorized".to_vec()
                } else {
                    Vec::new()
                },
            })
        }
    }

    #[tokio::test]
    async fn hosts_with_the_password_on_stdin_and_restores_the_network() {
        let fake = Fake::default();
        let linux = Linux::with_concurrent_ap(fake.clone(), false);

        let hosted = linux.start(53317).await.unwrap();
        linux.stop().await;

        let calls = fake.calls.lock().unwrap();
        let password = &hosted.credentials.password;
        assert!(calls.iter().all(|(line, _)| !line.contains(password)));
        assert!(
            calls
                .iter()
                .any(|(_, input)| input.as_ref().is_some_and(|i| i.contains(password)))
        );
        assert!(
            calls
                .iter()
                .any(|(line, _)| line.contains("--add-port=53317/tcp"))
        );
        assert!(
            calls
                .iter()
                .any(|(line, _)| line.contains("--remove-port=53317/tcp"))
        );
        assert_eq!(calls.last().unwrap().0, "nmcli connection up uuid abc-123");
    }

    #[tokio::test]
    async fn goes_back_when_the_connection_does_not_come_up() {
        let fake = Fake {
            fail_up: true,
            ..Fake::default()
        };
        let linux = Linux::with_concurrent_ap(fake.clone(), false);
        let credentials = Credentials {
            ssid: "other".to_owned(),
            password: "password123".to_owned(),
        };

        let error = linux.join(&credentials).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::PermissionDenied);
        assert_eq!(
            fake.calls.lock().unwrap().last().unwrap().0,
            "nmcli connection up uuid abc-123"
        );
    }

    #[test]
    fn detects_concurrent_ap_support_from_iw_list() {
        let supported = "\
Wiphy phy0
\tvalid interface combinations:
\t\t * #{ managed } <= 1, #{ AP } <= 1,
\t\t   total <= 2, #channels <= 2
\tHT Capability overrides:
";
        let unsupported = "\
Wiphy phy0
\tvalid interface combinations:
\t\t * #{ managed } <= 1, #{ AP/VLAN } <= 1,
\t\t   total <= 2, #channels <= 1
";
        let mutually_exclusive = "\
Wiphy phy0
\tvalid interface combinations:
\t\t * #{ managed, AP } <= 1,
\t\t   total <= 1, #channels <= 1
";
        let shared_two = "\
Wiphy phy0
\tvalid interface combinations:
\t\t * #{ managed, AP } <= 2,
\t\t   total <= 2, #channels <= 1
";
        assert!(supports_concurrent_ap(supported));
        assert!(supports_concurrent_ap(shared_two));
        assert!(!supports_concurrent_ap(unsupported));
        assert!(!supports_concurrent_ap(mutually_exclusive));
    }

    #[tokio::test]
    async fn hosts_on_virtual_ap_without_dropping_wifi() {
        let fake = Fake::default();
        let linux = Linux::with_concurrent_ap(fake.clone(), true);

        linux.start(53317).await.unwrap();
        linux.stop().await;

        let calls = fake.calls.lock().unwrap();
        assert!(
            calls
                .iter()
                .any(|(line, _)| line == "iw dev wlan0 interface add gs-ap0 type __ap")
        );
        assert!(
            calls
                .iter()
                .any(|(line, _)| line.contains("ifname gs-ap0 con-name globalsend-direct")
                    && line.contains("802-11-wireless.band a")
                    && line.contains("802-11-wireless.channel 36"))
        );
        assert!(!calls.iter().any(|(line, _)| line.contains("--active")));
        assert_eq!(calls.last().unwrap().0, "iw dev gs-ap0 del");
    }

    #[tokio::test]
    async fn falls_back_to_primary_adapter_when_virtual_ap_fails() {
        let fake = Fake {
            fail_iw_add: true,
            ..Fake::default()
        };
        let linux = Linux::with_concurrent_ap(fake.clone(), true);

        linux.start(53317).await.unwrap();
        linux.stop().await;

        let calls = fake.calls.lock().unwrap();
        assert!(
            calls
                .iter()
                .any(|(line, _)| line.contains("ifname wlan0 con-name globalsend-direct"))
        );
        assert_eq!(calls.last().unwrap().0, "nmcli connection up uuid abc-123");
    }
}
