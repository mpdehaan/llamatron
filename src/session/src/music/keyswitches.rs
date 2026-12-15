// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Looks up the names and notes of an instrument's keyswitches for the pattern editor and the
//! Instrument page.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{SetSectionWords, KEYSWITCH_SLOT_COUNT};
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME};
use llamatron_model::objects::instrument::owner::instrument_label;
use llamatron_model::objects::instrument::KEYSWITCHES;
use llamatron_model::objects::setlist::shown::shown_octave;
use llamatron_model::objects::setlist::uses::clip_slots_naming;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{marks, messages};

use crate::document::listened_instrument::instrument_key;
use crate::document::Document;
use crate::prelude::*;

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

pub fn slot_of_row(row: &str) -> Option<usize> {
    SLOT_ROWS.iter().position(|each| *each == row)
}

/// The instrument's keyswitch in each slot of its map, an empty one where it has none.
pub fn instrument_keyswitches(
    document: &Document,
    instrument: Option<&str>,
) -> Vec<NamedKeyswitch> {
    let found = instrument.and_then(|name| document.setlist().instrument(name));
    let slots = found.map_or_else(Vec::new, |found| found.get(&KEYSWITCHES));
    let mut keyswitches: Vec<NamedKeyswitch> =
        slots.into_iter().map(Option::unwrap_or_default).collect();
    keyswitches.resize(KEYSWITCH_SLOT_COUNT as usize, NamedKeyswitch::default());
    keyswitches
}

pub fn slot_name(keyswitches: &[NamedKeyswitch], slot: usize) -> String {
    match keyswitches.get(slot).and_then(|keyswitch| keyswitch.own(&NAME)) {
        Some(name) => name,
        None => named(marks::MSG_KEYSWITCH_SLOT_NAMED, &[(fill::SLOT, slot.into())]),
    }
}

pub fn note_text(setlist: &Setlist, note: i64) -> String {
    let name = note_name(setlist, note);
    named(
        marks::MSG_KEYSWITCH_NOTE,
        &[(fill::NAME, name.as_str().into()), (fill::NUMBER, note.into())],
    )
}

/// A MIDI note's name with its octave, in the set's numbering of octaves, such as C#3.
pub fn note_name(setlist: &Setlist, note: i64) -> String {
    let octave = shown_octave(setlist, note.div_euclid(HALF_STEPS_PER_OCTAVE));
    format!("{}{octave}", SHARP_NAMES[note.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize])
}

/// Returns the instrument's key, if it is certain, and the text to show above the slots. It is
/// certain if the editor was opened from a clip, or if every track that plays the pattern has the
/// same instrument.
pub fn keyswitch_instrument(
    document: &Document,
    pattern: &str,
    opened_track: Option<&str>,
) -> (Option<String>, String) {
    let setlist = document.setlist();
    let current = document.current_song_name();
    let opened = opened_track.filter(|track| document.song().track(track).is_some());
    let mut names: Vec<Option<String>> = Vec::new();
    if let Some(track) = opened {
        names.push(instrument_key(setlist, current, track));
    } else {
        for (song, _, _, track) in clip_slots_naming(setlist, SetSectionWords::PATTERNS, pattern) {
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
        return (None, messages::MSG_KEYSWITCH_SEVERAL_INSTRUMENTS.to_string());
    }
    (None, messages::MSG_KEYSWITCH_NO_INSTRUMENT.to_string())
}

fn used_slots(document: &Document, pattern: &str) -> Vec<usize> {
    let mut used = Vec::new();
    let Some(held) = document.setlist().pattern(pattern) else {
        return used;
    };
    for step in 0..held.step_count().max(0) as usize {
        let written = llamatron_model::objects::pattern::notes::value(
            held,
            file_format::PatternRowWords::KEYSWITCH,
            step,
        );
        let slots = written.and_then(Data::as_list).unwrap_or(&[]);
        used.extend(slots.iter().filter_map(Data::as_whole).map(|slot| slot as usize));
    }
    used
}

pub fn slot_rows(
    document: &Document,
    pattern: &str,
    opened_track: Option<&str>,
) -> (Vec<usize>, String) {
    let (instrument, hint) = keyswitch_instrument(document, pattern, opened_track);
    let mut used = used_slots(document, pattern);
    let Some(instrument) = instrument else {
        used.sort_unstable();
        used.dedup();
        return (used, hint);
    };
    let mapped = instrument_keyswitches(document, Some(&instrument))
        .iter()
        .enumerate()
        .filter(|(_, keyswitch)| !keyswitch.is_empty())
        .map(|(slot, _)| slot)
        .collect::<Vec<_>>();
    used.extend(mapped);
    used.sort_unstable();
    used.dedup();
    (used, named(messages::MSG_KEYSWITCH_SECTION_HINT, &[(fill::INSTRUMENT, hint.as_str().into())]))
}
