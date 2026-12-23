use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use crate::constants::{CHECK_INTERVAL, RETRY_INTERVAL};
use crate::menu::choose;
use crate::nmcli::{Nmcli, Profile};
use crate::{check, step};

const FAKE_NMCLI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/nmcli");
const NO_ADDRESS: &str = "nmcli failed (exit status: 4): no address";
const SAVED: &str = "u-1:802-11-wireless:Home: attic\nu-2:802-11-wireless:\u{1b}Cafe\n\
                     u-4:802-3-ethernet:Cable";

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
    assert_eq!(fake.check(), Err(NO_ADDRESS.into()));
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
    assert_eq!(last, NO_ADDRESS);
    fs::remove_file(fake.dir.join("broken")).unwrap();
    assert_eq!(step(&fake.nmcli, &home(), &mut last), CHECK_INTERVAL);
    assert_eq!(last, "connected");
}

#[test]
fn lists_only_saved_wifi_with_those_in_range_first() {
    let fake = Fake::new("saved", "u-4\nu-2", "Other\nCafe WiFi");
    let saved = fake.nmcli.saved_wifis().unwrap();
    let seen: Vec<_> = saved
        .iter()
        .map(|wifi| (&*wifi.profile.uuid, &*wifi.name, wifi.active, wifi.in_range))
        .collect();
    assert_eq!(
        seen,
        [
            ("u-2", "Cafe", true, true),
            ("u-1", "Home: attic", false, false)
        ]
    );
}

#[test]
fn asks_again_until_the_number_is_on_the_list() {
    let fake = Fake::new("menu", "u-2", "Cafe WiFi");
    let saved = fake.nmcli.saved_wifis().unwrap();
    let mut output = Vec::new();
    let chosen = choose(&saved, &b"0\n3\nhome\n 2 \n"[..], &mut output).unwrap();
    assert_eq!(chosen.unwrap().profile.uuid, "u-1");
    let output = String::from_utf8(output).unwrap();
    assert!(output.starts_with("  1. Cafe (connected now)\n  2. Home: attic (not in range)\n"));
    assert_eq!(output.matches("Keep which network? [1-2]").count(), 4);
}
