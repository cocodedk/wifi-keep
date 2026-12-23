use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::{env, fs};

const TESTDATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata");
const CHOICE_FILE: &str = ".config/wifi-keep/profile";

/// A home directory with stand-ins for nmcli and systemctl.
struct Home(PathBuf);

impl Home {
    fn new(test: &str, saved: &str) -> Self {
        let dir = env::temp_dir().join(format!("wifi-keep-cli-{}-{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("saved"), saved).unwrap();
        fs::write(dir.join("active"), "u-1").unwrap();
        fs::write(dir.join("visible"), "Attic WiFi").unwrap();
        for program in ["nmcli", "systemctl"] {
            symlink(format!("{TESTDATA}/{program}"), dir.join(program)).unwrap();
        }
        Self(dir)
    }

    fn wifi_keep(&self, args: &[&str], answer: &str) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_wifi-keep"))
            .args(args)
            .env("HOME", &self.0)
            .env("PATH", format!("{}:/usr/bin:/bin", self.0.display()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A command that stops before reading its input closes the pipe.
        let _ = child.stdin.take().unwrap().write_all(answer.as_bytes());
        child.wait_with_output().unwrap()
    }

    fn read(&self, file: &str) -> Option<String> {
        fs::read_to_string(self.0.join(file)).ok()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn saves_the_choice_and_restarts_the_service() {
    let home = Home::new(
        "choose",
        "u-1:802-11-wireless:Attic\nu-2:802-11-wireless:Cafe",
    );
    let output = home.wifi_keep(&[], "2\n");
    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stdout).ends_with("Waiting for Cafe to come in range.\n")
    );
    assert_eq!(home.read(CHOICE_FILE).as_deref(), Some("u-2"));
    assert_eq!(
        home.read("systemctl-calls").as_deref(),
        Some("--user restart wifi-keep.service\n")
    );
}

#[test]
fn confirms_a_choice_in_range() {
    let home = Home::new("in-range", "u-1:802-11-wireless:Attic");
    let output = home.wifi_keep(&[], "1\n");
    assert!(String::from_utf8_lossy(&output.stdout).ends_with("Keeping you on Attic.\n"));
}

#[test]
fn says_when_the_service_does_not_start() {
    let home = Home::new("broken", "u-1:802-11-wireless:Attic");
    fs::write(home.0.join("broken"), "").unwrap();
    let output = home.wifi_keep(&[], "1\n");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("did not start"));
}

#[test]
fn changes_nothing_without_a_choice() {
    let home = Home::new("nothing", "u-1:802-11-wireless:Attic");
    let output = home.wifi_keep(&[], "");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("nothing changed"));
    assert_eq!(home.read(CHOICE_FILE), None);
    assert_eq!(home.read("systemctl-calls"), None);
}

#[test]
fn stops_when_there_is_nothing_to_keep() {
    let home = Home::new("empty", "u-4:802-3-ethernet:Cable");
    assert!(stderr(&home.wifi_keep(&[], "1\n")).contains("no saved Wi-Fi networks"));
    let output = home.wifi_keep(&["run"], "");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("cannot read"));
}

#[test]
fn explains_itself_on_unknown_arguments() {
    let home = Home::new("usage", "");
    let output = home.wifi_keep(&["Attic"], "");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).starts_with("usage:"));
}
