//! Creates the hotspot with Wi-Fi Direct, joins with `netsh`.

use super::{Credentials, Hosted, Hotspot};
use crate::{Error, ErrorKind};
use std::sync::Mutex;
use std::time::Duration;
use windows::Devices::WiFiDirect::{
    WiFiDirectAdvertisementPublisher, WiFiDirectAdvertisementPublisherStatus,
};
use windows::Security::Credentials::PasswordCredential;
use windows::core::HSTRING;

/// A profile of its own, so that no saved network of the user is overwritten or deleted.
const PROFILE_NAME: &str = "GlobalSend direct";

#[derive(Default)]
pub struct Windows {
    /// The hotspot exists as long as this object.
    publisher: Mutex<Option<WiFiDirectAdvertisementPublisher>>,
}

impl Windows {
    fn publish(
        credentials: &Credentials,
    ) -> windows::core::Result<WiFiDirectAdvertisementPublisher> {
        let publisher = WiFiDirectAdvertisementPublisher::new()?;
        let advertisement = publisher.Advertisement()?;
        advertisement.SetIsAutonomousGroupOwnerEnabled(true)?;

        // Lets devices without Wi-Fi Direct connect.
        let legacy = advertisement.LegacySettings()?;
        legacy.SetIsEnabled(true)?;
        legacy.SetSsid(&HSTRING::from(&credentials.ssid))?;
        let credential = PasswordCredential::new()?;
        credential.SetPassword(&HSTRING::from(&credentials.password))?;
        legacy.SetPassphrase(&credential)?;

        publisher.Start()?;
        Ok(publisher)
    }
}

#[async_trait::async_trait]
impl Hotspot for Windows {
    fn can_host(&self) -> bool {
        true
    }

    fn can_host_concurrently(&self) -> bool {
        true
    }

    async fn start(&self, _port: u16) -> Result<Hosted, Error> {
        let credentials = Credentials::generate()?;
        let publisher = Self::publish(&credentials).map_err(failed)?;
        for _ in 0..60 {
            match publisher.Status().map_err(failed)? {
                WiFiDirectAdvertisementPublisherStatus::Started => {
                    *self.publisher.lock().unwrap() = Some(publisher);
                    return Ok(Hosted {
                        credentials,
                        firewall_command: None,
                    });
                }
                WiFiDirectAdvertisementPublisherStatus::Aborted => break,
                _ => tokio::time::sleep(Duration::from_millis(50)).await,
            }
        }
        let _ = publisher.Stop();
        Err(Error::with(
            ErrorKind::Hotspot,
            "The Wi-Fi adapter did not start it",
        ))
    }

    async fn stop(&self) {
        if let Some(publisher) = self.publisher.lock().unwrap().take() {
            let _ = publisher.Stop();
        }
    }

    async fn join(&self, credentials: &Credentials) -> Result<(), Error> {
        credentials.validate()?;
        // It contains the password, so it is removed right after.
        let path = std::env::temp_dir().join(format!("globalsend-{}.xml", uuid::Uuid::new_v4()));
        tokio::fs::write(&path, profile(credentials))
            .await
            .map_err(|e| Error::with(ErrorKind::Hotspot, e.to_string()))?;
        let filename = format!("filename={}", path.display());
        let added = netsh(&["wlan", "add", "profile", &filename, "user=current"]).await;
        let _ = tokio::fs::remove_file(&path).await;
        added?;
        if let Err(err) = netsh(&["wlan", "connect", &format!("name={PROFILE_NAME}")]).await {
            self.leave().await;
            return Err(err);
        }
        Ok(())
    }

    async fn leave(&self) {
        let _ = netsh(&["wlan", "delete", "profile", &format!("name={PROFILE_NAME}")]).await;
    }
}

fn failed(error: windows::core::Error) -> Error {
    Error::with(ErrorKind::Hotspot, error.message())
}

async fn netsh(args: &[&str]) -> Result<(), Error> {
    // With only a name, Windows looks next to this program first. That may be the
    // downloads folder, where another device could have put its own `netsh.exe`.
    let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let program = std::path::Path::new(&system_root).join(r"System32\netsh.exe");
    let output = tokio::process::Command::new(program)
        .args(args)
        .creation_flags(0x0800_0000) // No console window.
        .output()
        .await
        .map_err(|e| Error::with(ErrorKind::Hotspot, e.to_string()))?;
    if output.status.success() {
        Ok(())
    } else {
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        let detail = if stdout.is_empty() {
            String::from_utf8_lossy(&output.stderr).trim().to_owned()
        } else {
            stdout
        };
        Err(Error::with(ErrorKind::Hotspot, detail))
    }
}

fn profile(credentials: &Credentials) -> String {
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let security = if credentials.password.is_empty() {
        "<authEncryption><authentication>open</authentication><encryption>none</encryption><useOneX>false</useOneX></authEncryption>".to_owned()
    } else {
        format!(
            "<authEncryption><authentication>WPA2PSK</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption>\
             <sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>",
            escape(&credentials.password)
        )
    };
    format!(
        "<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\">\
         <name>{PROFILE_NAME}</name><SSIDConfig><SSID><name>{}</name></SSID></SSIDConfig>\
         <connectionType>ESS</connectionType><connectionMode>manual</connectionMode>\
         <MSM><security>{security}</security></MSM></WLANProfile>",
        escape(&credentials.ssid)
    )
}
