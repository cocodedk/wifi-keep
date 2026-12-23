mod constants;
mod nmcli;
#[cfg(test)]
mod tests;

use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use constants::{CHECK_INTERVAL, EXIT_USAGE, NMCLI, RETRY_INTERVAL, USAGE};
use nmcli::{Nmcli, Profile};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [wanted] = &args[..] else {
        eprintln!("{USAGE}");
        return ExitCode::from(EXIT_USAGE);
    };
    let nmcli = Nmcli {
        program: NMCLI.into(),
    };
    match nmcli.find_profile(wanted) {
        Ok(profile) => keep(&nmcli, &profile),
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn keep(nmcli: &Nmcli, profile: &Profile) -> ! {
    let mut last = String::new();
    loop {
        sleep(step(nmcli, profile, &mut last));
    }
}

/// Checks once, logs the result if it changed, and returns how long to wait before the next check.
fn step(nmcli: &Nmcli, profile: &Profile, last: &mut String) -> Duration {
    let (message, pause) = match check(nmcli, profile) {
        Ok(message) => (message.to_owned(), CHECK_INTERVAL),
        Err(error) => (error, RETRY_INTERVAL),
    };
    if message != *last {
        println!("{}: {message}", profile.ssid);
        *last = message;
    }
    pause
}

/// Connects when the network is in range but not in use. A network out of range is left alone,
/// because asking for it can drop the connection that works now.
fn check(nmcli: &Nmcli, profile: &Profile) -> Result<&'static str, String> {
    if nmcli.is_active(profile)? {
        return Ok("connected");
    }
    if !nmcli.is_in_range(profile)? {
        return Ok("out of range");
    }
    nmcli.connect(profile)?;
    Ok("connected")
}
