//! Uses NetworkManager. Only one hotspot connection of this program exists at a time.

use super::{Credentials, Hosted, Hotspot};
use crate::{Error, ErrorKind};
use std::process::{Output, Stdio};
use std::sync::Mutex;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub const CONNECTION_NAME: &str = "globalsend-direct";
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
    opened_port: Option<String>,
}

pub struct Linux<R = Processes> {
    runner: R,
    restore: Mutex<Restore>,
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
        }
    }

    async fn nmcli(&self, args: &[&str], input: Option<&str>) -> Result<Output, Error> {
        self.runner
            .run("nmcli", args, input)
            .await
            .map_err(|e| Error::with(ErrorKind::Hotspot, format!("nmcli: {e}")))
    }

    async fn activate(&self, credentials: &Credentials, properties: &[&str]) -> Result<(), Error> {
        let devices = self
            .nmcli(&["-t", "-f", "DEVICE,TYPE", "device"], None)
            .await?;
        let device = String::from_utf8_lossy(&devices.stdout)
            .lines()
            .find_map(|line| line.strip_suffix(":wifi").map(str::to_owned))
            .ok_or_else(|| Error::with(ErrorKind::Hotspot, "No Wi-Fi adapter"))?;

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

        let secured = !credentials.password.is_empty();
        let mut add = vec![
            "connection",
            "add",
            "type",
            "wifi",
            "ifname",
            &device,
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
        let result = check(self.nmcli(&up, input.as_deref()).await?);
        if result.is_err() {
            self.leave().await;
        }
        result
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

    async fn start(&self, port: u16) -> Result<Hosted, Error> {
        let credentials = Credentials::generate()?;
        self.activate(
            &credentials,
            &["802-11-wireless.mode", "ap", "ipv4.method", "shared"],
        )
        .await?;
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
        self.activate(credentials, &[]).await
    }

    async fn leave(&self) {
        let _ = self.delete().await;
        let previous = self.restore.lock().unwrap().previous.take();
        if let Some(previous) = previous {
            let _ = self
                .nmcli(&["connection", "up", "uuid", &previous], None)
                .await;
        }
    }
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
                _ => "",
            };
            let failed = self.fail_up && line.contains("connection up id");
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
        let linux = Linux::new(fake.clone());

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
        let linux = Linux::new(fake.clone());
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
}
