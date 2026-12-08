// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each keys/band style's figure over a clip that holds a bar of C major and then a bar of F major in the key of C:
//! the notes each strike sounds, where it starts, how long it is heard, and the approach a bass line makes into the
//! next root.

use llamatron_model::objects::generators::accompaniment::AccompanimentSettings;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::NoteName;
use llamatron_names::file_format::Quality;
use llamatron_names::generator_names;

use super::figures::{
    EIGHTHS_IN_A_BAR, FOUR, FOUR_AND, HALF, ONE, ONE_AND, QUARTER, SIXTEENTH, THREE, THREE_AND,
    TWO, TWO_AND, WHOLE,
};
use super::*;

/// The octave the chords are written in, and the bass notes' octave, two lower; the loudness the written chords are
/// struck at.
const MIDDLE_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;
const WRITTEN_LOUDNESS: i64 = 90;
/// The beats of a bar of four, and the halves a chord struck again on three is cut into.
const QUARTERS_IN_A_BAR: i128 = 4;
const HALVES_IN_A_BAR: i128 = 2;
/// What the F major chord's root is above C's, in half steps.
const C_TO_F: i64 = 5;
/// The half steps of an octave, of a triad, of the triad with its octave, and of the triad's lower pair, above the
/// chord's root.
const OCTAVE_STEPS: i64 = HALF_STEPS_PER_OCTAVE;
const TRIAD_STEPS: &[i64] = &[0, MAJOR_THIRD, PERFECT_FIFTH];
const TRIAD_AND_OCTAVE_STEPS: &[i64] = &[0, MAJOR_THIRD, PERFECT_FIFTH, OCTAVE_STEPS];
const PAIR_STEPS: &[i64] = &[0, MAJOR_THIRD];
/// The lengths of strikes, in sixteenths.
const S: i128 = SIXTEENTH as i128;
const E: i128 = EIGHTH as i128;
const Q: i128 = QUARTER as i128;

/// A struck note's or chord's start and length in sixteenths from the clip's start, and the MIDI numbers it sounds.
type Heard = (i128, i128, Vec<i64>);

/// A strike of a figure in a bar: its eighth, its length in sixteenths, and its notes' half steps above the bar's root.
type Expected<'s> = (i64, i128, &'s [i64]);

fn c_in(octave: i64) -> NoteSound {
    NoteSound {
        length: None,
        midi: octave * HALF_STEPS_PER_OCTAVE,
        velocity: Some(WRITTEN_LOUDNESS),
        glide: false,
        name: NoteName::C,
    }
}

fn c_major_key() -> Scale {
    let spelling = Spelling {
        name: NoteName::C,
        octave: MIDDLE_OCTAVE,
    };
    let root = Note::new(spelling, Expression::default()).expect("C");
    Scale::new(
        root,
        ScaleType::named(Quality::MAJOR).expect(Quality::MAJOR),
    )
}

fn bar() -> Rational {
    Rational::whole(1)
}

fn place() -> GeneratorPlace {
    GeneratorPlace {
        bar: bar(),
        beat: Rational::new(1, QUARTERS_IN_A_BAR),
        seed: None,
    }
}

/// Notes some half steps above a C, struck together and heard for a length.
fn chord_above(c: NoteSound, above: &[i64], length: Rational) -> Sound {
    let notes: Vec<NoteSound> = above
        .iter()
        .map(|steps| c.half_step(*steps).expect("in range"))
        .collect();
    lasting(&Sound::chord(notes), length)
}

/// A C major triad held for a bar and then an F major triad, from middle C.
fn c_then_f_triads() -> Vec<Sound> {
    let c = c_in(MIDDLE_OCTAVE);
    let f_triad = [C_TO_F, C_TO_F + MAJOR_THIRD, C_TO_F + PERFECT_FIFTH];
    vec![
        chord_above(c, TRIAD_STEPS, bar()),
        chord_above(c, &f_triad, bar()),
    ]
}

/// A bass C held for a bar and then a bass F.
fn c_then_f_roots() -> Vec<Sound> {
    let c = c_in(BASS_OCTAVE);
    vec![
        chord_above(c, &[0], bar()),
        chord_above(c, &[C_TO_F], bar()),
    ]
}

/// A clip in the key of C that plays sounds one after another.
fn clip_of(sounds: Vec<Sound>) -> Clip {
    Clip {
        name: None,
        sounds,
        scale: Some(c_major_key()),
        length: None,
        note_length: None,
        looping: false,
        time_signature: None,
        controls: Vec::new(),
        keyswitches: Vec::new(),
    }
}

