//! `my-devices.json`: the coupled devices, reachable from any network. It holds
//! the keys shared with them, so it is only readable by its owner.
//!
//! Separate from `paired-v2.json`, which is about devices on the local network.

use anyhow::Context;
use localsend::my_devices::Peer;
use serde::{Deserialize, Serialize};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const VERSION: u32 = 1;

#[derive(Clone, Deserialize, Serialize)]
pub struct MyDevice {
    pub id: String,
    pub name: String,
    pub key: String,

    /// Whether files from this device are received without asking.
    pub auto_accept: bool,
}

impl MyDevice {
    pub fn peer(&self) -> Peer {
        Peer {
            id: self.id.clone(),
            name: self.name.clone(),
            key: self.key.clone(),
        }
    }
}

#[derive(Deserialize, Serialize)]
struct MyDevicesFile {
    version: u32,

    /// The server of the last pairing; `config.toml` takes precedence.
    server: Option<String>,

    devices: Vec<MyDevice>,
}

pub struct MyDevices {
    path: PathBuf,
    file: MyDevicesFile,
}

impl MyDevices {
    pub fn load(dir: &Path) -> anyhow::Result<Self> {
        let path = dir.join("my-devices.json");
        let file = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let file: MyDevicesFile = serde_json::from_str(&text)
                    .with_context(|| format!("Invalid devices file: {}", path.display()))?;
                anyhow::ensure!(
                    file.version == VERSION,
                    "{} was written by a different version of LocalSend CLI",
                    path.display()
                );
                file
            }
            Err(err) if err.kind() == ErrorKind::NotFound => MyDevicesFile {
                version: VERSION,
                server: None,
                devices: Vec::new(),
            },
            Err(err) => return Err(err).context(format!("Could not read {}", path.display())),
        };
        Ok(Self { path, file })
    }

    /// Reads the file again, to see what another `localsend-cli` changed.
    pub fn reload(&mut self) -> anyhow::Result<()> {
        if let Some(dir) = self.path.parent() {
            *self = Self::load(dir)?;
        }
        Ok(())
    }

    pub fn server(&self) -> Option<&str> {
        self.file.server.as_deref()
    }

    pub fn devices(&self) -> &[MyDevice] {
        &self.file.devices
    }

    pub fn get(&self, id: &str) -> Option<&MyDevice> {
        self.file.devices.iter().find(|device| device.id == id)
    }

    /// The device called `name` (or matching `id` when ambiguous / exact), `None` if there is none.
    pub fn find(&self, name: &str) -> anyhow::Result<Option<&MyDevice>> {
        let matches: Vec<&MyDevice> = self
            .file
            .devices
            .iter()
            .filter(|d| d.name == name)
            .collect();
        match matches.as_slice() {
            [device] => Ok(Some(*device)),
            [] => {
                let by_id: Vec<&MyDevice> = self
                    .file
                    .devices
                    .iter()
                    .filter(|d| d.id == name || d.id.starts_with(name))
                    .collect();
                match by_id.as_slice() {
                    [device] => Ok(Some(*device)),
                    [] => Ok(None),
                    _ => {
                        let ids: Vec<&str> = by_id.iter().map(|d| d.id.as_str()).collect();
                        anyhow::bail!("Several devices match {name:?}: {}", ids.join(", "));
                    }
                }
            }
            _ => {
                if let Some(exact_id) = self.file.devices.iter().find(|d| d.id == name) {
                    return Ok(Some(exact_id));
                }
                let ids: Vec<&str> = matches.iter().map(|d| d.id.as_str()).collect();
                anyhow::bail!(
                    "Several of your devices are called {name:?} (use an ID instead: {})",
                    ids.join(", ")
                );
            }
        }
    }

    /// Adds a freshly coupled device, replacing an earlier coupling with it.
    pub fn add(&mut self, peer: Peer, server: String) -> anyhow::Result<()> {
        self.file.devices.retain(|device| device.id != peer.id);
        self.file.devices.push(MyDevice {
            id: peer.id,
            name: peer.name,
            key: peer.key,
            auto_accept: true,
        });
        self.file.server = Some(server);
        self.save()
    }

    pub fn remove(&mut self, name: &str) -> anyhow::Result<()> {
        let id = self.id_of(name)?;
        self.file.devices.retain(|device| device.id != id);
        self.save()
    }

    pub fn set_auto_accept(&mut self, name: &str, auto_accept: bool) -> anyhow::Result<()> {
        let id = self.id_of(name)?;
        for device in self.file.devices.iter_mut().filter(|d| d.id == id) {
            device.auto_accept = auto_accept;
        }
        self.save()
    }

    fn id_of(&self, name: &str) -> anyhow::Result<String> {
        self.find(name)?
            .map(|device| device.id.clone())
            .with_context(|| format!("None of your devices is called {name:?}"))
    }

    fn save(&self) -> anyhow::Result<()> {
        // Write-then-rename so a crash cannot leave a truncated file.
        let temp = self.path.with_extension(format!(
            "json.{}.{}.tmp",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let write_result = options
            .open(&temp)
            .and_then(|mut file| file.write_all(&serde_json::to_vec_pretty(&self.file)?));
        if let Err(err) = write_result {
            let _ = std::fs::remove_file(&temp);
            return Err(err).with_context(|| format!("Could not write {}", temp.display()));
        }
        if let Err(err) = std::fs::rename(&temp, &self.path) {
            let _ = std::fs::remove_file(&temp);
            return Err(err).with_context(|| format!("Could not write {}", self.path.display()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::MyDevices;
    use localsend::my_devices::Peer;

    fn peer(id: &str, name: &str) -> Peer {
        Peer {
            id: id.to_string(),
            name: name.to_string(),
            key: "key".to_string(),
        }
    }

    #[test]
    fn keeps_devices_across_loads() {
        let dir = std::env::temp_dir().join(format!("localsend-cli-mine-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let mut devices = MyDevices::load(&dir).unwrap();
        devices
            .add(peer("a", "Laptop"), "ws://one".to_string())
            .unwrap();
        devices
            .add(peer("a", "Laptop"), "ws://two".to_string())
            .unwrap();
        devices.set_auto_accept("Laptop", false).unwrap();

        let mut loaded = MyDevices::load(&dir).unwrap();
        assert_eq!(loaded.devices().len(), 1);
        assert_eq!(loaded.server(), Some("ws://two"));
        assert!(!loaded.find("Laptop").unwrap().unwrap().auto_accept);

        loaded.remove("Laptop").unwrap();
        assert!(loaded.remove("Laptop").is_err());
        devices.reload().unwrap();
        assert!(devices.devices().is_empty());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
