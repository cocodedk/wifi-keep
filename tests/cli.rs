use std::process::{Command, Output};

fn wifi_keep(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wifi-keep"))
        .args(args)
        .env("PATH", "/nonexistent")
        .output()
        .unwrap()
}

#[test]
fn explains_itself_without_exactly_one_profile() {
    for args in [&[][..], &["one", "two"]] {
        let output = wifi_keep(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).starts_with("usage:"));
    }
}

#[test]
fn stops_when_the_profile_cannot_be_found() {
    let output = wifi_keep(&["Home"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("cannot run nmcli"));
}
