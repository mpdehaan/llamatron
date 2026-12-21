// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check that a function that can fail returns its crate's error type: each line the check must
//! report carries the mark `flagged`.

/// Why a tempo is refused.
struct TempoError(String);

/// A result that fails with a text, as an alias.
type Texted<T> = Result<T, String>; // flagged

fn parse_tempo(text: &str) -> Result<u32, String> { // flagged
    text.parse().map_err(|_| text.to_string())
}

fn tempo_name(tempo: u32) -> Result<&'static str, &'static str> { // flagged
    if tempo > 0 { Ok("tempo") } else { Err("no tempo") }
}

fn checked_tempo(text: &str) -> Result<u32, TempoError> {
    let first = text.parse().map_err(TempoError::from_parse)?; // flagged
    let second = text.parse::<u32>().map_err(TempoError::from_parse)?; // flagged
    let third = text.parse::<u32>().map_err(TempoError::from_parse)?; // flagged
    let fourth = text.parse::<u32>().map_err(|_| TempoError(text.to_string()))?;
    Ok(first + second + third + fourth)
}

trait Tempos {
    fn tempo(&self) -> Result<u32, String>; // flagged
}

impl TempoError {
    fn from_parse(problem: std::num::ParseIntError) -> TempoError {
        TempoError(problem.to_string())
    }
}

#[tauri::command]
fn describe() -> Result<String, String> {
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    fn reads(text: &str) -> Result<u32, String> {
        text.parse().map_err(|_| text.to_string())
    }
}
