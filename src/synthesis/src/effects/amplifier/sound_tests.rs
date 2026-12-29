// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amplifier's acceptance tests: what a person hears when they play softly and hard, turn a control, or stop. The
//! number at a test's start is the design's.

use std::ops::Range;

use assert_no_alloc::{assert_no_alloc, AllocDisabler};
use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::settings::Settings;
use llamatron_math::constants::units::PAIR;

use super::breakup::{effect_harmonics, preamp_reading, PreampReading};
use super::cabinets::SpeakerCabinet;
use super::models::BRITISH;
use super::reference::{reference, HARD_CHORD_VOLTS};
use super::strays::HIGH_SAW;
use super::{AmplifierEffect, GuitarAmplifier, BASS_DRIVE, CABINET, GAIN, MASTER, MIC_POSITION};
use crate::dsp::testing::{decibels, largest_jump, level_change, sine, RATE, SECOND, TENTH_SECOND};
use crate::dsp::volts::{InputVolts, VOLTS_A_SAMPLE};
use crate::dsp::TWICE;

#[global_allocator]
static ALLOCATOR: AllocDisabler = AllocDisabler;

/// The level of a soft note in volts, a quarter of a hard chord's.
const SOFT_NOTE_VOLTS: f64 = 0.035;
/// The levels in volts of the first note of the soft and the hard phrase, over its first quarter of a second, at
/// velocity 40 and at 127.
const VELOCITY_40_VOLTS: f64 = 0.026;
const VELOCITY_127_VOLTS: f64 = 0.151;
/// The note that a control is moved under, in hertz.
const NOTE_HERTZ: f64 = 220.0;
/// A level too soft to bend.
const QUIET: f64 = 0.001;
/// A control's end and its middle.
const FULL: i64 = 100;
const MIDDLE_PLACE: i64 = 50;
/// Every end of Gain and Master, and a place between.
const GAINS_AND_MASTERS: [(i64, i64); 5] = [(0, 0), (0, 100), (100, 0), (100, 100), (40, 50)];
/// How much more suddenly than the note itself a moved control may bend the sound.
const MOST_OVER_NOTE: f32 = 1.05;
/// The samples before a move that a change of the slope is read from.
const BEND_SAMPLES: usize = 3;
/// How long a note's end is listened to, and when every sample of it is 0.
const LISTENED: usize = 4 * SECOND;
const SILENT_AFTER: usize = 3 * SECOND;
/// The seconds of a note that dies away, and where its fall is first read.
const DYING_NOTE_SECONDS: f64 = 2.0;
const FALL_START: usize = 2 * TENTH_SECOND;
/// When a soft note after a hard one has its own level.
const SETTLED: usize = 3 * TENTH_SECOND;
/// The third and the sixth second of a steady tone.
const THIRD_SECOND: Range<usize> = 2 * SECOND..3 * SECOND;
const SIXTH_SECOND: Range<usize> = 5 * SECOND..6 * SECOND;

fn started() -> AmplifierEffect {
    AmplifierEffect::of(Settings::default())
}

/// The effect with Gain and Master at places.
fn at(gain: i64, master: i64) -> AmplifierEffect {
    let mut effect = started();
    assert!(effect.set(&GAIN, Some(gain)).is_ok());
    assert!(effect.set(&MASTER, Some(master)).is_ok());
    effect
}

fn amplifier(effect: &AmplifierEffect) -> GuitarAmplifier {
    GuitarAmplifier::new(effect, InputVolts::new(1.0), RATE)
}

/// What the preamp makes of a sine at some volts and a place of Gain.
fn read(volts: f64, gain: f64) -> PreampReading {
    preamp_reading(BRITISH.elements, volts, gain)
}

/// A sine at a level of some volts, its root mean square.
fn tone(hertz: f64, volts: f64, place: usize) -> f64 {
    sine(hertz, volts * TWICE.sqrt() / VOLTS_A_SAMPLE, place)
}

/// What an amplifier makes of a tone at a level of some volts, over some samples.
fn heard(
    amplifier: &mut GuitarAmplifier,
    hertz: f64,
    volts: f64,
    places: Range<usize>,
) -> Vec<f64> {
    places.map(|place| amplifier.process(tone(hertz, volts, place))).collect()
}

/// What an amplifier makes of a tone at a hard chord's level, as the samples that a jump is read from.
fn heard_hard(amplifier: &mut GuitarAmplifier, hertz: f64, places: Range<usize>) -> Vec<f32> {
    let out = heard(amplifier, hertz, HARD_CHORD_VOLTS, places);
    out.into_iter().map(|sample| sample as f32).collect()
}

/// The level in decibels of some samples.
fn level(samples: &[f64]) -> f64 {
    let power = samples.iter().map(|sample| sample * sample).sum::<f64>() / samples.len() as f64;
    decibels(power.sqrt())
}

