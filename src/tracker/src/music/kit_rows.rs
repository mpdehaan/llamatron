// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a kit pattern's grid: the voices of the kit that plays it, and any other sound that it hits.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::drums::{HIGHEST_GM_DRUM, LOWEST_GM_DRUM};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{Instrument, SOUND, SOUND_ENGINE};
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::spoken::capitalized;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::synth::oscillators::kit::Kit;
use llamatron_synthesis::synth::sound::settings;

use crate::document::listened_instrument::ListenInstrument;
use crate::document::Document;

/// A drum sound of a kit, by its General MIDI number, and what a person sees it called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KitRow {
    pub(crate) sound: i64,
    pub(crate) name: String,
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
pub(crate) fn kit_rows(
    document: &Document,
    pattern: &str,
    opened_track: Option<&str>,
) -> Vec<KitRow> {
    let setlist = document.setlist();
    let instrument = match document.listened_instrument(pattern, opened_track) {
        ListenInstrument::Held(key) => setlist.instrument(&key),
        ListenInstrument::New(_) => None,
    };
    let is_mechadrum = instrument.is_none_or(|own| own.get(&SOUND_ENGINE) == SoundEngine::Synth);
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

#[cfg(test)]
mod tests {
    use llamatron_midi::drums::GmDrum;
    use llamatron_synthesis::synth::oscillators::kit::text::MSG_KIT_VOICE_NAMES;

    use super::*;
    use crate::testing::sets::read_set;
    use crate::testing::test_names::BEAT;

    const SAMPLED_BEAT: &str = "sampled beat";

    fn names(pattern: &str) -> Vec<String> {
        let document = Document::new(read_set("pages/kits.yml"), None);
        let rows = kit_rows(&document, pattern, None);
        rows.into_iter().map(|row| row.name).collect()
    }

    #[test]
    fn a_built_in_kits_rows_are_its_voices_and_the_other_sounds_hit() {
        let shown = names(BEAT);
        let voices = MECHADRUM_SOUNDS.len();
        assert_eq!(shown[..voices], MSG_KIT_VOICE_NAMES);
        assert_eq!(shown[voices..], [gm_name(HIGHEST_GM_DRUM)]);
    }

    #[test]
    fn any_other_kits_rows_are_general_midis_drums() {
        let shown = names(SAMPLED_BEAT);
        assert_eq!(shown.len() as i64, HIGHEST_GM_DRUM - LOWEST_GM_DRUM + 1);
        assert!(shown.contains(&gm_name(GmDrum::COWBELL)));
    }
}
