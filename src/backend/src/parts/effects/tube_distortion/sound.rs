// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Tube Distortion: a stage at four or eight times the rate, its loudness matched to the sound that went in.

use llamatron_names::spec;
use rmpv::Value;

use super::modes::Mode;
use super::names;
use crate::dsp::ear::{matching_level, LoudnessMatch};
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::StackedHalfbands;
use crate::dsp::tube::stage::{Bias, Stage};
use crate::dsp::{Biquad, BUTTERWORTH_Q, DECIBELS_A_DECADE, DECIBEL_BASE, HALF, OCTAVE};
use crate::protocol::values::{is_on, number, word};

/// The volts that full scale reaches the grid with at no Drive, and what Drive and Range add.
const LEAST_VOLTS: f64 = 1.0;
const DRIVE_DECIBELS: f64 = 36.0;
const BRIGHT_DECIBELS: f64 = 10.0;
const HOT_DECIBELS: f64 = 28.0;
const BRIGHT_TOP: ShelfCorners = ShelfCorners {
    zero_hertz: 1_500.0,
    pole_hertz: 4_500.0,
};
const TOP_CUT_HERTZ: f64 = 7_000.0;
const DC_HERTZ: f64 = 12.0;
/// The stages' own roll-off, from their plates' capacitance and the load that follows.
const ROLL_OFF_HERTZ: f64 = 6_500.0;
const ROLL_OFF_QUALITY: f64 = 0.6;

/// The most that full scale makes of a volt at the start, so that a stage starved of nearly everything is not turned up
/// for ever, and how far past its start the loudness match may turn it up.
const MOST_LEVEL: f64 = 1.0;
const MOST_RISE: f64 = 8.0;
/// How many times the rate is doubled, and how many for the steepest edges.
const DOUBLINGS: usize = 2;
const MOST_DOUBLINGS: usize = 3;

pub struct TubeDistortion {
    gain: f64,
    /// What lifts the treble on the way in, on the Bright range.
    bright: Option<FirstOrderShelf>,
    doublings: usize,
    halfbands: StackedHalfbands,
    stages: Stages,
    blocker: OnePoleHighpass,
    roll_off: Biquad,
    top_cut: Option<Biquad>,
    matched: LoudnessMatch,
    mix: f64,
    /// The plain sound as late as the stages', or none if only the stages are heard.
    plain: Option<StackedHalfbands>,
}

/// The mode's stage, and the second stage that it feeds through a divider.
struct Stages {
    first: Stage,
    between: f64,
    second: Stage,
}

impl Stages {
    #[inline]
    fn process(&mut self, volts: f64) -> f64 {
        self.second
            .process(self.first.process(volts) * self.between)
    }

    fn reset(&mut self) {
        self.first.reset();
        self.second.reset();
    }
}

/// What the stages are made of: the mode and where its Bias and Sag rest it, the second stage's resting place, and how
/// hard the sound drives the first.
struct Circuitry {
    mode: &'static Mode,
    bias: Bias,
    second_bias: Bias,
    gain: f64,
}

impl Circuitry {
    /// The stages at a rate, the divider between them set so that the matched sound drives the second stage as hard
    /// whatever the mode.
    fn stages(&self, rate: f64) -> Stages {
        let first = stage(self.mode, self.bias, rate);
        let mut alone = stage(self.mode, self.bias, rate);
        let gain = self.gain;
        let first_level = matched_level(rate, &mut |input| alone.process(input * gain));
        Stages {
            first,
            between: self.mode.second_stage_volts * first_level,
            second: stage(Mode::second_stage(), self.second_bias, rate),
        }
    }
}

