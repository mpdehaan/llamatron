// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every subgenre the wizard registers has presets it can draw from, its types of song among them: every list holds
//! entries with weights above zero,
//! its variety is worth at least one choice, its tempos run slowest to fastest, each player and the drummer enter
//! their states in order within the Energy's range, every loop is a whole number of four-bar phrases, its major loops
//! never mix the flat side with iii, every form has a chorus, every drum state keeps time with accents, and no tune
//! plays on a voice sound.

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_music_theory::numeral::{KeyScale, Numeral, ScaleOrigin, III};
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::choices::{WizardChoices, ENERGY_CURVE, ENTRY_ORDER};
use llamatron_song_writing::energy::{LEAST_ENERGY, MOST_ENERGY};
use llamatron_song_writing::genres::{presets_of, SUBGENRES};
use llamatron_song_writing::shares::WeightedChoices;
use llamatron_song_writing::song_type::PresetGroup;
use llamatron_song_writing::subgenre::{ChordLoop, ScaleHarmony};
use llamatron_song_writing::touch::{Touch, TouchBar};

use super::made_song::MadeSong;

/// Two strokes, the fewest that can differ in loudness.
const PAIR: usize = 2;
/// The General MIDI choir and voice sounds, counted from 1: choir aahs, voice oohs and synth voice (SW22).
const VOICE_SOUNDS: [i64; 3] = [53, 54, 55];
/// The songs of a subgenre a test makes.
const SEEDS: std::ops::Range<i64> = 1..9;
/// The bars of a phrase: every chord loop is a whole number of phrases.
const LOOP_BARS: usize = 4;

/// Whether a loop of chords mixes chords borrowed from the minor key with the major key's iii, which fight: the
/// flat-side chords go with each other and with I, IV and V, never with the sharp side's iii.
fn mixes_sides(chords: &[Numeral]) -> bool {
    let has_borrowed = chords.iter().any(|chord| chord.side() == ScaleOrigin::BorrowedFromMinor);
    has_borrowed && chords.contains(&III)
}

/// The choice of a list with the greatest weight, the first of those that share it.
fn heaviest<T: Copy>(list: &WeightedChoices<T>) -> Option<T> {
    let greatest = list.entries().iter().map(|share| share.weight).fold(0.0, f64::max);
    list.entries().iter().find(|share| share.weight == greatest).map(|share| share.value)
}

#[test]
fn every_song_has_its_subgenres_usual_energy_curve_and_entry_order_whatever_its_seed() {
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let mut chosen = WizardChoices::new(subgenre, seed);
            let curve = heaviest(&subgenre.energy_curves);
            chosen.set(&ENERGY_CURVE, curve).expect("an energy curve");
            chosen.set(&ENTRY_ORDER, heaviest(&subgenre.entry_orders)).expect("an order");
            let (made, usual) = (MadeSong::of(subgenre, seed), MadeSong::from_choices(&chosen));
            assert!(made.song() == usual.song(), "{}, seed {seed}", subgenre.name);
        }
    }
}

#[test]
fn no_subgenres_tune_plays_on_a_choir_or_voice_sound() {
    for subgenre in SUBGENRES {
        assert!(!VOICE_SOUNDS.contains(&subgenre.tune_sound), "{}", subgenre.name);
    }
}

/// Whether a list can be drawn from: it holds entries, each weighed above zero.
#[cfg(test)]
fn can_be_drawn<T>(shares: &WeightedChoices<T>) -> bool {
    let entries = shares.entries();
    let weighed = entries.iter().all(|share| share.weight > 0.0);
    !entries.is_empty() && weighed
}

/// Every loop list of a scale's chords.
#[cfg(test)]
fn loop_lists(harmony: &ScaleHarmony) -> Vec<&WeightedChoices<ChordLoop>> {
    vec![&harmony.verse, &harmony.pre_chorus, &harmony.chorus, &harmony.bridge]
}

/// Whether a list of entries climbs in order and stays within the Energy's range.
#[cfg(test)]
fn enters_in_order(enters: &[i64]) -> bool {
    let in_range = enters.iter().all(|energy| (LEAST_ENERGY..=MOST_ENERGY).contains(energy));
    in_range && enters.is_sorted()
}

