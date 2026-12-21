// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a kit pattern's grid: the voices of the kit that plays it, and any other sound that it hits.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::drums::{HIGHEST_GM_DRUM, LOWEST_GM_DRUM};
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::spoken::capitalized;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::synth::oscillators::kit::Kit;
use llamatron_synthesis::synth::sound::settings;

use crate::addresses::scope::ReadScope;
use crate::objects::ids::TrackId;
use crate::objects::instrument::listened_instrument::{listened_instrument, ListenInstrument};
use crate::objects::instrument::{Instrument, SOUND};

/// A drum sound of a kit, by its General MIDI number, and what a person sees it called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitRow {
    pub sound: i64,
    pub name: String,
}

/// The line of a kit's grid a voice is drawn on, or the voice drawn on a line, among a count of voices: the first voice
/// is on the last line.
pub fn voice_line(voice: usize, count: usize) -> usize {
    count.saturating_sub(voice + 1)
}

/// What General MIDI calls a drum sound, or its number if it has no name.
fn gm_name(sound: i64) -> String {
    let found = MSG_DRUM_NAMES.iter().find(|(number, _)| *number == sound);
    found.map_or(sound.to_string(), |(_, name)| capitalized(name))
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

/// The voices of a kit pattern's instrument, General MIDI's drums for one that is not a built-in kit, and after them the
/// sounds that the pattern hits and the instrument has no voice for.
pub fn kit_rows(scope: ReadScope<'_>, pattern: &str, opened_track: Option<TrackId>) -> Vec<KitRow> {
    let setlist = scope.setlist();
    let instrument = match listened_instrument(scope, pattern, opened_track) {
        ListenInstrument::Held(key) => setlist.instrument(&key),
        ListenInstrument::New(_) | ListenInstrument::Trial => None,
    };
    let is_mechadrum = instrument.is_none_or(Instrument::is_built_in);
    let mut rows = if is_mechadrum { mechadrum_rows(instrument) } else { gm_rows() };
    let hit = setlist.pattern(pattern).map(|kit| kit.hits().sounds());
    for sound in hit.unwrap_or_default() {
        if rows.iter().all(|row| row.sound != sound) {
            let name = gm_name(sound);
            rows.push(KitRow { sound, name });
        }
    }
    rows
}