/// 2: the same tone played softly has far fewer harmonics that the amplifier added than played hard, at least 20 dB
/// lower against the tone, with every control at its start.
#[test]
fn a_soft_note_is_far_cleaner_than_a_hard_one() {
    let least_apart = -20.0;
    let share = |volts: f64| {
        let mut amplifier = amplifier(&started());
        let peak = volts * TWICE.sqrt() / VOLTS_A_SAMPLE;
        effect_harmonics(|sample| amplifier.process(sample), peak, RATE)
    };
    let (soft, hard) = (share(VELOCITY_40_VOLTS), share(VELOCITY_127_VOLTS));
    println!("soft {soft:.4}, hard {hard:.4}, {:.1} dB", decibels(soft / hard));
    assert!(decibels(soft / hard) <= least_apart, "soft {soft:.4}, hard {hard:.4}");
}

/// 5: no tone that is not a harmonic is heard in a high saw at full Gain: the strongest is under the sound's strongest
/// partial by 50 dB for a saw near 2 kHz, whose harmonics fold to places between them.
#[test]
fn no_stray_tone_is_heard_in_a_high_saw_at_full_gain() {
    let mut amplifier = amplifier(&at(FULL, MIDDLE_PLACE));
    let stray = HIGH_SAW.stray(|sample| amplifier.process(sample));
    println!("{:.1} dB at {} Hz", stray.decibels, stray.hertz);
    assert!(stray.decibels < HIGH_SAW.most, "{:.1} dB at {} Hz", stray.decibels, stray.hertz);
}

/// 7: with no cabinet the highs are there that a cabinet takes away, at least 12 dB more at 8 kHz.
#[test]
fn with_no_cabinet_the_highs_are_whole() {
    let (high, least) = (8_000.0, 12.0);
    let highs = |cabinet: SpeakerCabinet| {
        let mut effect = started();
        effect.put(&CABINET, Some(cabinet));
        let mut amplifier = amplifier(&effect);
        level_change(high, QUIET, |sample| amplifier.process(sample))
    };
    let more = highs(SpeakerCabinet::Off) - highs(SpeakerCabinet::ClosedVintage);
    assert!(more >= least, "{more:.1} dB");
}

/// 8: the sound gets darker as the microphone moves from the cone's middle to its edge, 4 kHz by 6 to 14 dB, and a
/// change while a note sounds makes no jump larger than the note's own.
#[test]
fn the_microphone_toward_the_edge_is_darker_and_moves_without_a_click() {
    let (high, least, most) = (4_000.0, 6.0, 14.0);
    let at_place = |place: i64| {
        let mut effect = started();
        assert!(effect.set(&MIC_POSITION, Some(place)).is_ok());
        amplifier(&effect)
    };
    let highs = |place: i64| {
        let mut amplifier = at_place(place);
        level_change(high, QUIET, |sample| amplifier.process(sample))
    };
    let fall = highs(0) - highs(FULL);
    assert!((least..=most).contains(&fall), "{fall:.1} dB");
    let mut played = at_place(0);
    let before = heard_hard(&mut played, NOTE_HERTZ, 0..SECOND);
    let mut moved = at_place(FULL);
    moved.carry(&mut played);
    let after = heard_hard(&mut moved, NOTE_HERTZ, SECOND..2 * SECOND);
    let around = largest_jump(&[&before[SECOND - PAIR..], &after].concat());
    let own = largest_jump(&before[SECOND / 2..]);
    assert!(around <= own * MOST_OVER_NOTE, "{around} over {own}");
}

/// The largest change of the slope from a sample to the next, which a click makes large and a steeper note does not.
fn largest_bend(samples: &[f32]) -> f32 {
    let slopes: Vec<f32> = samples.windows(PAIR).map(|pair| pair[1] - pair[0]).collect();
    largest_jump(&slopes)
}

/// Bass drive moved from one end to the other while a low note sounds bends the sound no more suddenly than the note
/// itself does at either end.
#[test]
fn bass_drive_moves_without_a_click() {
    let (low_notes, moves) = ([55.0, 110.0], [(0, 100), (100, 0)]);
    let at_place = |place: i64| {
        let mut effect = started();
        assert!(effect.set(&BASS_DRIVE, Some(place)).is_ok());
        amplifier(&effect)
    };
    for hertz in low_notes {
        for (from, to) in moves {
            let mut played = at_place(from);
            let before = heard_hard(&mut played, hertz, 0..SECOND);
            let mut moved = at_place(to);
            moved.carry(&mut played);
            let after = heard_hard(&mut moved, hertz, SECOND..2 * SECOND);
            let half = SECOND / 2;
            let own = largest_bend(&before[half..]).max(largest_bend(&after[half..]));
            let around = largest_bend(&[&before[SECOND - BEND_SAMPLES..], &after].concat());
            assert!(around <= own * MOST_OVER_NOTE, "{hertz} Hz, {from} to {to}: {around}, {own}");
        }
    }
}

