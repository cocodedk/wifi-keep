use std::io::{self, BufRead, Write};

use crate::nmcli::SavedWifi;

/// Lists the networks and asks for a number until it gets a valid one. None when the input ends.
pub fn choose(
    saved: &[SavedWifi],
    mut input: impl BufRead,
    mut output: impl Write,
) -> io::Result<Option<&SavedWifi>> {
    for (index, wifi) in saved.iter().enumerate() {
        let mark = match (wifi.active, wifi.in_range) {
            (true, _) => " (connected now)",
            (false, true) => "",
            (false, false) => " (not in range)",
        };
        writeln!(output, "{:>3}. {}{mark}", index + 1, wifi.name)?;
    }
    loop {
        write!(output, "Keep which network? [1-{}] ", saved.len())?;
        output.flush()?;
        let mut answer = String::new();
        if input.read_line(&mut answer)? == 0 {
            return Ok(None);
        }
        let number = answer.trim().parse::<usize>().unwrap_or(0);
        if let Some(wifi) = number.checked_sub(1).and_then(|index| saved.get(index)) {
            return Ok(Some(wifi));
        }
    }
}
