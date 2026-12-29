// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The riff written first: each kind's riff starts on the one with its root struck hardest and leaves gaps (the
//! octave bass excepted, which runs in eighths); a tune note that would land on a riff hit moves into a gap of its half
//! bar; in a hard rock song the guitar carries the riff in the verses and choruses, and not in a solo; and a funk
//! song's chorus is a chant over its bass groove.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::objects::song::constants::genres::{FUNK, FUNK_GENRE, HARD_ROCK, ROCK};
use llamatron_music_theory::tune::{TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_song_writing::band::{HitTone, PlayerRole};
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::phrase_structures::PhraseStructure;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::riff::{drawn_riff, RiffKind, RiffStyle};
use llamatron_song_writing::subgenre::{EIGHTHS_IN_A_BAR, TICKS_IN_A_BAR};
use llamatron_song_writing::touch::Touch;

const SEEDS: [i128; 4] = [1, 2, 3, 5];
const KINDS: [RiffKind; 4] =
    [RiffKind::GuitarRiff, RiffKind::KeyboardFigure, RiffKind::BassGroove, RiffKind::OctaveBass];
const STEP: i64 = 30;

#[test]
fn every_riff_starts_on_the_one_with_its_root_struck_hardest_and_leaves_gaps() {
    for kind in KINDS {
        for seed in SEEDS {
            let style = RiffStyle { role: PlayerRole::Chords, kind };
            let riff = drawn_riff(style, &mut MersenneTwister::new(Seed::Whole(seed)));
            let first = riff.hits.first().expect("a riff has hits");
            assert_eq!(
                (first.at, first.tone, first.touch),
                (0, HitTone::Root, Touch::Accent),
                "{kind:?}"
            );
            let gapped = riff.hits.len() < EIGHTHS_IN_A_BAR;
            assert!(gapped || kind == RiffKind::OctaveBass, "{kind:?}");
        }
    }
}

#[test]
fn a_tune_note_on_a_riff_hit_moves_into_a_gap_of_its_half_bar() {
    let style = RiffStyle { role: PlayerRole::Chords, kind: RiffKind::GuitarRiff };
    let riff = drawn_riff(style, &mut MersenneTwister::new(Seed::Whole(SEEDS[0])));
    let on_the_one = TuneNote { start: 0, length: TICKS_IN_A_BAR, step: STEP };
    let moved = riff.tune_in_gaps(&[on_the_one]);
    let start = moved.first().map_or(0, |note| note.start);
    let struck: Vec<usize> = riff.hits.iter().map(|hit| hit.at * TICKS_IN_AN_EIGHTH).collect();
    let half_bar = TICKS_IN_A_BAR / 2;
    let has_gap = (0..half_bar).step_by(TICKS_IN_AN_EIGHTH).any(|tick| !struck.contains(&tick));
    assert!(!has_gap || (!struck.contains(&start) && start < half_bar), "{start}: {struck:?}");
}

#[test]
fn in_a_hard_rock_song_the_guitar_carries_the_riff_in_verses_and_choruses_not_in_a_solo() {
    let subgenre = presets_of(ROCK, HARD_ROCK).expect("the wizard writes hard rock");
    for seed in SEEDS {
        let chart = Chart::write(&WizardChoices::new(subgenre, seed as i64));
        let carrier = chart
            .band
            .iter()
            .position(|member| member.style.role == PlayerRole::Chords)
            .expect("hard rock has a guitar");
        assert!(chart.riff_of(carrier).is_some(), "seed {seed}");
        for section in &chart.sections {
            let riffs = chart.plays_riff(carrier, section);
            let expected = matches!(
                section.part,
                SectionKind::Intro | SectionKind::Verse | SectionKind::Chorus
            );
            assert_eq!(riffs, expected, "seed {seed}, {:?}", section.part);
        }
    }
}

#[test]
fn a_funk_songs_chorus_is_a_chant_over_its_bass_groove() {
    let subgenre = presets_of(FUNK_GENRE, FUNK).expect("the wizard writes funk");
    for seed in SEEDS {
        let chart = Chart::write(&WizardChoices::new(subgenre, seed as i64));
        let structure = chart.chorus.as_ref().map(|tune| tune.plan.structure);
        assert_eq!(structure, Some(PhraseStructure::Chant), "seed {seed}");
        let bass = chart.band.iter().position(|member| member.style.role == PlayerRole::Bass);
        assert!(bass.and_then(|place| chart.riff_of(place)).is_some(), "seed {seed}");
    }
}