/// 27: a person who plays nothing hears nothing: every sample is exactly 0 at every end of Gain and Master.
#[test]
fn silence_stays_silent() {
    for (gain, master) in GAINS_AND_MASTERS {
        let mut amplifier = amplifier(&at(gain, master));
        assert!((0..SECOND).all(|_| amplifier.process(0.0) == 0.0), "Gain {gain}, Master {master}");
    }
}

/// 28: after a note has ended the sound is 60 dB under its level within a second, and every sample is 0 within three.
#[test]
fn the_sound_ends_with_the_note() {
    let (low, loud, most_left) = (110.0, 0.6, -60.0);
    for (gain, master) in GAINS_AND_MASTERS {
        let mut amplifier = amplifier(&at(gain, master));
        let note = heard(&mut amplifier, low, loud, 0..SECOND);
        let ending = heard(&mut amplifier, low, 0.0, 0..LISTENED);
        let left = level(&ending[SECOND..SECOND + TENTH_SECOND]) - level(&note[SECOND / 2..]);
        assert!(left < most_left, "Gain {gain}, Master {master}: {left:.0} dB");
        assert!(ending[SILENT_AFTER..].iter().all(|sample| *sample == 0.0), "Gain {gain}");
    }
}

/// 33: a hard chord is clean at Gain 10, at the edge at 40, crunches at 70 and is distorted whole at 100.
#[test]
fn breakup_grows_with_gain() {
    let gains = [10.0, 40.0, 70.0, 100.0];
    let (most_clean, least_edge, least_crunch) = (0.03, 0.07, 0.30);
    let (least_full, most_full) = (0.38, 0.50);
    let harmonics = gains.map(|gain| read(HARD_CHORD_VOLTS, gain).harmonics);
    let [clean, edge, crunch, full] = harmonics;
    assert!(clean < most_clean && edge > least_edge && crunch > least_crunch, "{harmonics:.3?}");
    assert!((least_full..most_full).contains(&full), "{harmonics:.3?}");
}

/// What a soft note and a hard chord become at one place of Gain.
#[derive(Debug)]
struct SoftAndHard {
    soft: PreampReading,
    hard: PreampReading,
}

impl SoftAndHard {
    fn at_gain(gain: f64) -> SoftAndHard {
        SoftAndHard { soft: read(SOFT_NOTE_VOLTS, gain), hard: read(HARD_CHORD_VOLTS, gain) }
    }

    /// How many decibels the hard chord is louder than the soft note.
    fn louder(&self) -> f64 {
        decibels(self.hard.volts / self.soft.volts)
    }
}

/// 34: at Gain 40 a soft note is clean and a hard one is not, and the hard one is louder.
#[test]
fn the_hand_decides_at_gain_40() {
    let (gain, least_louder, most_louder) = (40.0, 7.0, 11.5);
    let (most_clean, least_edge) = (0.03, 0.07);
    let played = SoftAndHard::at_gain(gain);
    let louder = played.louder();
    assert!((least_louder..=most_louder).contains(&louder), "{louder:.1} dB");
    let SoftAndHard { soft, hard } = &played;
    assert!(soft.harmonics < most_clean && hard.harmonics > least_edge, "{played:?}");
}

/// 35, its first part: at Gain 80 even a soft note is distorted, less than a hard one and nearly as loud, the last stage
/// at a limit most of the time.
#[test]
fn high_gain_is_plainly_distorted() {
    let (gain, least_soft, least_hard) = (80.0, 0.15, 0.36);
    let (most_of_the_time, most_louder) = (0.7, 3.0);
    let played = SoftAndHard::at_gain(gain);
    let SoftAndHard { soft, hard } = &played;
    let last = hard.stages.last().expect("a last stage");
    assert!(soft.harmonics > least_soft && soft.harmonics < hard.harmonics, "{played:?}");
    assert!(hard.harmonics > least_hard && last.at_a_limit() > most_of_the_time, "{played:?}");
    assert!(played.louder() <= most_louder, "{:.1} dB", played.louder());
}

/// 35, its second part: at Gain 100 both are distorted whole, and more than one stage is past its limits.
#[test]
fn full_gain_distorts_soft_and_hard_alike() {
    let (gain, least_soft, least_hard, most_louder) = (100.0, 0.33, 0.38, 1.5);
    let (least_shut, least_limited, shut_volts, conducting_volts) = (0.2, 0.85, -2.9, 1.65);
    let played = SoftAndHard::at_gain(gain);
    let SoftAndHard { soft, hard } = &played;
    let [_, second, last] = &hard.stages[..] else { panic!("not three stages: {played:?}") };
    assert!(soft.harmonics > least_soft && hard.harmonics > least_hard, "{played:?}");
    assert!(played.louder() <= most_louder, "{:.1} dB", played.louder());
    assert!(second.shut > least_shut && last.at_a_limit() > least_limited, "{played:?}");
    assert!(last.lowest < shut_volts && last.highest > conducting_volts, "{played:?}");
}

