// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Pitch Shifter's sound measured: a held note moved by steps of the clip's scale and by half steps, a chord of the
//! scale stacked above it, a mixer's slot that follows no notes, the splices a period apart against grains that buzz,
//! Swarm, Climb, Vocalize's vowels, Digitize's carrier, and nothing folded back when shifting up.

use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use rmpv::Value;

use super::*;
use crate::dsp::spectrum::stray_decibels;
use crate::dsp::testing::{decibels, rms, saw, sine, RATE, SECOND, TWO_SECONDS};
use crate::instrument::clip_scale::ClipScale;
use crate::parts::synth::oscillators::frequency_of;

const A3: i64 = 57;
const C4: i64 = 60;
const C_SHARP4: i64 = 61;
const E4: i64 = 64;
const A4: i64 = 69;
const C_ROOT: i64 = 0;
const A_ROOT: i64 = 9;
const MAJOR: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const LEVEL: f64 = 0.5;
const THIRD_UP: i64 = 2;
const UNISON: i64 = 0;

fn spec_of(pairs: &[(&str, Value)]) -> Value {
    Value::Map(
        pairs
            .iter()
            .map(|(key, value)| (Value::from(*key), value.clone()))
            .collect(),
    )
}

/// A Pitch Shifter in an instrument's slot, holding a note.
fn holding(pairs: &[(&str, Value)], note: i64) -> PitchShifter {
    let mut shifter = PitchShifter::compiled(&spec_of(pairs), RATE);
    shifter.hear_notes();
    shifter.note_on(note);
    shifter
}

/// Two seconds of a sound through a Pitch Shifter, the last of which the measures read, once it has settled.
fn played(shifter: &mut PitchShifter, sound: fn(f64, f64, usize) -> f64, hertz: f64) -> Vec<f32> {
    (0..TWO_SECONDS)
        .map(|place| shifter.process(sound(hertz, LEVEL, place)) as f32)
        .collect()
}

/// How loud a frequency is in the second half of a sound, in decibels, by the Goertzel filter.
fn level_at(samples: &[f32], hertz: f64) -> f64 {
    let settled = &samples[samples.len() / 2..];
    let turn = 2.0 * (std::f64::consts::TAU * hertz / RATE).cos();
    let (mut previous, mut before) = (0.0, 0.0);
    for sample in settled {
        let next = *sample as f64 + turn * previous - before;
        before = previous;
        previous = next;
    }
    let power = previous * previous + before * before - turn * previous * before;
    decibels(power.sqrt() / settled.len() as f64)
}

fn hertz_of(note: i64) -> f64 {
    frequency_of(note as f64)
}

#[test]
fn a_new_pitch_shifter_plays_the_held_note_an_octave_up() {
    let mut shifter = holding(&[], A3);
    let out = played(&mut shifter, sine, hertz_of(A3));
    let octave = level_at(&out, hertz_of(A3 + HALF_STEPS_PER_OCTAVE));
    let held = level_at(&out, hertz_of(A3));
    let clear = 20.0;
    assert!(
        octave - held > clear,
        "octave {octave} dB, held note {held} dB"
    );
}

#[test]
fn steps_move_the_note_along_the_clips_scale() {
    let third = [(names::PITCH_STEPS, Value::from(THIRD_UP))];
    let (c, c_sharp) = (hertz_of(C4), hertz_of(C_SHARP4));
    let mut in_c = holding(&third, A3);
    in_c.set_scale(ClipScale::new(C_ROOT, &MAJOR));
    let out = played(&mut in_c, sine, hertz_of(A3));
    assert!(
        level_at(&out, c) > level_at(&out, c_sharp),
        "a minor 3rd up in C major"
    );
    let mut in_a = holding(&third, A3);
    in_a.set_scale(ClipScale::new(A_ROOT, &MAJOR));
    let out = played(&mut in_a, sine, hertz_of(A3));
    assert!(
        level_at(&out, c_sharp) > level_at(&out, c),
        "a major 3rd up in A major"
    );
}

