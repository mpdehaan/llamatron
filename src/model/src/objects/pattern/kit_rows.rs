// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a kit pattern's grid: the voices of the kit that plays it, and any other sound that it hits.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::drums::{HIGHEST_GM_DRUM, LOWEST_GM_DRUM};
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::spoken::capitalized;
use llamatron_strings::utils::pairs::lookup;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::synth::oscillators::kit::Kit;
use llamatron_synthesis::synth::sound::settings;

use crate::addresses::scope::ReadScope;
use crate::objects::ids::TrackId;
use crate::objects::instrument::listened_instrument::listened_instrument;
use crate::objects::instrument::{Instrument, SOUND};
use crate::objects::song::Song;
use crate::objects::track::Track;

/// A drum sound of a kit, by its General MIDI number, and what a person sees it called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitRow {
    pub sound: i64,
    pub name: String,
}

/// Some rows as a page lists them from the top, each with its number, which counts from the lowest.
pub fn rows_from_highest(rows: &[KitRow]) -> impl Iterator<Item = (i64, &KitRow)> {
    rows.iter().enumerate().rev().map(|(number, row)| (number as i64, row))
}

/// What General MIDI calls a drum sound, or its number if it has no name.
fn gm_name(sound: i64) -> String {
    lookup(MSG_DRUM_NAMES, &sound).map_or(sound.to_string(), |name| capitalized(name))
}

fn gm_rows() -> Vec<KitRow> {
    let mut rows = Vec::new();
    for sound in LOWEST_GM_DRUM..=HIGHEST_GM_DRUM {
        let name = gm_name(sound);
        rows.push(KitRow { sound, name });
    }
    rows
}

/// A kit's voices by the names its object gives them: each its own, else its slot's.
fn mechadrum_rows(instrument: Option<&Instrument>) -> Vec<KitRow> {
    let sound = instrument.and_then(|instrument| instrument.own(&SOUND));
    let oscillators = sound.and_then(|sound| sound.own(&settings::OSCILLATORS));
    let voices = Kit::of(&oscillators.unwrap_or(Data::Null)).voices();
    let named = |(slot, sound): (usize, &i64)| {
        let name = voices.item(slot + 1).map(|voice| voice.name.clone());
        KitRow { sound: *sound, name: name.unwrap_or_default() }
    };
    MECHADRUM_SOUNDS.iter().enumerate().map(named).collect()
}

/// The voices of a kit pattern's instrument, General MIDI's drums for one that is not a built-in kit.
fn instrument_rows(
    scope: ReadScope<'_>,
    pattern: &str,
    opened_track: Option<TrackId>,
) -> Vec<KitRow> {
    let listened = listened_instrument(scope, pattern, opened_track);
    voice_rows(listened.key().and_then(|key| scope.setlist().instrument(key)))
}

/// The voices of an instrument, General MIDI's drums for one that is not a built-in kit.
fn voice_rows(instrument: Option<&Instrument>) -> Vec<KitRow> {
    let is_mechadrum = instrument.is_none_or(Instrument::is_built_in);
    if is_mechadrum {
        mechadrum_rows(instrument)
    } else {
        gm_rows()
    }
}

/// The drums of the kit that a track plays, each by the note that the track sends for it: those of some notes alone.
pub fn drums_of_notes(song: &Song, track: &Track, notes: &[i64]) -> Vec<KitRow> {
    let instrument = song.instrument_of(track);
    let changed = instrument.map(Instrument::kit_notes).unwrap_or_default();
    let mut rows = voice_rows(instrument);
    for row in &mut rows {
        row.sound = lookup(&changed, &row.sound).copied().unwrap_or(row.sound);
    }
    let mut rows = rows_with_sounds(rows, notes);
    rows.retain(|row| notes.contains(&row.sound));
    rows
}

/// Some rows, and after them those of the sounds that they do not have.
fn rows_with_sounds(mut rows: Vec<KitRow>, sounds: &[i64]) -> Vec<KitRow> {
    for sound in sounds {
        if rows.iter().all(|row| row.sound != *sound) {
            rows.push(KitRow { sound: *sound, name: gm_name(*sound) });
        }
    }
    rows
}

/// The voices of a kit pattern's instrument, and after them the sounds that the pattern hits and the instrument has no
/// voice for.
pub fn kit_rows(scope: ReadScope<'_>, pattern: &str, opened_track: Option<TrackId>) -> Vec<KitRow> {
    let hit = scope.setlist().pattern(pattern).map(|kit| kit.hits().sounds());
    let rows = instrument_rows(scope, pattern, opened_track);
    rows_with_sounds(rows, &hit.unwrap_or_default())
}

/// The rows that a kit pattern had when its sounds were these, in the same order.
pub(super) fn fixed_kit_rows(scope: ReadScope<'_>, pattern: &str, sounds: &[i64]) -> Vec<KitRow> {
    rows_with_sounds(instrument_rows(scope, pattern, None), sounds)
}
