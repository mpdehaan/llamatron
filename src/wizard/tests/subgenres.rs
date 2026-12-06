// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every subgenre the wizard registers has presets it can draw from: every list holds entries with weights above zero,
//! its variety is worth at least one choice, its tempos run slowest to fastest, each player and the drummer enter
//! their states in order within the Energy's range, its major loops never mix the flat side with iii, and every form
//! has a chorus.

use llamatron_music_theory::numeral::{mixes_sides, KeyScale};
use llamatron_wizard::chart::Part;
use llamatron_wizard::energy::{LEAST_ENERGY, MOST_ENERGY};
use llamatron_wizard::genres::{presets_of, SUBGENRES};
use llamatron_wizard::shares::Shares;
use llamatron_wizard::subgenre::{ChordLoop, ScaleHarmony};

/// Whether a list can be drawn from: it holds entries, each weighed above zero, worth at least one choice.
#[cfg(test)]
fn can_be_drawn<T>(shares: &Shares<T>) -> bool {
    let entries = shares.entries();
    let weighed = entries.iter().all(|share| share.weight > 0.0);
    !entries.is_empty() && weighed && shares.effective_number() >= 1.0
}

/// Every loop list of a scale's chords.
#[cfg(test)]
fn loop_lists(harmony: &ScaleHarmony) -> Vec<&Shares<ChordLoop>> {
    vec![
        &harmony.verse,
        &harmony.pre_chorus,
        &harmony.chorus,
        &harmony.bridge,
    ]
}

/// Whether a list of entries climbs in order and stays within the Energy's range.
#[cfg(test)]
fn enters_in_order(enters: &[i64]) -> bool {
    let in_range = enters
        .iter()
        .all(|energy| (LEAST_ENERGY..=MOST_ENERGY).contains(energy));
    in_range && enters.is_sorted()
}

#[test]
fn every_subgenre_list_can_be_drawn_from() {
    for presets in SUBGENRES {
        let name = presets.name;
        assert!(can_be_drawn(&presets.keys), "{name}: keys");
        assert!(can_be_drawn(&presets.harmony), "{name}: scales");
        assert!(can_be_drawn(&presets.forms), "{name}: forms");
        assert!(can_be_drawn(&presets.arcs), "{name}: arcs");
        let lists: Vec<&Shares<ChordLoop>> = presets
            .harmony
            .entries()
            .iter()
            .flat_map(|harmony| loop_lists(&harmony.value))
            .collect();
        assert!(lists.iter().all(|list| can_be_drawn(list)), "{name}: loops");
        assert!(
            presets.tempo.slowest <= presets.tempo.fastest,
            "{name}: tempo"
        );
    }
}

#[test]
fn every_player_and_drummer_enters_its_states_in_order() {
    for presets in SUBGENRES {
        for player in presets.players {
            assert!(
                enters_in_order(&player.enters),
                "{}: {}",
                presets.name,
                player.track
            );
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
            .flat_map(Shares::entries)
            .map(|share| &share.value)
            .collect();
        assert!(
            loops.iter().all(|chord_loop| !mixes_sides(*chord_loop)),
            "{}",
            presets.name
        );
    }
}

#[test]
fn every_form_has_a_chorus() {
    for presets in SUBGENRES {
        for form in presets.forms.entries() {
            let has_chorus = form
                .value
                .iter()
                .any(|section| section.part == Part::Chorus);
            assert!(has_chorus, "{}", presets.name);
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