#[test]
fn on_a_mixer_pitch_counts_half_steps_and_steps_and_chord_change_nothing() {
    let octave = HALF_STEPS_PER_OCTAVE;
    let on_a_mixer = |pairs: &[(&str, Value)]| {
        let mut shifter = PitchShifter::compiled(&spec_of(pairs), RATE);
        played(&mut shifter, sine, hertz_of(A3))
    };
    let plain = on_a_mixer(&[(names::PITCH_SEMITONES, Value::from(octave))]);
    let with_steps_and_chord = on_a_mixer(&[
        (names::PITCH_SEMITONES, Value::from(octave)),
        (names::PITCH_STEPS, Value::from(THIRD_UP)),
        (names::CHORD, Value::from(names::THIRD_AND_FIFTH)),
    ]);
    assert_eq!(plain, with_steps_and_chord, "Steps and Chord passed over");
    // Grains 75 a second, timed by no note, buzz around the shifted pitch: its energy stands within that buzz of it,
    // far above the held note.
    let buzz = 75.0;
    let shifted = hertz_of(A3 + octave);
    let near_shifted = band_level(&plain, shifted - buzz, shifted + buzz);
    let near_held = band_level(&plain, hertz_of(A3) - buzz / 2.0, hertz_of(A3) + buzz / 2.0);
    let clear = 15.0;
    assert!(
        near_shifted - near_held > clear,
        "{near_shifted} against {near_held}"
    );
}

/// How loud a band of frequencies is together, in decibels: its loudest line read every hertz.
fn band_level(samples: &[f32], lowest: f64, highest: f64) -> f64 {
    let hertz_apart = 1.0;
    let mut loudest = f64::NEG_INFINITY;
    let mut hertz = lowest;
    while hertz <= highest {
        loudest = loudest.max(level_at(samples, hertz));
        hertz += hertz_apart;
    }
    loudest
}

#[test]
fn a_chord_stacks_the_scales_notes_above_the_shifted_note() {
    let pairs = [
        (names::PITCH_STEPS, Value::from(UNISON)),
        (names::CHORD, Value::from(names::THIRD_AND_FIFTH)),
    ];
    let mut shifter = holding(&pairs, A3);
    let out = played(&mut shifter, sine, hertz_of(A3));
    let root = level_at(&out, hertz_of(A3));
    let (c, e) = (hertz_of(C4), hertz_of(E4));
    let near = 6.0;
    for (name, hertz) in [("3rd", c), ("5th", e)] {
        let level = level_at(&out, hertz);
        assert!(
            (level - root).abs() < near,
            "{name}: {level} against {root}"
        );
    }
}

#[test]
fn grains_a_period_apart_shift_cleanly_and_scattered_ones_buzz() {
    let octave_up = A4 + HALF_STEPS_PER_OCTAVE;
    let shifted = hertz_of(octave_up).round() as usize;
    let mut clean = holding(&[], A4);
    let clean_stray = stray_decibels(&played(&mut clean, sine, hertz_of(A4)), SECOND, shifted);
    let buzzing = [
        (
            names::GRAIN_RATE,
            Value::from(llamatron_names::frequency_words::HZ_75),
        ),
        (names::GRIT, Value::from(LEVEL)),
    ];
    let mut rough = holding(&buzzing, A4);
    let rough_stray = stray_decibels(&played(&mut rough, sine, hertz_of(A4)), SECOND, shifted);
    let (quiet, apart) = (-30.0, 10.0);
    assert!(
        clean_stray < quiet,
        "a clean shift's stray {clean_stray} dB"
    );
    assert!(
        rough_stray - clean_stray > apart,
        "buzz {rough_stray} against {clean_stray}"
    );
}

#[test]
fn swarm_thickens_the_shift_without_changing_its_loudness() {
    let alone = rms(&played(&mut holding(&[], A3), sine, hertz_of(A3)));
    let full = [(names::SWARM, Value::from(1.0))];
    let swarmed = rms(&played(&mut holding(&full, A3), sine, hertz_of(A3)));
    let near = 3.0;
    let apart = decibels(swarmed / alone).abs();
    assert!(apart < near, "{apart} dB apart");
}