/// An Accompaniment's settings playing a keys/band style, or no style.
fn style_settings(style: Option<AccompanimentStyle>) -> GeneratorSettings {
    let mut settings = GeneratorSettings::of_kind(generator_names::ACCOMPANIMENT)
        .expect("the Accompaniment's kind");
    settings
        .set_style_word(style.map(|style| style.word().to_string()))
        .expect("a style word");
    settings
}

/// What a keys/band Accompaniment in a style plays over a clip of sounds, its chords the clip's own.
fn played(style: AccompanimentStyle, sounds: Vec<Sound>) -> Vec<Heard> {
    let keys_band = KeysBand::of(&style_settings(Some(style)), &place(), None);
    let clip = keys_band
        .generate(&clip_of(sounds))
        .expect("the figure plays");
    heard(&parts_of(&clip.sounds))
}

fn heard(parts: &[Part]) -> Vec<Heard> {
    let sixteenth = Rational::new(1, SIXTEENTHS_A_WHOLE_NOTE);
    let mut heard = Vec::new();
    for part in parts.iter().filter(|part| part.is_note()) {
        let mut pitches: Vec<i64> = part.notes().iter().map(|note| note.midi).collect();
        pitches.sort();
        let start = (part.start / sixteenth).floor();
        heard.push((start, (part.heard / sixteenth).floor(), pitches));
    }
    heard
}

/// Where an eighth of the bar starts, in sixteenths.
fn at(eighth: i64) -> i128 {
    i128::from(eighth) * E
}

/// A figure's strikes over both bars, the first on C and the second on F, each above its bar's root.
fn over_both_bars(root: i64, strikes: &[Expected<'_>]) -> Vec<Heard> {
    let mut expected = Vec::new();
    for (bar_index, bar_root) in [root, root + C_TO_F].into_iter().enumerate() {
        let bar_start = bar_index as i128 * SIXTEENTHS_A_WHOLE_NOTE;
        for (eighth, sixteenths, above) in strikes {
            let mut pitches: Vec<i64> = above.iter().map(|steps| bar_root + steps).collect();
            pitches.sort();
            expected.push((bar_start + at(*eighth), *sixteenths, pitches));
        }
    }
    expected
}

/// Single notes on every eighth of the bar, each an eighth long, as half steps above the bar's root.
fn eighths_of(steps: &[i64; EIGHTHS_IN_A_BAR]) -> Vec<(i64, i128, Vec<i64>)> {
    let eighths = [ONE, ONE_AND, TWO, TWO_AND, THREE, THREE_AND, FOUR, FOUR_AND];
    eighths
        .iter()
        .zip(steps)
        .map(|(eighth, step)| (*eighth, E, vec![*step]))
        .collect()
}

/// A figure of single notes on every eighth, over both bars.
fn single_eighths_over_both_bars(root: i64, steps: &[i64; EIGHTHS_IN_A_BAR]) -> Vec<Heard> {
    let strikes = eighths_of(steps);
    let borrowed: Vec<Expected<'_>> = strikes
        .iter()
        .map(|(eighth, lasts, steps)| (*eighth, *lasts, steps.as_slice()))
        .collect();
    over_both_bars(root, &borrowed)
}

#[test]
fn alberti_bass_plays_lowest_highest_middle_highest() {
    let (three, five) = (MAJOR_THIRD, PERFECT_FIFTH);
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::AlbertiBass, c_then_f_triads()),
        single_eighths_over_both_bars(c, &[0, five, three, five, 0, five, three, five])
    );
}

