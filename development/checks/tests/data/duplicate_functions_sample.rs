// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check for duplicate functions: each function the check must report carries the mark `flagged`.

/// The same code with other names and another literal.
fn loudest_note(notes: &[Note], most: i64) -> Option<i64> { // flagged
    let mut found = None;
    for note in notes.iter().filter(|note| note.velocity < most) {
        found = Some(found.unwrap_or(0).max(note.velocity));
    }
    found
}

impl Clips {
    fn longest_clip(clips: &[Clip], limit: i64) -> Option<i64> { // flagged
        let mut longest = None;
        for clip in clips.iter().filter(|clip| clip.length < limit) {
            longest = Some(longest.unwrap_or(1).max(clip.length));
        }
        longest
    }
}

/// The same shape, but one name where the two above have two: `most` is read twice.
fn highest_note(notes: &[Note], most: i64) -> Option<i64> {
    let mut found = None;
    for note in notes.iter().filter(|note| note.velocity < most) {
        found = Some(found.unwrap_or(0).max(most.velocity));
    }
    found
}

/// The same code laid out on one line and, its names longer, over several, where each list ends in a comma.
fn step_at(set: &Set, name: &str, at: usize) -> Option<Step> { // flagged
    let pattern = set.pattern(name).or(set.first(name))?;
    pattern.step(at, name, set.length(name)).filter(|step| step.is_on)
}

fn automation_at( // flagged
    arrangement: &Arrangement,
    automation_name: &str,
    place_in_the_scene: usize,
) -> Option<AutomationPoint> {
    let automation = arrangement
        .automation(automation_name)
        .or(arrangement.first_automation(automation_name))?;
    automation
        .point(
            place_in_the_scene,
            automation_name,
            arrangement.length_in_steps(automation_name),
        )
        .filter(|point| point.is_drawn)
}

/// The same code, but for a result where one succeeds and the other fails.
fn found_track(set: &Set, name: &str) -> Result<Track, Track> {
    let track = set.track(name).unwrap_or(set.first(name));
    let is_empty = track.clips(name).filter(|clip| clip.is_on).is_none();
    Ok(track.named(name, is_empty))
}

fn missing_track(set: &Set, name: &str) -> Result<Track, Track> {
    let track = set.track(name).unwrap_or(set.first(name));
    let is_empty = track.clips(name).filter(|clip| clip.is_on).is_none();
    Err(track.named(name, is_empty))
}

/// Two types that implement a trait with the same code.
impl Address for ScaleAddress {
    fn write(&self, set: &mut Set, value: Value) -> Result<(), AddressError> { // flagged
        let scale = set.scale_mut(&self.name).ok_or(AddressError::NoSuchScale)?;
        scale.write(value).map_err(AddressError::Refused)
    }
}

impl Address for GrooveAddress {
    fn write(&self, set: &mut Set, value: Value) -> Result<(), AddressError> { // flagged
        let groove = set.groove_mut(&self.name).ok_or(AddressError::NoSuchGroove)?;
        groove.write(value).map_err(AddressError::Refused)
    }
}

/// Two tables, each giving a value for each case, have nothing in common.
impl Unit {
    fn label(self) -> &'static str {
        match self {
            Unit::Milliseconds => MSG_MILLISECONDS,
            Unit::Seconds => MSG_SECONDS,
            Unit::Hertz => MSG_HERTZ,
            Unit::Percent => MSG_PERCENT,
        }
    }
}

impl Section {
    fn heading(self) -> &'static str {
        match self {
            Section::Patterns => MSG_PATTERNS,
            Section::Scales => MSG_SCALES,
            Section::Mixers => MSG_MIXERS,
            Section::Grooves => MSG_GROOVES,
        }
    }
}

/// Two functions too short to be worth writing once.
fn tempo(song: &Song) -> i64 {
    song.get(&TEMPO)
}

fn length(clip: &Clip) -> i64 {
    clip.get(&LENGTH)
}

/// A test repeats itself on purpose.
#[cfg(test)]
mod tests {
    fn quietest_note(notes: &[Note], most: i64) -> Option<i64> {
        let mut found = None;
        for note in notes.iter().filter(|note| note.velocity < most) {
            found = Some(found.unwrap_or(0).max(note.velocity));
        }
        found
    }
}
