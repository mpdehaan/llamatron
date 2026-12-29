// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes one song as text to read: its key, tempo and form, then section by section what every track plays, each
//! note by its beat and its name.

use std::collections::BTreeMap;

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::fundamentals::numerals::wizard_numeral;
use llamatron_model::objects::pattern::keyswitches::note_name;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::heard::{mean, HeardClip, HeardSection, HeardSong, SongNote, BEAT_TICKS};
use super::text::{
    MSG_NOTES_KEY_RISES, MSG_NOTES_MARKS, MSG_NOTES_SECTION, MSG_NOTES_SONG, MSG_NOTES_TRACK,
};

/// The marks after a note: a short one, and one louder or softer than the rest of its section.
const SHORT: &str = "'";
const LOUDER: &str = "!";
const SOFTER: &str = ",";
/// How short a short note is, in beats, and how far from the mean velocity a louder or a softer one is.
const SHORT_BEATS: f64 = 0.2;
const FAR_VELOCITY: f64 = 15.0;
/// The signs of a line: between a beat and its note, two notes struck together, two strikes and two bars; for a bar
/// that is silent, and for one that is the same as the bar before.
const AFTER_BEAT: &str = ":";
const TOGETHER: &str = "+";
const BETWEEN_STRIKES: &str = "  ";
const BETWEEN_BARS: &str = " | ";
const SILENT_BAR: &str = "-";
const SAME_BAR: &str = "=";
/// The places a beat is shown to: hundredths.
const BEAT_PLACES: f64 = 100.0;

/// The whole text of a song of a style.
pub(super) fn song_notes(style: &str, song: &HeardSong) -> String {
    let rises = song
        .plan
        .raised_key
        .map(|key| named(MSG_NOTES_KEY_RISES, &[(fill::KEY, key.into())]));
    let heading = [
        (fill::NAME, style.into()),
        (fill::NUMBER, song.seed.into()),
        (fill::KEY, song.plan.key.as_str().into()),
        (fill::TEXT, rises.unwrap_or_default().into()),
        (fill::TEMPO, (song.tempo as i64).into()),
        (fill::KIND, song.plan.song_type.word().into()),
    ];
    let mut lines = vec![named(MSG_NOTES_SONG, &heading), MSG_NOTES_MARKS.to_string()];
    let mut numbers = BTreeMap::new();
    for section in &song.sections {
        let number: &mut usize = numbers.entry(section.part.word()).or_default();
        *number += 1;
        lines.push(String::new());
        lines.push(section_heading(section, *number));
        let clips = section.sounding_clips();
        lines.extend(clips.map(|clip| track_line(clip, section.bars)));
    }
    lines.join("\n")
}

/// A section's kind and which of its kind it is, its bars, its Energy and its chords, a bar each.
fn section_heading(section: &HeardSection, number: usize) -> String {
    let chords: Vec<String> = section
        .chords
        .iter()
        .map(|chord| wizard_numeral(*chord, section.scale))
        .collect();
    let heading = [
        (fill::PART, section.part.word().into()),
        (fill::NUMBER, number.into()),
        (fill::BARS, section.bars.into()),
        (fill::VALUE, section.energy.into()),
        (fill::PROGRESSION, chords.join(" ").into()),
    ];
    named(MSG_NOTES_SECTION, &heading)
}

/// What a track plays in a section: its name, the mean velocity and length of its notes, and its bars.
fn track_line(clip: &HeardClip, bars: usize) -> String {
    let velocity = mean(clip.notes.iter().map(|note| note.velocity as f64)).unwrap_or_default();
    let length = mean(clip.notes.iter().map(SongNote::beats)).unwrap_or_default();
    let mut strikes = vec![Vec::new(); bars];
    for (tick, notes) in clip.strikes() {
        if let Some(bar) = strikes.get_mut(tick / TICKS_IN_A_BAR) {
            bar.push(strike_text(clip, &notes, velocity));
        }
    }
    let strikes: Vec<String> = strikes
        .iter()
        .map(|bar| bar.join(BETWEEN_STRIKES))
        .collect();
    let shown = strikes.iter().enumerate().map(|(place, bar)| match bar {
        bar if bar.is_empty() => SILENT_BAR,
        bar if place > 0 && strikes[place - 1] == *bar => SAME_BAR,
        bar => bar,
    });
    let line = [
        (fill::NAME, clip.track.as_str().into()),
        (fill::VELOCITY, velocity.into()),
        (fill::VALUE, length.into()),
        (
            fill::NOTES,
            shown.collect::<Vec<_>>().join(BETWEEN_BARS).into(),
        ),
    ];
    named(MSG_NOTES_TRACK, &line)
}

/// Notes struck together: their beat, their names where the track plays more than one drum or is no drum, and their
/// marks.
fn strike_text(clip: &HeardClip, notes: &[&SongNote], mean_velocity: f64) -> String {
    let beat = 1.0 + notes[0].place() as f64 / BEAT_TICKS as f64;
    let mut text = ((beat * BEAT_PLACES).round() / BEAT_PLACES).to_string();
    let first = clip.notes[0].pitch;
    if !clip.is_drum() || clip.notes.iter().any(|note| note.pitch != first) {
        let names = notes.iter().map(|note| sound_name(clip, note.pitch));
        text.push_str(AFTER_BEAT);
        text.push_str(&names.collect::<Vec<_>>().join(TOGETHER));
    }
    if notes.iter().any(|note| note.beats() < SHORT_BEATS) {
        text.push_str(SHORT);
    }
    let velocity = mean(notes.iter().map(|note| note.velocity as f64)).unwrap_or_default();
    if velocity >= mean_velocity + FAR_VELOCITY {
        text.push_str(LOUDER);
    }
    if velocity <= mean_velocity - FAR_VELOCITY {
        text.push_str(SOFTER);
    }
    text
}

/// What a track's pitch is: its note, or its drum by General MIDI's name.
fn sound_name(clip: &HeardClip, pitch: i64) -> String {
    let drum = MSG_DRUM_NAMES.iter().find(|(drum, _)| *drum == pitch);
    match drum.filter(|_| clip.is_drum()) {
        Some((_, name)) => name.to_string(),
        None => note_name(pitch),
    }
}
