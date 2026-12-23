use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::constants::{CONNECT_TIMEOUT, SSID_FIELD, WIFI_TYPE};

pub struct Profile {
    pub uuid: String,
    pub ssid: String,
}

pub struct SavedWifi {
    pub name: String,
    pub profile: Profile,
    pub active: bool,
    pub in_range: bool,
}

pub struct Nmcli {
    pub program: PathBuf,
}

impl Nmcli {
    /// The saved Wi-Fi networks, those in range first.
    pub fn saved_wifis(&self) -> Result<Vec<SavedWifi>, String> {
        let list = self.query(&["-f", "UUID,TYPE,NAME", "connection", "show"])?;
        let active = self.active_uuids()?;
        let visible = self.visible_ssids()?;
        let mut saved = list
            .lines()
            .filter_map(|line| {
                // NAME comes last because it may itself contain a colon.
                let mut fields = line.splitn(3, ':');
                let (uuid, kind, name) = (fields.next()?, fields.next()?, fields.next()?);
                (kind == WIFI_TYPE).then_some((uuid, name))
            })
            .map(|(uuid, name)| {
                let profile = self.profile(uuid)?;
                Ok(SavedWifi {
                    // The name can come from a stranger's router, and it goes to the terminal.
                    name: name.replace(char::is_control, ""),
                    active: active.lines().any(|active| active == uuid),
                    in_range: visible.lines().any(|ssid| ssid == profile.ssid),
                    profile,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        saved.sort_by_key(|wifi| !wifi.in_range);
        Ok(saved)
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
        Ok(self
            .visible_ssids()?
            .lines()
            .any(|ssid| ssid == profile.ssid))
    }

    fn visible_ssids(&self) -> Result<String, String> {
        self.query(&["-f", "SSID", "device", "wifi", "list"])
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
            let reason = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "nmcli failed ({}): {}",
                output.status,
                reason.trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end_matches('\n')
            .to_owned())
    }
}
