// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a kit pattern's grid: the voices of the kit that plays it, and any other sound that it hits.

use llamatron_model::objects::instrument::Instrument;
use llamatron_names::file_format::{
    InstrumentKind, InstrumentSetting, KitVoiceSetting, HIGHEST_GM_DRUM, LOWEST_GM_DRUM,
    MECHADRUM_SOUNDS,
};
use llamatron_names::spec;
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::labels;
use llamatron_strings::spoken::capitalized;

use crate::document::listened_instrument::ListenedInstrument;
use crate::document::Document;

/// A drum sound of a kit, by its General MIDI number, and what a person sees it called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitRow {
    pub sound: i64,
    pub name: String,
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

/// The name a person gave one of a kit's voices, counted from 0.
fn given_name(instrument: Option<&Instrument>, voice: usize) -> Option<String> {
    let sound = instrument?.stored_value(InstrumentSetting::SOUND)?;
    let voices = sound.get(spec::OSCILLATORS)?.get(spec::KIT_VOICES)?;
    let name = voices.as_list()?.get(voice)?.get(KitVoiceSetting::NAME)?;
    name.as_str().map(str::to_string)
}

fn mechadrum_rows(instrument: Option<&Instrument>) -> Vec<KitRow> {
    let mut rows = Vec::new();
    for (voice, sound) in MECHADRUM_SOUNDS.iter().enumerate() {
        let own = labels::MSG_KIT_VOICE_NAMES.get(voice).copied();
        let name = given_name(instrument, voice).or(own.map(str::to_string));
        rows.push(KitRow {
            sound: *sound,
            name: name.unwrap_or_default(),
        });
    }
    rows
}

/// The voices of a kit pattern's instrument, General MIDI's drums for one that is not a built-in kit, and after them the
/// sounds that the pattern hits and the instrument has no voice for.
pub fn kit_rows(document: &Document, pattern: &str, opened_track: Option<&str>) -> Vec<KitRow> {
    let setlist = document.setlist();
    let instrument = match document.listened_instrument(pattern, opened_track) {
        ListenedInstrument::Held(key) => setlist.instrument(&key),
        ListenedInstrument::New(_) => None,
    };
    let is_mechadrum = instrument.is_none_or(|held| held.kind() == InstrumentKind::BUILT_IN);
    let mut rows = if is_mechadrum {
        mechadrum_rows(instrument)
    } else {
        gm_rows()
    };
    let hit = setlist.pattern(pattern).map(|held| held.hits().sounds());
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
    use llamatron_names::file_format::GmDrum;
    use llamatron_names::test_names::BEAT;

    use super::*;
    use crate::testing::sets::read_set;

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
        assert_eq!(shown[..voices], *labels::MSG_KIT_VOICE_NAMES);
        assert_eq!(shown[voices..], [gm_name(HIGHEST_GM_DRUM)]);
    }

    #[test]
    fn any_other_kits_rows_are_general_midis_drums() {
        let shown = names(SAMPLED_BEAT);
        assert_eq!(shown.len() as i64, HIGHEST_GM_DRUM - LOWEST_GM_DRUM + 1);
        assert!(shown.contains(&gm_name(GmDrum::COWBELL)));
    }
}
