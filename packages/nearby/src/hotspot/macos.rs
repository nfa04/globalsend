//! Joins with CoreWLAN. Apps cannot create a hotspot on macOS.

use super::{Credentials, Hosted, Hotspot};
use crate::{Error, ErrorKind};
use objc2_core_wlan::CWWiFiClient;
use objc2_foundation::NSString;

pub struct MacOs;

#[async_trait::async_trait]
impl Hotspot for MacOs {
    fn can_host(&self) -> bool {
        false
    }

    async fn start(&self, _port: u16) -> Result<Hosted, Error> {
        Err(ErrorKind::Hotspot.into())
    }

    async fn stop(&self) {}

    async fn join(&self, credentials: &Credentials) -> Result<(), Error> {
        credentials.validate()?;
        let credentials = credentials.clone();
        // Scanning takes a few seconds.
        tokio::task::spawn_blocking(move || objc2::rc::autoreleasepool(|_| join(&credentials)))
            .await
            .map_err(|e| Error::with(ErrorKind::Hotspot, e.to_string()))?
    }

    async fn leave(&self) {
        // macOS goes back to a known network on its own.
        let _ = tokio::task::spawn_blocking(|| {
            objc2::rc::autoreleasepool(|_| unsafe {
                if let Some(interface) = CWWiFiClient::sharedWiFiClient().interface() {
                    interface.disassociate();
                }
            });
        })
        .await;
    }
}

fn join(credentials: &Credentials) -> Result<(), Error> {
    let failed = |message: String| Error::with(ErrorKind::Hotspot, message);
    unsafe {
        let interface = CWWiFiClient::sharedWiFiClient()
            .interface()
            .ok_or_else(|| failed("No Wi-Fi".to_owned()))?;
        let name = NSString::from_str(&credentials.ssid);
        let networks = interface
            .scanForNetworksWithName_error(Some(&name))
            .map_err(|e| failed(e.localizedDescription().to_string()))?;
        let network = networks
            .anyObject()
            .ok_or_else(|| failed(format!("{} was not found", credentials.ssid)))?;
        let password =
            (!credentials.password.is_empty()).then(|| NSString::from_str(&credentials.password));
        interface
            .associateToNetwork_password_error(&network, password.as_deref())
            .map_err(|e| failed(e.localizedDescription().to_string()))
    }
}
