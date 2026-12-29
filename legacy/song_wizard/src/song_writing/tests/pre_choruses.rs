// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pre-chorus written from its song's verse and chorus: in songs of the styles whose forms have one, it never reaches
//! the chorus's highest note, hands off a step from the chorus's first strong note (or on degree 5 beneath it, or on
//! that fifth itself), and stops before the chorus; the verse before it ends partly resolved, and the chorus after it
//! arrives at once. Each of its five structures climbs to its last note, which no note passes, with either way of
//! stopping; the long rising notes are one note a bar, each higher.

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, NEW_WAVE, ROCK, ROCK_BALLAD};
use llamatron_music_theory::numeral::{KeyScale, Numeral, DEGREES_IN_A_SCALE};
use llamatron_music_theory::tune::{degree_of, TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::chorus_methods::lines::STRONG_BEAT_TICKS;
use llamatron_song_writing::chorus_methods::phrase_based::PhraseBasedWriter;
use llamatron_song_writing::chorus_methods::phrase_structures::PhraseStructure;
use llamatron_song_writing::genres::presets_of;
use llamatron_song_writing::pre_chorus_tune::{
    written_pre_chorus_tune, CellSource, PreChorusChoices, PreChorusEnding, PreChorusInputs,
    PreChorusStructure, PRE_CHORUS_BARS,
};
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

const SEEDS: [i64; 8] = [1, 2, 3, 5, 8, 13, 21, 34];
const HALF_DEGREES: [i64; 2] = [3, 5];
const FIFTH_DEGREE: i64 = 5;
/// A chord's seventh above its root, and a third, in scale steps.
const SEVENTH_ABOVE_ROOT: i64 = 6;
const A_THIRD: i64 = 2;
const ARRIVING_STRUCTURES: [PhraseStructure; 2] = [PhraseStructure::Aaab, PhraseStructure::Aaaa];
const ENDINGS: [PreChorusEnding; 2] = [PreChorusEnding::Held, PreChorusEnding::Cut];

/// Songs of every style whose forms have a pre-chorus, on every seed, that have a pre-chorus tune.
fn songs_with_a_pre_chorus() -> Vec<Chart> {
    let mut charts = Vec::new();
    let styles: Vec<_> = [ARENA_ROCK, NEW_WAVE, ROCK_BALLAD]
        .iter()
        .filter_map(|name| presets_of(ROCK, name))
        .collect();
    for subgenre in styles {
        charts.extend(SEEDS.map(|seed| Chart::write(&WizardChoices::new(subgenre, seed))));
    }
    charts.retain(|chart| chart.pre_chorus.is_some());
    assert!(!charts.is_empty(), "some song has a pre-chorus");
    charts
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

/// The chorus's first note on beat 1 or 3, or its first note where none falls there, as in a chorus set into a riff's
/// gaps.
fn first_strong_note(notes: &[TuneNote]) -> Option<&TuneNote> {
    notes.iter().find(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS)).or(notes.first())
}

/// The degrees of a chord's root, third, fifth and seventh.
fn tones_with_seventh(chord: Numeral) -> Vec<i64> {
    let mut tones = chord.tones_in_key();
    tones.push((chord.degree() - 1 + SEVENTH_ABOVE_ROOT).rem_euclid(DEGREES_IN_A_SCALE) + 1);
    tones
}

/// Whether a last note hands off to a chorus's first strong note over the pre-chorus's last chord: a step from it,
/// degree 5 beneath it within the octave, or that note itself where it is the fifth; or, where neither step is a tone
/// of the chord, the chord's tone a third under it, the note changed rather than the chord.
fn hands_off(last: &TuneNote, target: &TuneNote, chord: Numeral) -> bool {
    let distance = target.step - last.step;
    let a_step = distance.abs() == 1;
    let five_beneath = last.degree() == FIFTH_DEGREE && (1..DEGREES_IN_A_SCALE).contains(&distance);
    let common_note = distance == 0 && degree_of(target.step) == FIFTH_DEGREE;
    let tones = tones_with_seventh(chord);
    let no_step_fits =
        [target.step - 1, target.step + 1].iter().all(|step| !tones.contains(&degree_of(*step)));
    let changed = no_step_fits && distance == A_THIRD && tones.contains(&last.degree());
    a_step || five_beneath || common_note || changed
}

/// The last chord of the song's first pre-chorus section.
fn last_pre_chorus_chord(chart: &Chart) -> Option<Numeral> {
    chart
        .sections
        .iter()
        .find(|section| section.part == SectionKind::PreChorus)
        .and_then(|section| section.chords.last().copied())
}

#[test]
fn a_pre_chorus_climbs_under_the_chorus_and_hands_off_to_it() {
    for chart in songs_with_a_pre_chorus() {
        let (Some(tune), Some(chorus)) = (chart.pre_chorus.as_ref(), chart.chorus.as_ref()) else {
            continue;
        };
        let name = chart.subgenre.name;
        assert!(peak_of(&tune.notes) < peak_of(&chorus.notes), "{name}");
        let last = tune.notes.last().expect("a pre-chorus has notes");
        let target = first_strong_note(&chorus.notes).expect("a chorus has a strong note");
        let chord = last_pre_chorus_chord(&chart).expect("the song has a pre-chorus section");
        assert!(hands_off(last, target, chord), "{name}: {last:?} into {target:?} over {chord:?}");
        let section_end = PRE_CHORUS_BARS * TICKS_IN_A_BAR;
        assert!(last.end() <= section_end - TICKS_IN_AN_EIGHTH, "{name}: {last:?}");
    }
}

#[test]
fn the_verse_before_a_pre_chorus_ends_half_and_the_chorus_after_it_arrives_at_once() {
    for chart in songs_with_a_pre_chorus() {
        let name = chart.subgenre.name;
        let verse_end = chart.verse.as_ref().and_then(|verse| verse.notes.last().copied());
        let ends_half = verse_end.is_some_and(|note| HALF_DEGREES.contains(&note.degree()));
        assert!(ends_half, "{name}: {verse_end:?}");
        let structure = chart.chorus.as_ref().map(|tune| tune.plan.structure);
        assert!(
            structure.is_some_and(|structure| ARRIVING_STRUCTURES.contains(&structure)),
            "{name}: {structure:?}"
        );
    }
}

/// A pre-chorus written to some choices, against the verse and chorus of the first song with one, phrase-based.
fn written_to(choices: PreChorusChoices, seed: i128) -> Option<Vec<TuneNote>> {
    let chart = songs_with_a_pre_chorus().remove(0);
    let (Some(verse), Some(chorus)) = (chart.verse.as_ref(), chart.chorus.as_ref()) else {
        return None;
    };
    let section = chart.sections.iter().find(|section| section.part == SectionKind::PreChorus)?;
    let writer = PhraseBasedWriter::on(KeyScale::Major);
    let frame = PreChorusInputs {
        writer: &writer,
        chords: &section.chords[..PRE_CHORUS_BARS],
        verse,
        chorus,
        riff: None,
    };
    let tune =
        written_pre_chorus_tune(&frame, choices, &mut MersenneTwister::new(Seed::Whole(seed)));
    Some(tune.notes)
}

#[test]
fn every_plan_climbs_to_its_last_note_with_either_ending() {
    let seed = 7;
    for structure in PreChorusStructure::ALL.iter().copied() {
        for ending in ENDINGS {
            let choices = PreChorusChoices { structure, cell: CellSource::New, ending };
            let notes =
                written_to(choices, seed).expect("the song has a verse, a chorus and a pre-chorus");
            assert_climbs(&notes, structure);
        }
    }
}

/// No note passes the last, and the first bar's highest note is under it.
fn assert_climbs(notes: &[TuneNote], structure: PreChorusStructure) {
    let last = notes.last().map_or(i64::MIN, |note| note.step);
    assert!(peak_of(notes) <= last, "{structure:?}: {notes:?}");
    let first_bar: Vec<TuneNote> =
        notes.iter().filter(|note| note.start < TICKS_IN_A_BAR).copied().collect();
    assert!(peak_of(&first_bar) < last, "{structure:?}: {notes:?}");
}

#[test]
fn long_rising_notes_are_one_note_a_bar_each_higher() {
    let choices = PreChorusChoices {
        structure: PreChorusStructure::RisingLongNotes,
        cell: CellSource::New,
        ending: PreChorusEnding::Held,
    };
    let seed = 11;
    let notes = written_to(choices, seed).expect("the song has a verse, a chorus and a pre-chorus");
    for bar in 0..PRE_CHORUS_BARS {
        let count = notes.iter().filter(|note| note.start / TICKS_IN_A_BAR == bar).count();
        assert_eq!(count, 1, "bar {bar}: {notes:?}");
    }
    let rising = notes.windows(PAIR).all(|pair| pair[1].step > pair[0].step);
    assert!(rising, "{notes:?}");
}