#[test]
fn climb_steps_through_the_chord_grain_by_grain() {
    let pairs = [
        (names::PITCH_STEPS, Value::from(UNISON)),
        (names::CHORD, Value::from(names::THIRD_AND_FIFTH)),
        (names::GRAIN_RATE, Value::from(divisions::SIXTEENTH)),
        (names::CLIMB, true.into()),
    ];
    let mut shifter = holding(&pairs, A3);
    let out = played(&mut shifter, sine, hertz_of(A3));
    let notes = [A3, C4, E4].map(hertz_of);
    // At the first tempo of 120, a sixteenth is an eighth of a second; each window looks at a quarter of a sixteenth
    // either side of a grain's start, from the third grain to the eighth.
    let sixteenths_a_second = 8;
    let sixteenth = SECOND / sixteenths_a_second;
    let quarters_a_sixteenth = 4;
    let reach = sixteenth / quarters_a_sixteenth;
    let (first_grain, past_last) = (2, 8);
    let mut loudest = Vec::new();
    for grain in first_grain..past_last {
        let window = &out[grain * sixteenth - reach..grain * sixteenth + reach];
        let levels = notes.map(|hertz| level_at(window, hertz));
        let top = (0..notes.len()).max_by(|one, other| levels[*one].total_cmp(&levels[*other]));
        loudest.extend(top);
    }
    loudest.sort_unstable();
    loudest.dedup();
    assert!(loudest.len() > 1, "the grains climb: {loudest:?}");
}

#[test]
fn vocalize_imposes_its_vowel() {
    let vowel = |place: f64| {
        [
            (names::MODE, Value::from(names::VOCALIZE)),
            (names::VOWEL, Value::from(place)),
        ]
    };
    let low_saw = 110.0;
    let a_out = played(
        &mut holding(&vowel(0.0), A3 - HALF_STEPS_PER_OCTAVE),
        saw,
        low_saw,
    );
    let i_out = played(
        &mut holding(&vowel(LEVEL), A3 - HALF_STEPS_PER_OCTAVE),
        saw,
        low_saw,
    );
    let (a_second_formant, i_second_formant) = (1090.0, 2290.0);
    let apart = 6.0;
    let i_bright = level_at(&i_out, i_second_formant) - level_at(&a_out, i_second_formant);
    let a_bright = level_at(&a_out, a_second_formant) - level_at(&i_out, a_second_formant);
    assert!(
        i_bright > apart,
        "I's second formant {i_bright} dB above A's"
    );
    assert!(
        a_bright > apart,
        "A's second formant {a_bright} dB above I's"
    );
}

#[test]
fn digitize_plays_the_held_notes_shaped_by_the_sound_and_nothing_without_them() {
    let pairs = [(names::MODE, Value::from(names::DIGITIZE))];
    let mut shifter = holding(&pairs, A3);
    let out = played(&mut shifter, saw, hertz_of(A3));
    let octave = level_at(&out, hertz_of(A3 + HALF_STEPS_PER_OCTAVE));
    let below = level_at(&out, hertz_of(A3 - 1));
    let clear = 15.0;
    assert!(
        octave - below > clear,
        "the carrier an octave up: {octave} against {below}"
    );
    shifter.notes_off();
    let after = played(&mut shifter, saw, hertz_of(A3));
    let silent = -60.0;
    assert!(decibels(rms(&after[SECOND..])) < silent);
}

#[test]
fn shifting_a_bright_note_up_two_octaves_folds_little_back_down() {
    let two_octaves = [
        (
            names::PITCH_SEMITONES,
            Value::from(2 * HALF_STEPS_PER_OCTAVE),
        ),
        (names::STEPS, Value::from(names::SEMITONES)),
    ];
    let mut shifter = holding(&two_octaves, A3);
    let out = played(&mut shifter, saw, hertz_of(A3));
    let shifted = hertz_of(A3 + 2 * HALF_STEPS_PER_OCTAVE).round() as usize;
    let stray = stray_decibels(&out, SECOND, shifted);
    let quiet = -25.0;
    assert!(stray < quiet, "stray {stray} dB");
}