/// 36: at Gain 100 a note that dies away falls less than half as far in a second as it does going in.
#[test]
fn full_gain_sustains_a_note_that_dies_away() {
    let mut amplifier = amplifier(&at(FULL, MIDDLE_PLACE));
    let note = reference(HARD_CHORD_VOLTS, DYING_NOTE_SECONDS);
    let out: Vec<f64> = note.iter().map(|sample| amplifier.process(*sample)).collect();
    let level_from = |samples: &[f64], start: usize| level(&samples[start..start + FALL_START]);
    let fall = |samples: &[f64]| {
        level_from(samples, FALL_START) - level_from(samples, FALL_START + SECOND)
    };
    println!("falls {:.1} dB in, {:.1} dB out", fall(&note), fall(&out));
    assert!(fall(&out) < fall(&note) / TWICE, "{} of {}", fall(&out), fall(&note));
}

/// 36: at Gain 100 a soft note after a hard one has within 0.3 seconds the level that it has alone, within a decibel.
#[test]
fn a_soft_note_after_a_hard_one_is_soon_as_loud_as_alone() {
    let settled = SETTLED..SECOND / 2;
    let effect = at(FULL, MIDDLE_PLACE);
    let soft_note =
        |played: &mut GuitarAmplifier| heard(played, NOTE_HERTZ, SOFT_NOTE_VOLTS, 0..SECOND);
    let alone = soft_note(&mut amplifier(&effect));
    let mut after_hard = amplifier(&effect);
    heard(&mut after_hard, NOTE_HERTZ, HARD_CHORD_VOLTS, 0..SECOND);
    let after = soft_note(&mut after_hard);
    let apart = level(&after[settled.clone()]) - level(&alone[settled]);
    println!("soft after hard {apart:.2} dB from alone");
    assert!(apart.abs() < 1.0, "{apart:.2} dB");
}

/// 36: at Gain 100 nothing moves the level of a steady tone slowly: its sixth second is as loud as its third.
#[test]
fn full_gain_leaves_a_steady_tone_at_its_level() {
    let most_moved = 0.2;
    let mut steady = amplifier(&at(FULL, MIDDLE_PLACE));
    let out = heard(&mut steady, NOTE_HERTZ, HARD_CHORD_VOLTS, 0..SIXTH_SECOND.end);
    let moved = level(&out[SIXTH_SECOND]) - level(&out[THIRD_SECOND]);
    println!("steady moved {moved:.2} dB");
    assert!(moved.abs() < most_moved, "{moved:.2} dB");
}

/// 37: at Gain 100 a hard chord is not thinner or quieter than at Gain 70.
#[test]
fn full_gain_does_not_thin_the_sound() {
    let (high_gain, full_gain, half_the_time) = (70.0, 100.0, 0.5);
    let (high, full) = (read(HARD_CHORD_VOLTS, high_gain), read(HARD_CHORD_VOLTS, full_gain));
    println!("{:.2} V, then {:.2} V, shut {:?}", high.volts, full.volts, full.stages);
    assert!(full.volts >= high.volts, "{} V, then {} V", high.volts, full.volts);
    let (_, before_the_last) = full.stages.split_last().expect("a last stage");
    assert!(before_the_last.iter().all(|stage| stage.shut <= half_the_time), "{:?}", full.stages);
}

/// Playing takes no memory, whatever is played and while a control moves.
#[test]
fn playing_allocates_nothing() {
    let gain = 90;
    let mut before = amplifier(&started());
    let mut turned = started();
    assert!(turned.set(&GAIN, Some(gain)).is_ok());
    let mut played = amplifier(&turned);
    assert_no_alloc(|| {
        played.carry(&mut before);
        for place in 0..SECOND {
            played.process(tone(NOTE_HERTZ, HARD_CHORD_VOLTS, place));
        }
    });
}

/// A sample that is not a number leaves the Amplifier able to play: a tenth of a second later every sample is one.
#[test]
fn a_sample_that_is_not_a_number_passes() {
    let mut amplifier = amplifier(&started());
    amplifier.process(f64::NAN);
    let out = heard(&mut amplifier, NOTE_HERTZ, HARD_CHORD_VOLTS, 0..SECOND);
    assert!(out[TENTH_SECOND..].iter().all(|sample| sample.is_finite()));
}
