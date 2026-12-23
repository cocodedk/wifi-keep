mod choice;
mod constants;
mod menu;
mod nmcli;
#[cfg(test)]
mod tests;

use std::io;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use constants::{CHECK_INTERVAL, EXIT_USAGE, NMCLI, RETRY_INTERVAL, RUN, USAGE};
use nmcli::{Nmcli, Profile};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let nmcli = Nmcli {
        program: NMCLI.into(),
    };
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => choose(&nmcli),
        [RUN] => run(&nmcli),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Asks which network to keep and hands it to the background service.
fn choose(nmcli: &Nmcli) -> Result<(), String> {
    let saved = nmcli.saved_wifis()?;
    if saved.is_empty() {
        return Err("no saved Wi-Fi networks: connect to one first, then try again".to_owned());
    }
    let chosen = menu::choose(&saved, io::stdin().lock(), io::stdout())
        .map_err(|error| error.to_string())?
        .ok_or("nothing chosen, nothing changed")?;
    choice::save(&chosen.profile.uuid)?;
    choice::restart_service()?;
    if chosen.in_range {
        println!("Keeping you on {}.", chosen.name);
    } else {
        println!("Waiting for {} to come in range.", chosen.name);
    }
    Ok(())
}

fn run(nmcli: &Nmcli) -> Result<(), String> {
    let profile = nmcli.profile(&choice::load()?)?;
    keep(nmcli, &profile)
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
        Ok(()) => ("connected".to_owned(), CHECK_INTERVAL),
        Err(reason) => (reason, RETRY_INTERVAL),
    };
    if message != *last {
        println!("{}: {message}", profile.ssid);
        *last = message;
    }
    pause
}

/// Connects when the network is in range but not in use. A network out of range is left alone,
/// because asking for it can drop the connection that works now.
fn check(nmcli: &Nmcli, profile: &Profile) -> Result<(), String> {
    if nmcli.is_active(profile)? {
        return Ok(());
    }
    if !nmcli.is_in_range(profile)? {
        return Err("out of range".to_owned());
    }
    nmcli.connect(profile)
}