impl TubeDistortion {
    pub fn compiled(spec: &Value, rate: f64) -> TubeDistortion {
        let share = |key: &str| number(spec, key, 0.0).clamp(0.0, 1.0);
        let mode = Mode::named(word(spec, names::MODE, names::TRIODE));
        let range = word(spec, names::RANGE, names::NORMAL);
        let range_decibels = match range {
            names::BRIGHT => BRIGHT_DECIBELS,
            names::HOT => HOT_DECIBELS,
            _ => 0.0,
        };
        let decibels = DRIVE_DECIBELS * share(names::DRIVE) + range_decibels;
        let sag = share(names::SAG);
        let circuitry = Circuitry {
            mode,
            bias: mode.bias(share(names::BIAS), sag),
            second_bias: Mode::second_stage().bias(HALF, sag),
            gain: LEAST_VOLTS * DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE),
        };
        let mix = number(spec, spec::MIX, 1.0);
        let doublings = if range == names::HOT || mode.has_sharp_folds() {
            MOST_DOUBLINGS
        } else {
            DOUBLINGS
        };
        let mut trial = circuitry.stages(rate);
        let gain = circuitry.gain;
        let starting = matched_level(rate, &mut |input| trial.process(input * gain));
        TubeDistortion {
            gain,
            bright: (range == names::BRIGHT).then(|| FirstOrderShelf::new(BRIGHT_TOP, rate)),
            doublings,
            halfbands: StackedHalfbands::default(),
            stages: circuitry.stages(rate * OCTAVE.powi(doublings as i32)),
            blocker: OnePoleHighpass::new(DC_HERTZ, rate),
            roll_off: Biquad::low_pass(ROLL_OFF_HERTZ, ROLL_OFF_QUALITY, rate),
            top_cut: is_on(spec, names::TOP_CUT)
                .then(|| Biquad::low_pass(TOP_CUT_HERTZ, BUTTERWORTH_Q, rate)),
            matched: LoudnessMatch::steady(rate, starting, starting * MOST_RISE),
            mix,
            plain: (mix < 1.0).then(StackedHalfbands::default),
        }
    }

    pub fn reset(&mut self) {
        if let Some(bright) = self.bright.as_mut() {
            bright.reset();
        }
        self.halfbands = StackedHalfbands::default();
        self.stages.reset();
        self.blocker.reset();
        self.roll_off.reset();
        self.matched.reset();
        if let Some(top_cut) = self.top_cut.as_mut() {
            top_cut.reset();
        }
        if let Some(plain) = self.plain.as_mut() {
            *plain = StackedHalfbands::default();
        }
    }

    /// One sample, blended by Mix with the sound that went in, as late as it.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let lifted = match self.bright.as_mut() {
            Some(bright) => bright.process(input),
            None => input,
        };
        let stages = &mut self.stages;
        let plate = self
            .halfbands
            .run(self.doublings, lifted * self.gain, &mut |volts| {
                stages.process(volts)
            });
        let rounded = self.roll_off.process(self.blocker.process(plate));
        let shaped = match self.top_cut.as_mut() {
            Some(top_cut) => top_cut.process(rounded),
            None => rounded,
        };
        let wet = self.matched.process(input, shaped);
        let Some(plain) = self.plain.as_mut() else {
            return wet;
        };
        let dry = plain.run(self.doublings, input, &mut |sample| sample);
        dry + (wet - dry) * self.mix
    }
}

fn stage(mode: &'static Mode, bias: Bias, rate: f64) -> Stage {
    Stage::new(mode.curve(), &mode.around, bias, rate)
}