#[test]
fn each_arpeggio_climbs_or_falls_through_the_chord_in_eighths() {
    let o = OCTAVE_STEPS;
    let tenth = OCTAVE_STEPS + MAJOR_THIRD;
    let (three, five) = (MAJOR_THIRD, PERFECT_FIFTH);
    let styles = [
        (
            AccompanimentStyle::ArpeggioUp,
            [0, three, five, o, 0, three, five, o],
        ),
        (
            AccompanimentStyle::ArpeggioDown,
            [o, five, three, 0, o, five, three, 0],
        ),
        (
            AccompanimentStyle::ArpeggioUpAndDown,
            [0, three, five, o, tenth, o, five, three],
        ),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    for (style, steps) in styles {
        assert_eq!(
            played(style, c_then_f_triads()),
            single_eighths_over_both_bars(c, &steps),
            "{style:?}"
        );
    }
}

#[test]
fn quarter_note_chords_strike_the_triad_on_each_beat_over_the_low_root_on_one_and_three() {
    let over_root: &[i64] = &[-OCTAVE_STEPS, 0, MAJOR_THIRD, PERFECT_FIFTH];
    let strikes = [
        (ONE, Q, over_root),
        (TWO, Q, TRIAD_STEPS),
        (THREE, Q, over_root),
        (FOUR, Q, TRIAD_STEPS),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::QuarterNoteChords, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

#[test]
fn short_beat_chords_strike_the_triad_and_octave_short_on_each_beat() {
    let strikes = [
        (ONE, E, TRIAD_AND_OCTAVE_STEPS),
        (TWO, E, TRIAD_AND_OCTAVE_STEPS),
        (THREE, E, TRIAD_AND_OCTAVE_STEPS),
        (FOUR, E, TRIAD_AND_OCTAVE_STEPS),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::ShortBeatChords, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

#[test]
fn boom_chick_alternates_low_root_and_low_fifth_with_the_triad() {
    let low_root: &[i64] = &[-OCTAVE_STEPS];
    let low_fifth: &[i64] = &[PERFECT_FIFTH - OCTAVE_STEPS];
    let strikes = [
        (ONE, Q, low_root),
        (TWO, E, TRIAD_STEPS),
        (THREE, Q, low_fifth),
        (FOUR, E, TRIAD_STEPS),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::BoomChick, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

#[test]
fn hammered_eighths_strike_the_triad_and_octave_on_every_eighth() {
    let eighths = [ONE, ONE_AND, TWO, TWO_AND, THREE, THREE_AND, FOUR, FOUR_AND];
    let strikes: Vec<Expected<'_>> = eighths
        .iter()
        .map(|eighth| (*eighth, E, TRIAD_AND_OCTAVE_STEPS))
        .collect();
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::HammeredEighths, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

#[test]
fn oom_pah_puts_the_bass_on_one_and_three_and_short_chords_on_the_offbeats() {
    let low_root: &[i64] = &[-OCTAVE_STEPS];
    let low_fifth: &[i64] = &[PERFECT_FIFTH - OCTAVE_STEPS];
    let strikes = [
        (ONE, E, low_root),
        (ONE_AND, S, TRIAD_STEPS),
        (TWO_AND, S, TRIAD_STEPS),
        (THREE, E, low_fifth),
        (THREE_AND, S, TRIAD_STEPS),
        (FOUR_AND, S, TRIAD_STEPS),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::OomPah, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

#[test]
fn rocking_broken_chord_rocks_the_lower_pair_against_the_fifth() {
    let over_root: &[i64] = &[-OCTAVE_STEPS, 0, MAJOR_THIRD];
    let over_fifth: &[i64] = &[PERFECT_FIFTH - OCTAVE_STEPS, 0, MAJOR_THIRD];
    let five: &[i64] = &[PERFECT_FIFTH];
    let strikes = [
        (ONE, E, over_root),
        (ONE_AND, E, five),
        (TWO, E, over_fifth),
        (TWO_AND, E, five),
        (THREE, E, PAIR_STEPS),
        (THREE_AND, E, five),
        (FOUR, E, PAIR_STEPS),
        (FOUR_AND, E, five),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::RockingBrokenChord, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

#[test]
fn shell_voicing_holds_root_third_and_the_keys_seventh_for_the_bar() {
    let whole = i128::from(WHOLE);
    let c = c_in(MIDDLE_OCTAVE).midi;
    let c_shell: &[i64] = &[0, MAJOR_THIRD, MAJOR_SEVENTH];
    assert_eq!(
        played(AccompanimentStyle::ShellVoicing, c_then_f_triads()),
        over_both_bars(c, &[(ONE, whole, c_shell)])
    );
}

#[test]
fn shell_voicing_takes_the_keys_flat_seventh_over_the_fifth_degree() {
    let whole = i128::from(WHOLE);
    let c = c_in(MIDDLE_OCTAVE);
    let g_to_c = PERFECT_FIFTH;
    let g_triad = [g_to_c, g_to_c + MAJOR_THIRD, g_to_c + PERFECT_FIFTH];
    let g = c.midi + g_to_c;
    let expected = vec![(0, whole, vec![g, g + MAJOR_THIRD, g + MINOR_SEVENTH])];
    let played_over_g = played(
        AccompanimentStyle::ShellVoicing,
        vec![chord_above(c, &g_triad, bar())],
    );
    assert_eq!(played_over_g, expected);
}

#[test]
fn stride_alternates_low_octaves_with_the_triad() {
    let lowest = -OCTAVE_STEPS - OCTAVE_STEPS;
    let low_roots: &[i64] = &[lowest, -OCTAVE_STEPS];
    let low_fifths: &[i64] = &[lowest + PERFECT_FIFTH, PERFECT_FIFTH - OCTAVE_STEPS];
    let strikes = [
        (ONE, Q, low_roots),
        (TWO, Q, TRIAD_STEPS),
        (THREE, Q, low_fifths),
        (FOUR, Q, TRIAD_STEPS),
    ];
    let c = c_in(MIDDLE_OCTAVE).midi;
    assert_eq!(
        played(AccompanimentStyle::Stride, c_then_f_triads()),
        over_both_bars(c, &strikes)
    );
}

/// The bass line a style plays over a bar of C and a bar of F: each note's start and length in sixteenths, and its
/// MIDI number.
fn bass_line(style: AccompanimentStyle) -> Vec<(i128, i128, i64)> {
    played(style, c_then_f_roots())
        .into_iter()
        .map(|(start, lasts, pitches)| (start, lasts, pitches[0]))
        .collect()
}

#[test]
fn pumping_eighths_pump_the_root_and_approach_the_next_root_by_a_half_step() {
    let c = c_in(BASS_OCTAVE).midi;
    let f = c + C_TO_F;
    let pumped = [ONE, ONE_AND, TWO, TWO_AND, THREE, THREE_AND, FOUR];
    let mut expected = Vec::new();
    for (bar_index, (root, leading)) in [(c, f - 1), (f, c + 1)].into_iter().enumerate() {
        let bar_start = bar_index as i128 * SIXTEENTHS_A_WHOLE_NOTE;
        for eighth in pumped {
            expected.push((bar_start + at(eighth), E, root));
        }
        expected.push((bar_start + at(FOUR_AND), E, leading));
    }
    assert_eq!(bass_line(AccompanimentStyle::PumpingEighths), expected);
}

#[test]
fn pumping_eighths_into_the_same_root_keep_pumping() {
    let c = c_in(BASS_OCTAVE);
    let sounds = vec![chord_above(c, &[0], bar()), chord_above(c, &[0], bar())];
    for (_, _, pitches) in played(AccompanimentStyle::PumpingEighths, sounds) {
        assert_eq!(pitches, vec![c.midi]);
    }
}

#[test]
fn octave_bass_plays_the_root_on_the_beat_and_its_octave_short_between() {
    let c = c_in(BASS_OCTAVE).midi;
    let beats = [
        (ONE, ONE_AND),
        (TWO, TWO_AND),
        (THREE, THREE_AND),
        (FOUR, FOUR_AND),
    ];
    let mut expected = Vec::new();
    for (bar_index, root) in [c, c + C_TO_F].into_iter().enumerate() {
        let bar_start = bar_index as i128 * SIXTEENTHS_A_WHOLE_NOTE;
        for (beat, offbeat) in beats {
            expected.push((bar_start + at(beat), E, root));
            expected.push((bar_start + at(offbeat), S, root + OCTAVE_STEPS));
        }
    }
    assert_eq!(bass_line(AccompanimentStyle::OctaveBass), expected);
}

#[test]
fn two_feel_plays_root_and_low_fifth_with_a_pickup_on_four_into_the_next_root() {
    let c = c_in(BASS_OCTAVE).midi;
    let f = c + C_TO_F;
    let half = i128::from(HALF);
    let low_fifth = PERFECT_FIFTH - OCTAVE_STEPS;
    let next_bar = SIXTEENTHS_A_WHOLE_NOTE;
    let expected = vec![
        (at(ONE), half, c),
        (at(THREE), Q, c + low_fifth),
        (at(FOUR), Q, f - 1),
        (next_bar + at(ONE), half, f),
        (next_bar + at(THREE), Q, f + low_fifth),
        (next_bar + at(FOUR), Q, c - 1),
    ];
    assert_eq!(bass_line(AccompanimentStyle::TwoFeel), expected);
}

#[test]
fn walking_bass_climbs_the_chord_and_steps_a_half_step_into_the_next_root() {
    let c = c_in(BASS_OCTAVE).midi;
    let f = c + C_TO_F;
    let (three, five) = (MAJOR_THIRD, PERFECT_FIFTH);
    let next_bar = SIXTEENTHS_A_WHOLE_NOTE;
    let expected = vec![
        (at(ONE), Q, c),
        (at(TWO), Q, c + three),
        (at(THREE), Q, c + five),
        (at(FOUR), Q, f + 1),
        (next_bar + at(ONE), Q, f),
        (next_bar + at(TWO), Q, f + three),
        (next_bar + at(THREE), Q, f + five),
        (next_bar + at(FOUR), Q, c + 1),
    ];
    assert_eq!(bass_line(AccompanimentStyle::WalkingBass), expected);
}

#[test]
fn walking_bass_climbs_to_the_sixth_in_a_chord_that_lasts_past_its_bar() {
    let c = c_in(BASS_OCTAVE);
    let two_bars = bar() + bar();
    let first_bar: Vec<i64> = played(
        AccompanimentStyle::WalkingBass,
        vec![chord_above(c, &[0], two_bars)],
    )
    .into_iter()
    .take(QUARTERS_IN_A_BAR as usize)
    .map(|(_, _, pitches)| pitches[0])
    .collect();
    let (three, five) = (MAJOR_THIRD, PERFECT_FIFTH);
    assert_eq!(
        first_bar,
        vec![c.midi, c.midi + three, c.midi + five, c.midi + MAJOR_SIXTH]
    );
}

#[test]
fn walking_bass_carries_on_through_a_root_struck_again_on_three() {
    let c = c_in(BASS_OCTAVE);
    let half_bar = Rational::new(1, HALVES_IN_A_BAR);
    let struck_twice = vec![
        chord_above(c, &[0], half_bar),
        chord_above(c, &[0], half_bar),
        chord_above(c, &[C_TO_F], half_bar),
        chord_above(c, &[C_TO_F], half_bar),
    ];
    let line: Vec<(i128, i128, i64)> = played(AccompanimentStyle::WalkingBass, struck_twice)
        .into_iter()
        .map(|(start, lasts, pitches)| (start, lasts, pitches[0]))
        .collect();
    assert_eq!(line, bass_line(AccompanimentStyle::WalkingBass));
}

#[test]
fn boom_chick_plays_its_low_fifth_on_three_under_a_chord_struck_again_there() {
    let c = c_in(MIDDLE_OCTAVE);
    let half_bar = Rational::new(1, HALVES_IN_A_BAR);
    let struck_twice = vec![
        chord_above(c, TRIAD_STEPS, half_bar),
        chord_above(c, TRIAD_STEPS, half_bar),
    ];
    let whole_bar = vec![chord_above(c, TRIAD_STEPS, bar())];
    assert_eq!(
        played(AccompanimentStyle::BoomChick, struck_twice),
        played(AccompanimentStyle::BoomChick, whole_bar)
    );
}

#[test]
fn ostinato_repeats_the_first_bar_moved_onto_each_later_chord() {
    let c = c_in(MIDDLE_OCTAVE);
    let eighth = Rational::new(1, SIXTEENTHS_A_WHOLE_NOTE / i128::from(EIGHTH));
    let quarter = eighth + eighth;
    let note = |steps: i64, length: Rational| chord_above(c, &[steps], length);
    let sounds = vec![
        note(0, eighth),
        note(MAJOR_THIRD, eighth),
        note(PERFECT_FIFTH, quarter),
        Sound::Rest(bar() - quarter - quarter),
        chord_above(c, &[C_TO_F], bar()),
    ];
    let next_bar = SIXTEENTHS_A_WHOLE_NOTE;
    let f = c.midi + C_TO_F;
    let expected = vec![
        (at(ONE), E, vec![c.midi]),
        (at(ONE_AND), E, vec![c.midi + MAJOR_THIRD]),
        (at(TWO), Q, vec![c.midi + PERFECT_FIFTH]),
        (next_bar + at(ONE), E, vec![f]),
        (next_bar + at(ONE_AND), E, vec![f + MAJOR_THIRD]),
        (next_bar + at(TWO), Q, vec![c.midi + OCTAVE_STEPS]),
    ];
    assert_eq!(played(AccompanimentStyle::Ostinato, sounds), expected);
}

#[test]
fn every_figure_fills_each_written_chord_exactly() {
    for style in AccompanimentStyle::ALL {
        let keys_band = KeysBand::of(&style_settings(Some(style)), &place(), None);
        let clip = keys_band
            .generate(&clip_of(c_then_f_triads()))
            .expect("the figure plays");
        let total = clip
            .sounds
            .iter()
            .fold(Rational::ZERO, |sum, sound| sum + sound.place());
        assert_eq!(total, bar() + bar(), "{style:?}");
    }
}

#[test]
fn a_style_left_out_plays_short_beat_chords() {
    let keys_band = KeysBand::of(&style_settings(None), &place(), None);
    let clip = keys_band
        .generate(&clip_of(c_then_f_triads()))
        .expect("the figure plays");
    assert_eq!(
        heard(&parts_of(&clip.sounds)),
        played(DEFAULT_STYLE, c_then_f_triads())
    );
}
