//! Creates and joins hotspots with the means of the operating system.

use crate::{Error, ErrorKind};
use std::sync::Arc;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    pub ssid: String,
    /// Empty for an open network.
    pub password: String,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Without the password, this ends up in logs.
        write!(f, "Credentials({})", self.ssid)
    }
}

impl Credentials {
    pub fn generate() -> Result<Self, Error> {
        Ok(Self {
            ssid: format!("GlobalSend-{}", random_string(4)?),
            password: random_string(12)?,
        })
    }

    pub fn validate(&self) -> Result<(), Error> {
        if self.ssid.is_empty()
            || self.ssid.len() > 32
            || self.ssid.bytes().any(|b| b < 0x20 || b == 0x7f)
        {
            return Err(Error::with(ErrorKind::Hotspot, "Invalid Wi-Fi name"));
        }
        let valid_password = self.password.is_empty()
            || ((8..=63).contains(&self.password.len())
                && self.password.bytes().all(|b| (0x20..=0x7e).contains(&b)));
        if !valid_password {
            return Err(Error::with(ErrorKind::Hotspot, "Invalid Wi-Fi password"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Hosted {
    pub credentials: Credentials,
    /// Command the user has to run so that the other device can reach this one.
    pub firewall_command: Option<String>,
}

#[async_trait::async_trait]
pub trait Hotspot: Send + Sync + 'static {
    fn can_host(&self) -> bool;

    /// Whether this device can create a hotspot without dropping its existing Wi-Fi.
    fn can_host_concurrently(&self) -> bool {
        false
    }

    /// `port` is the port of the server, which the other device needs to reach.
    async fn start(&self, port: u16) -> Result<Hosted, Error>;

    async fn stop(&self);

    async fn join(&self, credentials: &Credentials) -> Result<(), Error>;

    async fn leave(&self);
}

/// The driver of this computer. On Android and iOS the app has to provide one.
pub fn system() -> Arc<dyn Hotspot> {
    #[cfg(target_os = "linux")]
    return Arc::new(linux::Linux::default());
    #[cfg(windows)]
    return Arc::new(windows::Windows::default());
    #[cfg(target_os = "macos")]
    return Arc::new(macos::MacOs);
    #[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
    return Arc::new(Unsupported);
}

pub struct Unsupported;

#[async_trait::async_trait]
impl Hotspot for Unsupported {
    fn can_host(&self) -> bool {
        false
    }

    async fn start(&self, _port: u16) -> Result<Hosted, Error> {
        Err(ErrorKind::Hotspot.into())
    }

    async fn stop(&self) {}

    async fn join(&self, _credentials: &Credentials) -> Result<(), Error> {
        Err(ErrorKind::Hotspot.into())
    }

    async fn leave(&self) {}
}

/// Without characters that look alike, the password may have to be typed.
fn random_string(length: usize) -> Result<String, Error> {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    // The largest multiple of the alphabet, so that every character is equally likely.
    let limit = 256 - 256 % ALPHABET.len();
    let mut result = String::with_capacity(length);
    while result.len() < length {
        let mut byte = [0];
        getrandom::fill(&mut byte).map_err(|e| Error::with(ErrorKind::Hotspot, e.to_string()))?;
        if usize::from(byte[0]) < limit {
            result.push(char::from(ALPHABET[usize::from(byte[0]) % ALPHABET.len()]));
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::Credentials;

    #[test]
    fn generates_distinct_credentials_without_printing_the_password() {
        let first = Credentials::generate().unwrap();
        let second = Credentials::generate().unwrap();

        assert!(first.ssid.starts_with("GlobalSend-"));
        assert_eq!(first.password.len(), 12);
        assert_ne!(first.password, second.password);
        assert!(!format!("{first:?}").contains(&first.password));
    }

    #[test]
    fn validates_hotspot_credentials() {
        assert!(
            Credentials {
                ssid: "GlobalSend-1234".to_owned(),
                password: "secretpassword".to_owned(),
            }
            .validate()
            .is_ok()
        );
        assert!(
            Credentials {
                ssid: "OpenNet".to_owned(),
                password: String::new(),
            }
            .validate()
            .is_ok()
        );
        assert!(
            Credentials {
                ssid: String::new(),
                password: "secretpassword".to_owned(),
            }
            .validate()
            .is_err()
        );
        assert!(
            Credentials {
                ssid: "Net\nInject".to_owned(),
                password: "secretpassword".to_owned(),
            }
            .validate()
            .is_err()
        );
        assert!(
            Credentials {
                ssid: "GlobalSend-1234".to_owned(),
                password: "pass\n802-11.foo:bar".to_owned(),
            }
            .validate()
            .is_err()
        );
        assert!(
            Credentials {
                ssid: "GlobalSend-1234".to_owned(),
                password: "short".to_owned(),
            }
            .validate()
            .is_err()
        );
    }
}
