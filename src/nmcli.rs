use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::constants::{CONNECT_TIMEOUT, SSID_FIELD, WIFI_TYPE};

pub struct Profile {
    pub uuid: String,
    pub ssid: String,
}

pub struct SavedWifi {
    pub uuid: String,
    pub name: String,
    pub active: bool,
}

pub struct Nmcli {
    pub program: PathBuf,
}

impl Nmcli {
    pub fn saved_wifis(&self) -> Result<Vec<SavedWifi>, String> {
        let list = self.query(&["-f", "UUID,TYPE,NAME", "connection", "show"])?;
        let active = self.active_uuids()?;
        Ok(list
            .lines()
            .filter_map(|line| {
                // NAME comes last because it may itself contain a colon.
                let mut fields = line.splitn(3, ':');
                let (uuid, kind, name) = (fields.next()?, fields.next()?, fields.next()?);
                (kind == WIFI_TYPE).then(|| SavedWifi {
                    uuid: uuid.to_owned(),
                    name: name.to_owned(),
                    active: active.lines().any(|active| active == uuid),
                })
            })
            .collect())
    }

    pub fn profile(&self, uuid: &str) -> Result<Profile, String> {
        Ok(Profile {
            uuid: uuid.to_owned(),
            ssid: self.query(&["-g", SSID_FIELD, "connection", "show", "uuid", uuid])?,
        })
    }

    /// True while the profile is connected or connecting.
    pub fn is_active(&self, profile: &Profile) -> Result<bool, String> {
        Ok(self
            .active_uuids()?
            .lines()
            .any(|uuid| uuid == profile.uuid))
    }

    fn active_uuids(&self) -> Result<String, String> {
        self.query(&["-f", "UUID", "connection", "show", "--active"])
    }

    pub fn is_in_range(&self, profile: &Profile) -> Result<bool, String> {
        let visible = self.query(&["-f", "SSID", "device", "wifi", "list"])?;
        Ok(visible.lines().any(|ssid| ssid == profile.ssid))
    }

    pub fn connect(&self, profile: &Profile) -> Result<(), String> {
        self.run(&[
            "--wait",
            CONNECT_TIMEOUT,
            "connection",
            "up",
            "uuid",
            &profile.uuid,
        ])
        .map(drop)
    }

    /// Runs nmcli with plain, unescaped output, one record per line.
    fn query(&self, args: &[&str]) -> Result<String, String> {
        self.run(&[&["-t", "-e", "no"], args].concat())
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("cannot run {}: {error}", self.program.display()))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end_matches('\n')
            .to_owned())
    }
}
