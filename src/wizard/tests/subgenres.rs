// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every subgenre the wizard registers has presets it can draw from: every list holds entries with weights above zero,
//! its variety is worth at least one choice, its tempos run slowest to fastest, and its loops never mix the flat side
//! with iii.

use llamatron_music_theory::numeral::mixes_sides;
use llamatron_wizard::genres::{presets_of, SUBGENRES};
use llamatron_wizard::shares::Shares;

/// Whether a list can be drawn from: it holds entries, each weighed above zero, worth at least one choice.
#[cfg(test)]
fn can_be_drawn<T>(shares: &Shares<T>) -> bool {
    let entries = shares.entries();
    let weighed = entries.iter().all(|share| share.weight > 0.0);
    !entries.is_empty() && weighed && shares.effective_number() >= 1.0
}

#[test]
fn every_subgenre_list_can_be_drawn_from() {
    for presets in SUBGENRES {
        let name = presets.name;
        assert!(can_be_drawn(&presets.keys), "{name}: keys");
        assert!(can_be_drawn(&presets.verse_loops), "{name}: verse loops");
        assert!(can_be_drawn(&presets.chorus_loops), "{name}: chorus loops");
        assert!(can_be_drawn(&presets.kick_bars), "{name}: kick bars");
        assert!(
            presets.tempo.slowest <= presets.tempo.fastest,
            "{name}: tempo"
        );
    }
}

#[test]
fn no_subgenre_loop_mixes_the_flat_side_with_iii() {
    for presets in SUBGENRES {
        let loops = presets
            .verse_loops
            .entries()
            .iter()
            .chain(presets.chorus_loops.entries());
        for chord_loop in loops {
            assert!(
                !mixes_sides(&chord_loop.value),
                "{}: {:?}",
                presets.name,
                chord_loop.value
            );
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
