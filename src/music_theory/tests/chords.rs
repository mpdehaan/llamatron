// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chords as Roman numerals: a borrowed chord names the minor scale it comes from, a loop that mixes the flat side
//! with iii is caught, and a change into home from V pulls hardest while no change pulls least.

use llamatron_music_theory::change_pull::pull_of;
use llamatron_music_theory::numeral::{
    mixes_sides, Numeral, FLAT_VI, FLAT_VII, I, III, IV, MINOR_IV, V, VI,
};
use llamatron_names::file_format::ScaleKind;

/// Each chord with the major key's degrees its root, third and fifth fall on, those the key does not hold left out.
const TONES_IN_KEY: [(Numeral, &[i64]); 7] = [
    (I, &[1, 3, 5]),
    (IV, &[4, 6, 1]),
    (V, &[5, 7, 2]),
    (VI, &[6, 1, 3]),
    (FLAT_VII, &[2, 4]),
    (FLAT_VI, &[1]),
    (MINOR_IV, &[4, 1]),
];

#[test]
fn a_borrowed_chord_comes_from_the_minor_scale_and_the_keys_own_from_none() {
    for borrowed in [FLAT_VII, FLAT_VI, MINOR_IV] {
        assert_eq!(borrowed.chord_scale(), Some(ScaleKind::MINOR));
    }
    for own in [I, IV, V, VI] {
        assert_eq!(own.chord_scale(), None);
    }
    assert!(I.is_home());
    assert!(!VI.is_home());
}

#[test]
fn a_chords_tones_are_the_major_keys_degrees_it_shares() {
    for (chord, tones) in TONES_IN_KEY {
        assert_eq!(chord.tones_in_key(), tones, "{chord:?}");
    }
}

#[test]
fn a_loop_mixes_sides_only_where_a_borrowed_chord_meets_iii() {
    assert!(!mixes_sides(&[I, FLAT_VII, IV, I]));
    assert!(!mixes_sides(&[I, V, VI, IV]));
    assert!(!mixes_sides(&[I, III, VI, IV]));
    assert!(mixes_sides(&[I, III, FLAT_VII, IV]));
}

#[test]
fn home_from_v_pulls_hardest_and_no_change_least() {
    let every = [I, III, IV, V, VI, FLAT_VI, FLAT_VII, MINOR_IV];
    let into_home = pull_of(V, I);
    for from in every {
        for to in every {
            let pull = pull_of(from, to);
            assert!(pull <= into_home, "{from:?} to {to:?}");
            assert!(pull >= pull_of(I, I), "{from:?} to {to:?}");
        }
    }
    assert!(pull_of(FLAT_VII, I) > pull_of(I, IV));
    assert!(pull_of(I, IV) > pull_of(V, VI));
    assert!(pull_of(V, VI) > pull_of(VI, IV));
}