#[test]
fn every_subgenre_states_what_its_types_of_song_read_and_nothing_else() {
    for presets in SUBGENRES {
        let song_types = presets.song_types.entries().iter().map(|share| share.value);
        let groups = song_types.flat_map(|song_type| song_type.preset_groups());
        let read: BTreeSet<PresetGroup> = groups.copied().collect();
        let stated: BTreeSet<PresetGroup> = presets.by_type.stated().into_iter().collect();
        assert_eq!(stated, read, "{}", presets.name);
    }
}

#[test]
fn every_subgenre_list_can_be_drawn_from() {
    for presets in SUBGENRES {
        let name = presets.name;
        assert!(can_be_drawn(&presets.keys), "{name}: keys");
        assert!(can_be_drawn(&presets.harmony), "{name}: scales");
        assert!(can_be_drawn(&presets.song_types), "{name}: types of song");
        assert!(can_be_drawn(&presets.forms), "{name}: forms");
        assert!(can_be_drawn(&presets.energy_curves), "{name}: energy_curves");
        assert!(can_be_drawn(&presets.entry_orders), "{name}: entry orders");
    }
}

#[test]
fn every_subgenres_loops_can_be_drawn_from_and_its_tempos_rise() {
    for presets in SUBGENRES {
        let name = presets.name;
        let lists: Vec<&WeightedChoices<ChordLoop>> = presets
            .harmony
            .entries()
            .iter()
            .flat_map(|harmony| loop_lists(&harmony.value))
            .collect();
        assert!(lists.iter().all(|list| can_be_drawn(list)), "{name}: loops");
        assert!(presets.tempo.slowest <= presets.tempo.fastest, "{name}: tempo");
    }
}

#[test]
fn every_loop_is_a_whole_number_of_phrases() {
    for presets in SUBGENRES {
        for harmony in presets.harmony.entries() {
            let loops: Vec<&ChordLoop> = loop_lists(&harmony.value)
                .into_iter()
                .flat_map(WeightedChoices::entries)
                .map(|share| &share.value)
                .collect();
            assert!(
                loops
                    .iter()
                    .all(|chord_loop| !chord_loop.is_empty() && chord_loop.len() % LOOP_BARS == 0),
                "{}",
                presets.name
            );
        }
    }
}

#[test]
fn every_player_and_drummer_enters_its_states_in_order() {
    for presets in SUBGENRES {
        for player in presets.players {
            assert!(enters_in_order(&player.enters), "{}: {}", presets.name, player.track);
        }
        assert!(enters_in_order(&presets.drums.enters), "{}", presets.name);
    }
}

#[test]
fn no_major_loop_mixes_the_flat_side_with_iii() {
    for presets in SUBGENRES {
        let Some(major) = presets.harmony_in(KeyScale::Major) else {
            continue;
        };
        let loops: Vec<&ChordLoop> = loop_lists(major)
            .into_iter()
            .flat_map(WeightedChoices::entries)
            .map(|share| &share.value)
            .collect();
        assert!(loops.iter().all(|chord_loop| !mixes_sides(chord_loop)), "{}", presets.name);
    }
}

#[test]
fn every_form_has_a_chorus() {
    for presets in SUBGENRES {
        for form in presets.forms.entries() {
            let has_chorus = form.value.iter().any(|section| section.part == SectionKind::Chorus);
            assert!(has_chorus, "{}", presets.name);
        }
    }
}

/// Whether a bar's strokes on a piece, where it strikes more than once, come in more than one loudness.
#[cfg(test)]
fn is_accented(beats: &TouchBar) -> bool {
    let mut touches: Vec<Touch> = beats.iter().flatten().copied().collect();
    let strokes = touches.len();
    touches.dedup();
    strokes < PAIR || touches.len() > 1
}

#[test]
fn every_drum_state_keeps_time_with_accents_not_one_flat_loudness() {
    for presets in SUBGENRES {
        for bar in presets.drums.bars() {
            assert!(is_accented(&bar.cymbal_beats), "{}", presets.name);
        }
    }
}

#[test]
fn every_subgenre_is_found_by_its_genre_and_name() {
    for presets in SUBGENRES {
        let found = presets_of(presets.genre, presets.name).map(|found| found.name);
        assert_eq!(found, Some(presets.name));
    }
}