/// What a stage's volts are scaled by so that the matched sound comes out as loud as it goes in.
fn matched_level(rate: f64, plate: &mut dyn FnMut(f64) -> f64) -> f64 {
    let mut blocker = OnePoleHighpass::new(DC_HERTZ, rate);
    let level = matching_level(rate, &mut |input| blocker.process(plate(input)));
    level.min(MOST_LEVEL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::{harmonic_decibels, stray_decibels_under};
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND, TENTH_SECOND};

    const MODES: [&str; 4] = [
        names::TRIODE,
        names::PENTODE,
        names::BREAKAWAY,
        names::RECTIFIER,
    ];
    const HALF: f64 = 0.5;
    /// How long the loudness match takes to settle on a tone, as its gain moves over most of two seconds.
    const SETTLING_SECONDS: usize = 4;
    const NOTE: f64 = 220.0;
    const SECOND_HARMONIC: usize = 2;
    const THIRD_HARMONIC: usize = 3;

    struct Panel {
        drive: f64,
        bias: f64,
        sag: f64,
        range: &'static str,
    }

    const MIDDLE: Panel = Panel {
        drive: HALF,
        bias: HALF,
        sag: HALF,
        range: names::NORMAL,
    };

    fn effect(mode: &str, panel: &Panel) -> TubeDistortion {
        let spec = Value::Map(vec![
            (names::MODE.into(), mode.into()),
            (names::DRIVE.into(), panel.drive.into()),
            (names::BIAS.into(), panel.bias.into()),
            (names::SAG.into(), panel.sag.into()),
            (names::RANGE.into(), panel.range.into()),
        ]);
        TubeDistortion::compiled(&spec, RATE)
    }

    /// A second of a tone, once the loudness match has settled on it.
    fn played(effect: &mut TubeDistortion, hertz: f64, level: f64) -> Vec<f32> {
        let settled = SECOND * SETTLING_SECONDS;
        let all: Vec<f32> = (0..settled + SECOND)
            .map(|place| effect.process(sine(hertz, level, place)) as f32)
            .collect();
        all[settled..].to_vec()
    }

    fn harmonic(samples: &[f32], number: usize) -> f64 {
        harmonic_decibels(samples, SECOND, NOTE as usize, number)
    }

    #[test]
    fn a_triode_leads_with_even_harmonics_and_a_pentode_with_odd() {
        let (soft, loud) = (0.2, 0.45);
        let triode = played(&mut effect(names::TRIODE, &MIDDLE), NOTE, soft);
        assert!(harmonic(&triode, SECOND_HARMONIC) > harmonic(&triode, THIRD_HARMONIC));
        let pentode = played(&mut effect(names::PENTODE, &MIDDLE), NOTE, loud);
        assert!(harmonic(&pentode, THIRD_HARMONIC) > harmonic(&pentode, SECOND_HARMONIC));
    }

    #[test]
    fn breakaway_is_clean_until_it_gives_way_and_then_a_louder_note_is_quieter() {
        let (soft, loud, loudest, clean) = (0.2, 0.45, 0.9, -35.0);
        let out = played(&mut effect(names::BREAKAWAY, &MIDDLE), NOTE, soft);
        assert!(harmonic(&out, SECOND_HARMONIC) < clean);
        let pushed = Panel {
            drive: 1.0,
            ..MIDDLE
        };
        // The loudness match follows over most of a second, so the quieter louder note is heard as it comes in.
        let mut tube = effect(names::BREAKAWAY, &pushed);
        let before = played(&mut tube, NOTE, loud);
        let louder: Vec<f32> = (0..TENTH_SECOND)
            .map(|place| tube.process(sine(NOTE, loudest, place)) as f32)
            .collect();
        assert!(rms(&louder) < rms(&before[SECOND - TENTH_SECOND..]));
    }

    #[test]
    fn a_starved_rectifier_doubles_the_pitch() {
        let soft = 0.2;
        let starved = Panel {
            bias: 0.0,
            ..MIDDLE
        };
        let out = played(&mut effect(names::RECTIFIER, &starved), NOTE, soft);
        let second = harmonic(&out, SECOND_HARMONIC);
        assert!(second > 0.0, "{second:.1} dB over the note itself");
    }

    #[test]
    fn the_loudness_is_matched_at_every_drive_and_level() {
        // The match weighs the treble as the ear does, so a mode that moves the sound up an octave reads lower as a plain
        // root mean square.
        let (soft, loud, near) = (0.2, 0.9, 3.0);
        for mode in MODES {
            for drive in [0.0, HALF, 1.0] {
                for level in [soft, loud] {
                    let full = std::f64::consts::FRAC_1_SQRT_2 * level;
                    let panel = Panel { drive, ..MIDDLE };
                    let out = played(&mut effect(mode, &panel), NOTE, level);
                    let moved = decibels(rms(&out) / full);
                    assert!(
                        moved.abs() < near,
                        "{mode} at {drive}, {level}: {moved:.1} dB"
                    );
                }
            }
        }
    }

    #[test]
    fn the_default_drive_breaks_up() {
        let (level, broken) = (0.45, -20.0);
        for mode in [names::TRIODE, names::PENTODE] {
            let out = played(&mut effect(mode, &MIDDLE), NOTE, level);
            let strongest = harmonic(&out, SECOND_HARMONIC).max(harmonic(&out, THIRD_HARMONIC));
            assert!(strongest > broken, "{mode}: {strongest:.1} dB");
        }
    }

    #[test]
    fn sag_recovers_after_a_loud_passage() {
        let (soft, loud) = (0.1, 0.9);
        // How much quieter the first tenth of a second of a soft note is than its third tenth, after a loud passage.
        let recovery = |sag: f64| {
            let mut tube = effect(names::TRIODE, &Panel { sag, ..MIDDLE });
            played(&mut tube, NOTE, loud);
            let (first, third) = (TENTH_SECOND, TENTH_SECOND + TENTH_SECOND);
            let out: Vec<f32> = (0..third + TENTH_SECOND)
                .map(|place| tube.process(sine(NOTE, soft, place)) as f32)
                .collect();
            decibels(rms(&out[..first]) / rms(&out[third..]))
        };
        let moved = 0.5;
        let apart = (recovery(1.0) - recovery(0.0)).abs();
        assert!(apart > moved, "{apart}");
    }

    #[test]
    fn a_high_note_stays_clean_where_it_is_heard() {
        let (hertz, loud, heard_under, most_stray) = (5_003, 0.8, 18_000, -40.0);
        for mode in MODES {
            let panel = Panel {
                drive: 1.0,
                ..MIDDLE
            };
            let out = played(&mut effect(mode, &panel), f64::from(hertz), loud);
            let stray = stray_decibels_under(&out, SECOND, hertz as usize, heard_under);
            assert!(stray < most_stray, "{mode}: {stray:.1} dB");
        }
    }

    #[test]
    fn a_sample_that_is_no_number_is_survived() {
        let soft = 0.2;
        for mode in MODES {
            let mut tube = effect(mode, &MIDDLE);
            tube.process(f64::NAN);
            tube.process(f64::INFINITY);
            tube.reset();
            let out = played(&mut tube, NOTE, soft);
            assert!(out.iter().all(|sample| sample.is_finite()), "{mode}");
        }
    }

    #[test]
    fn silence_stays_silent_and_full_scale_stays_bounded() {
        // A starved rectifier's pulses are matched in loudness, so their peaks stand higher than a sine's.
        let most = 3.0;
        for mode in MODES {
            for bias in [0.0, HALF, 1.0] {
                for range in [names::NORMAL, names::BRIGHT, names::HOT] {
                    let mut tube = effect(
                        mode,
                        &Panel {
                            bias,
                            range,
                            ..MIDDLE
                        },
                    );
                    assert!((0..SECOND).all(|_| tube.process(0.0) == 0.0));
                    let loud = played(&mut tube, NOTE, 1.0);
                    let peak = loud
                        .iter()
                        .fold(0.0f32, |most, sample| most.max(sample.abs()));
                    assert!(f64::from(peak) < most, "{mode} {bias} {range}: {peak}");
                }
            }
        }
    }
}
