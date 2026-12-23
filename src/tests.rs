use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use crate::constants::{CHECK_INTERVAL, RETRY_INTERVAL};
use crate::nmcli::{Nmcli, Profile};
use crate::{check, step};

const FAKE_NMCLI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/nmcli");
const SAVED: &str = "u-1:802-11-wireless:Home: attic\nu-2:802-11-wireless:Twin\n\
                     u-3:802-11-wireless:Twin\nu-4:802-3-ethernet:Cable";

/// testdata/nmcli with its own answers; it records a connection attempt.
struct Fake {
    dir: PathBuf,
    nmcli: Nmcli,
}

impl Fake {
    fn new(test: &str, active: &str, visible: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("wifi-keep-{}-{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (name, text) in [("active", active), ("visible", visible), ("saved", SAVED)] {
            fs::write(dir.join(name), text).unwrap();
        }
        let program = dir.join("nmcli");
        symlink(FAKE_NMCLI, &program).unwrap();
        Self {
            dir,
            nmcli: Nmcli { program },
        }
    }

    fn check(&self) -> Result<(), String> {
        check(&self.nmcli, &home())
    }

    fn tried_to_connect(&self) -> bool {
        self.dir.join("connected").exists()
    }
}

fn home() -> Profile {
    Profile {
        uuid: "u-1".into(),
        ssid: "Attic WiFi".into(),
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn leaves_an_active_connection_alone() {
    let fake = Fake::new("active", "u-9\nu-1", "Attic WiFi");
    assert_eq!(fake.check(), Ok(()));
    assert!(!fake.tried_to_connect());
}

#[test]
fn reconnects_when_in_range() {
    let fake = Fake::new("reconnect", "u-9", "Other\nAttic WiFi");
    assert_eq!(fake.check(), Ok(()));
    assert!(fake.tried_to_connect());
}

#[test]
fn keeps_the_fallback_when_out_of_range() {
    let fake = Fake::new("range", "u-9", "Other\nAttic WiFi 5G");
    assert_eq!(fake.check(), Err("out of range".into()));
    assert!(!fake.tried_to_connect());
}

#[test]
fn reports_a_failed_connection() {
    let fake = Fake::new("failed", "", "Attic WiFi");
    fs::write(fake.dir.join("broken"), "").unwrap();
    assert_eq!(fake.check(), Err("no address".into()));
    assert!(fake.tried_to_connect());
}

#[test]
fn waits_longer_when_out_of_range() {
    let fake = Fake::new("away", "", "Other");
    let mut last = String::new();
    assert_eq!(step(&fake.nmcli, &home(), &mut last), RETRY_INTERVAL);
    assert_eq!(last, "out of range");
}

#[test]
fn waits_longer_after_a_failure() {
    let fake = Fake::new("pause", "", "Attic WiFi");
    fs::write(fake.dir.join("broken"), "").unwrap();
    let mut last = String::new();
    assert_eq!(step(&fake.nmcli, &home(), &mut last), RETRY_INTERVAL);
    assert_eq!(last, "no address");
    fs::remove_file(fake.dir.join("broken")).unwrap();
    assert_eq!(step(&fake.nmcli, &home(), &mut last), CHECK_INTERVAL);
    assert_eq!(last, "connected");
}

#[test]
fn finds_a_profile_by_name_or_uuid() {
    let fake = Fake::new("find", "", "");
    for wanted in ["Home: attic", "u-1"] {
        let profile = fake.nmcli.find_profile(wanted).ok().unwrap();
        assert_eq!((&*profile.uuid, &*profile.ssid), ("u-1", "Attic WiFi"));
    }
}

#[test]
fn refuses_an_unknown_ambiguous_or_wired_profile() {
    let fake = Fake::new("refuse", "", "");
    let error = |wanted| fake.nmcli.find_profile(wanted).err().unwrap();
    assert!(error("Nowhere").contains("no saved Wi-Fi profile"));
    assert!(error("Cable").contains("no saved Wi-Fi profile"));
    assert!(error("Twin").contains("u-2, u-3"));
}

#[test]
fn says_when_nmcli_is_missing() {
    let nmcli = Nmcli {
        program: "/nonexistent/nmcli".into(),
    };
    assert!(
        nmcli
            .find_profile("Home")
            .err()
            .unwrap()
            .contains("cannot run")
    );
}
