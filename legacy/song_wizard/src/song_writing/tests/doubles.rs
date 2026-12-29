// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lead's double of the last chorus's tune (218 A, WIZ-59.49): in every subgenre's songs, a tenor saxophone or a
//! guitar doubles an octave below, a flute an octave above, and no double passes its instrument's highest note.

use llamatron_music_theory::numeral::DEGREES_IN_A_SCALE;
use llamatron_music_theory::tune::midi_of;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::last_chorus::{fitting_double, Pitches};

const SEEDS: std::ops::Range<i64> = 1..5;
/// The General MIDI programs of a tenor saxophone, an overdriven guitar and a flute, and the highest notes the double
/// may reach on each, as MIDI note numbers.
const TENOR_SAXOPHONE: i64 = 67;
const OVERDRIVEN_GUITAR: i64 = 30;
const FLUTE: i64 = 74;
const SAXOPHONE_HIGHEST: i64 = 75;
const GUITAR_HIGHEST: i64 = 86;
const FLUTE_HIGHEST: i64 = 96;

/// A lead's sound, the octave its double moves the tune by, and the highest note the double may reach.
type Case = (i64, i64, i64);

/// Holds a lead's double of a song's first chorus to its octave and its instrument's highest note.
fn assert_double(chart: &Chart, (sound, moved, highest): Case) {
    let Some(chorus) = chart.sections.iter().find(|section| section.part == SectionKind::Chorus)
    else {
        return;
    };
    let frame = chart.frame;
    let pitches = Pitches::of(frame.key, frame.shape());
    let Some(line) = fitting_double(&chorus.tune, sound, &pitches).line(&chorus.tune) else {
        return;
    };
    let name = chart.subgenre.name;
    if let (Some(tune), Some(double)) = (chorus.tune.first(), line.first()) {
        assert_eq!(double.step - tune.step, moved, "{name}: {sound}");
    }
    let top =
        line.iter().map(|note| midi_of(note.step, pitches.tonic, pitches.shape)).max().unwrap_or(0);
    assert!(top <= highest, "{name}: {sound} reaches {top}");
}

#[test]
fn a_lead_doubles_in_the_octave_its_instrument_fits() {
    let cases = [
        (TENOR_SAXOPHONE, -DEGREES_IN_A_SCALE, SAXOPHONE_HIGHEST),
        (OVERDRIVEN_GUITAR, -DEGREES_IN_A_SCALE, GUITAR_HIGHEST),
        (FLUTE, DEGREES_IN_A_SCALE, FLUTE_HIGHEST),
    ];
    let charts = SUBGENRES
        .iter()
        .flat_map(|subgenre| SEEDS.map(|seed| Chart::write(&WizardChoices::new(subgenre, seed))));
    for chart in charts {
        for case in cases {
            assert_double(&chart, case);
        }
    }
}
