// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Looks up the names and notes of an instrument's keyswitches for the pattern editor and the
//! Instrument page.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named};

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format;
use crate::file::constants::file_format::{SetSectionWords, KEYSWITCH_SLOT_COUNT};
use crate::objects::ids::TrackId;
use crate::objects::instrument::listened_instrument::instrument_key;
use crate::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use crate::objects::instrument::Instrument;
use crate::objects::setlist::shown::{shown_note_name, shown_octave};
use crate::objects::setlist::uses::clip_slots_naming;
use crate::values::note::Spelling;
use crate::values::tables::note::SHARP_NAMES;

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
    scope: ReadScope<'_>,
    instrument: Option<&str>,
) -> Vec<NamedKeyswitch> {
    let found = instrument.and_then(|name| scope.setlist().instrument(name));
    let slots = found.map_or_else(Vec::new, Instrument::keyswitch_map);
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

/// A slot by its number and its keyswitch's name, or by its number alone where it has none.
pub(crate) fn numbered_slot_name(keyswitches: &[NamedKeyswitch], slot: usize) -> String {
    let name = slot_name(keyswitches, slot);
    if keyswitches.get(slot).is_none_or(|keyswitch| keyswitch.own(&NAME).is_none()) {
        return name;
    }
    let words = [(fill::SLOT, slot.into()), (fill::NAME, name.as_str().into())];
    named(marks::MSG_KEYSWITCH_SLOT_AND_NAME, &words)
}

pub fn note_text(note: i64) -> String {
    let name = note_name(note);
    named(
        marks::MSG_KEYSWITCH_NOTE,
        &[(fill::NAME, name.as_str().into()), (fill::NUMBER, note.into())],
    )
}

/// A MIDI note's name with its octave, as every page shows it, such as C#3.
pub fn note_name(note: i64) -> String {
    let name = SHARP_NAMES[note.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize];
    shown_note_name(Spelling { name, octave: note.div_euclid(HALF_STEPS_PER_OCTAVE) })
}

/// A MIDI note's octave, by the number every page shows it as.
pub fn note_octave(note: i64) -> i64 {
    shown_octave(note.div_euclid(HALF_STEPS_PER_OCTAVE))
}

/// A keyswitch's note moved by some semitones within its octave, as the Keyswitch Map's note picker moves it, stopping
/// at the octave's ends and at the highest MIDI note.
pub fn note_within_octave(note: i64, by: i64) -> i64 {
    let within = note.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let moved = (within + by).clamp(0, HALF_STEPS_PER_OCTAVE - 1);
    (note - within + moved).min(MAX_MIDI_NUMBER)
}

/// A keyswitch's note moved to a pitch class within its octave, as a click on a key of the Keyswitch Map's note picker
/// moves it, stopping at the highest MIDI note.
pub fn note_at_pitch_class(note: i64, pitch_class: i64) -> i64 {
    note_within_octave(note, pitch_class - note.rem_euclid(HALF_STEPS_PER_OCTAVE))
}

/// A keyswitch's note moved by some octaves, as the Keyswitch Map's note picker moves it, staying where the move would
/// leave the MIDI notes.
pub fn note_by_octaves(note: i64, by: i64) -> i64 {
    let moved = note + by * HALF_STEPS_PER_OCTAVE;
    if (MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&moved) {
        moved
    } else {
        note
    }
}

/// The note the Keyswitch Map's note picker opens on for a slot with none: the note above the map's highest, else the
/// lowest MIDI note.
pub fn next_keyswitch_note(keyswitches: &[NamedKeyswitch]) -> i64 {
    let highest = keyswitches.iter().filter_map(|keyswitch| keyswitch.own(&NOTE)).max();
    highest.map_or(MIN_MIDI_NUMBER, |highest| (highest + 1).min(MAX_MIDI_NUMBER))
}

/// The key of the instrument that plays a pattern, where it is certain: where the pattern's page was opened from a clip,
/// or where every track that plays the pattern has the same instrument.
pub fn keyswitch_instrument(
    scope: ReadScope<'_>,
    pattern: &str,
    opened_track: Option<TrackId>,
) -> Option<String> {
    let setlist = scope.setlist();
    let current = scope.song_name();
    let opened = opened_track.filter(|track| scope.song().track(*track).is_some());
    let mut names: Vec<Option<String>> = Vec::new();
    if let Some(track) = opened {
        names.push(instrument_key(setlist, current, track));
    } else {
        for (song, _, track) in clip_slots_naming(setlist, SetSectionWords::PATTERNS, pattern) {
            let instrument = instrument_key(setlist, &song, track);
            if !names.contains(&instrument) {
                names.push(instrument);
            }
        }
    }
    match names.as_slice() {
        [only] => only.clone(),
        _ => None,
    }
}

fn used_slots(scope: ReadScope<'_>, pattern: &str) -> Vec<usize> {
    let mut used = Vec::new();
    let Some(held) = scope.setlist().pattern(pattern) else {
        return used;
    };
    for step in 0..held.step_count().max(0) as usize {
        let written = crate::objects::pattern::notes::value(
            held,
            file_format::PatternRowWords::KEYSWITCH,
            step,
        );
        let slots = written.and_then(Data::as_list).unwrap_or(&[]);
        used.extend(slots.iter().filter_map(Data::as_whole).map(|slot| slot as usize));
    }
    used
}

/// The keyswitch slots a pattern's rows show, in order: those its steps use, and where its instrument is certain (as
/// `keyswitch_instrument` finds it), those its instrument's keyswitches name.
pub fn slot_rows(scope: ReadScope<'_>, pattern: &str, instrument: Option<&str>) -> Vec<usize> {
    let mut used = used_slots(scope, pattern);
    let Some(instrument) = instrument else {
        used.sort_unstable();
        used.dedup();
        return used;
    };
    let mapped = instrument_keyswitches(scope, Some(instrument))
        .iter()
        .enumerate()
        .filter(|(_, keyswitch)| !keyswitch.is_empty())
        .map(|(slot, _)| slot)
        .collect::<Vec<_>>();
    used.extend(mapped);
    used.sort_unstable();
    used.dedup();
    used
}
