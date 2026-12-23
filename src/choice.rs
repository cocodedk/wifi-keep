use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use crate::constants::{CHOICE_FILE, SERVICE, SYSTEMCTL};

/// The file that holds the UUID of the chosen network.
fn file() -> Result<PathBuf, String> {
    let home = env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(Path::new(&home).join(CHOICE_FILE))
}

pub fn load() -> Result<String, String> {
    let file = file()?;
    fs::read_to_string(&file)
        .map(|uuid| uuid.trim().to_owned())
        .map_err(|error| format!("cannot read {}: {error}", file.display()))
}

pub fn save(uuid: &str) -> Result<(), String> {
    let file = file()?;
    file.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&file, uuid))
        .map_err(|error| format!("cannot write {}: {error}", file.display()))
}

/// Restarts the background service so that it picks up the new choice.
pub fn restart_service() -> Result<(), String> {
    let status = Command::new(SYSTEMCTL)
        .args(["--user", "restart", SERVICE])
        .status()
        .map_err(|error| format!("cannot run {SYSTEMCTL}: {error}"))?;
    if !status.success() {
        return Err(format!("the choice is saved, but {SERVICE} did not start"));
    }
    Ok(())
}
