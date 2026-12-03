// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Looks up the names and notes of an instrument's keyswitches for the pattern editor and the
//! Instrument page.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_keys::{instrument_label, HoldingTrack};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_names::file_format::{Section, KEYSWITCH_SLOT_COUNT};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, fill};
use llamatron_strings::{marks, messages, named};

use crate::document::settings::shown_octave;
use crate::document::uses::clip_slots_naming;
use crate::page_core::app::App;

pub const KEYSWITCH_NOTE_WIDTH: usize = 12;
/// Every one of these rows edits the same Keyswitch row of the pattern.
pub const SLOT_ROWS: [&str; 10] = [
    "keyswitch slot 0",
    "keyswitch slot 1",
    "keyswitch slot 2",
    "keyswitch slot 3",
    "keyswitch slot 4",
    "keyswitch slot 5",
    "keyswitch slot 6",
    "keyswitch slot 7",
    "keyswitch slot 8",
    "keyswitch slot 9",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keyswitch {
    pub name: Option<String>,
    pub note: Option<i64>,
}

pub fn slot_of_row(row: &str) -> Option<usize> {
    SLOT_ROWS.iter().position(|each| *each == row)
}

pub fn instrument_keyswitches(app: &App, instrument: Option<&str>) -> Vec<Keyswitch> {
    let empty = vec![Keyswitch::default(); KEYSWITCH_SLOT_COUNT as usize];
    let Some(name) = instrument else { return empty };
    let Some(held) = app.document.setlist().instrument(name) else {
        return empty;
    };
    let Some(slots) = held
        .stored_value(file_format::InstrumentSetting::KEYSWITCHES)
        .and_then(Data::as_list)
    else {
        return empty;
    };
    let mut keyswitches: Vec<Keyswitch> = slots
        .iter()
        .map(|slot| Keyswitch {
            name: slot
                .get(file_format::FileLayout::NAME)
                .and_then(Data::as_str)
                .map(str::to_string),
            note: slot
                .get(file_format::KeyswitchSetting::NOTE)
                .and_then(Data::as_i64),
        })
        .collect();
    keyswitches.resize(KEYSWITCH_SLOT_COUNT as usize, Keyswitch::default());
    keyswitches
}

pub fn slot_name(keyswitches: &[Keyswitch], slot: usize) -> String {
    match keyswitches
        .get(slot)
        .and_then(|keyswitch| keyswitch.name.clone())
    {
        Some(name) => name,
        None => named(
            marks::MSG_KEYSWITCH_SLOT_NAMED,
            &[(fill::SLOT, slot.into())],
        ),
    }
}

pub fn note_text(app: &App, note: i64) -> String {
    let octave = shown_octave(
        app.document.setlist(),
        note.div_euclid(HALF_STEPS_PER_OCTAVE),
    );
    let name = format!(
        "{}{octave}",
        SHARP_NAMES[note.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize]
    );
    named(
        marks::MSG_KEYSWITCH_NOTE,
        &[
            (fill::NAME, name.as_str().into()),
            (fill::NUMBER, note.into()),
        ],
    )
}

/// The key of the instrument a track of a song plays through.
fn instrument_key(setlist: &Setlist, song: &str, track: &str) -> Option<String> {
    let held = setlist.song(song)?;
    match held.instrument_owner(track) {
        Some(owner) => Some(HoldingTrack { song, track: owner }.key()),
        None => held.track(track)?.instrument_name(),
    }
}

/// Returns the instrument's key, if it is certain, and the text to show above the slots. It is
/// certain if the editor was opened from a clip, or if every track that plays the pattern has the
/// same instrument.
pub fn keyswitch_instrument(
    app: &App,
    pattern: &str,
    opened_track: Option<&str>,
) -> (Option<String>, String) {
    let setlist = app.document.setlist();
    let current = app.document.current_song_name();
    let opened = opened_track.filter(|track| app.document.song().track(track).is_some());
    let mut names: Vec<Option<String>> = Vec::new();
    if let Some(track) = opened {
        names.push(instrument_key(setlist, current, track));
    } else {
        for (song, _, _, track) in clip_slots_naming(setlist, Section::PATTERNS, pattern) {
            let instrument = instrument_key(setlist, &song, &track);
            if !names.contains(&instrument) {
                names.push(instrument);
            }
        }
    }
    if let [Some(only)] = names.as_slice() {
        return (Some(only.clone()), instrument_label(only).to_string());
    }
    if names.len() > 1 {
        return (
            None,
            messages::MSG_KEYSWITCH_SEVERAL_INSTRUMENTS.to_string(),
        );
    }
    (None, messages::MSG_KEYSWITCH_NO_INSTRUMENT.to_string())
}

fn used_slots(app: &App, pattern: &str) -> Vec<usize> {
    let mut used = Vec::new();
    let Some(held) = app.document.setlist().pattern(pattern) else {
        return used;
    };
    for step in 0..held.step_count().max(0) as usize {
        let written = crate::music::patterns::value(held, file_format::Row::KEYSWITCH, step);
        let slots = written.and_then(Data::as_list).unwrap_or(&[]);
        used.extend(
            slots
                .iter()
                .filter_map(Data::as_whole)
                .map(|slot| slot as usize),
        );
    }
    used
}

pub fn slot_rows(app: &App, pattern: &str, opened_track: Option<&str>) -> (Vec<usize>, String) {
    let (instrument, hint) = keyswitch_instrument(app, pattern, opened_track);
    let mut used = used_slots(app, pattern);
    let Some(instrument) = instrument else {
        used.sort_unstable();
        used.dedup();
        return (used, hint);
    };
    let mapped = instrument_keyswitches(app, Some(&instrument))
        .iter()
        .enumerate()
        .filter(|(_, keyswitch)| **keyswitch != Keyswitch::default())
        .map(|(slot, _)| slot)
        .collect::<Vec<_>>();
    used.extend(mapped);
    used.sort_unstable();
    used.dedup();
    (
        used,
        named(
            messages::MSG_KEYSWITCH_SECTION_HINT,
            &[(fill::INSTRUMENT, hint.as_str().into())],
        ),
    )
}
