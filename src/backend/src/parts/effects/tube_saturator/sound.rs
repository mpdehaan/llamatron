// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Tube Saturator: its chain at four times the rate, its loudness matched to the sound that went in.

use llamatron_names::spec;
use rmpv::Value;

use super::chain::{Amounts, Chain, Parallel, ParallelTube, Tone};
use super::names;
use crate::dsp::ear::{matching_level, LoudnessMatch};
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::StackedHalfbands;
use crate::dsp::{flushed, OCTAVE};
use crate::protocol::values::{is_on, number, word};

const DOUBLINGS: usize = 2;
const DC_HERTZ: f64 = 5.0;
/// How far past its start the loudness match may turn the chain up.
const MOST_RISE: f64 = 4.0;
const AIR: ShelfCorners = ShelfCorners {
    zero_hertz: 10_000.0,
    pole_hertz: 16_000.0,
};

pub struct TubeSaturator {
    halfbands: StackedHalfbands,
    chain: Chain,
    blocker: OnePoleHighpass,
    air: Option<FirstOrderShelf>,
    matched: LoudnessMatch,
    mix: f64,
    /// The plain sound as late as the chain's, or none if only the chain is heard.
    plain: Option<StackedHalfbands>,
}

impl TubeSaturator {
    pub fn compiled(spec: &Value, rate: f64) -> TubeSaturator {
        let amounts = amounts(spec);
        let mix = number(spec, spec::MIX, 1.0);
        let mut trial = Chain::new(&amounts, rate);
        let mut blocker = OnePoleHighpass::new(DC_HERTZ, rate);
        let starting = matching_level(rate, &mut |input| blocker.process(trial.process(input)));
        TubeSaturator {
            halfbands: StackedHalfbands::default(),
            chain: Chain::new(&amounts, rate * OCTAVE.powi(DOUBLINGS as i32)),
            blocker: OnePoleHighpass::new(DC_HERTZ, rate),
            air: is_on(spec, names::AIR).then(|| FirstOrderShelf::new(AIR, rate)),
            matched: LoudnessMatch::steady(rate, starting, starting * MOST_RISE),
            mix,
            plain: (mix < 1.0).then(StackedHalfbands::default),
        }
    }

    pub fn reset(&mut self) {
        self.halfbands = StackedHalfbands::default();
        self.chain.reset();
        self.blocker.reset();
        self.matched.reset();
        if let Some(air) = self.air.as_mut() {
            air.reset();
        }
        if let Some(plain) = self.plain.as_mut() {
            *plain = StackedHalfbands::default();
        }
    }

    /// One sample, blended by Mix with the sound that went in, as late as it.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let chain = &mut self.chain;
        let colored = self
            .halfbands
            .run(DOUBLINGS, input, &mut |sample| chain.process(sample));
        let moving = flushed(self.blocker.process(colored));
        let aired = match self.air.as_mut() {
            Some(air) => air.process(moving),
            None => moving,
        };
        let wet = self.matched.process(input, aired);
        let Some(plain) = self.plain.as_mut() else {
            return wet;
        };
        let dry = plain.run(DOUBLINGS, input, &mut |sample| sample);
        dry + (wet - dry) * self.mix
    }
}

fn amounts(spec: &Value) -> Amounts {
    let share = |key: &str| number(spec, key, 0.0).clamp(0.0, 1.0);
    Amounts {
        pentode: share(names::PENTODE),
        triode: share(names::TRIODE),
        iron: share(names::IRON),
        parallel: is_on(spec, names::SATURATION_ON).then(|| parallel(spec)),
    }
}

fn parallel(spec: &Value) -> Parallel {
    Parallel {
        amount: number(spec, names::SATURATION, 0.0).clamp(0.0, 1.0),
        tone: match word(spec, names::TONE, names::FLAT) {
            names::LOW => Tone::Low,
            names::HIGH => Tone::High,
            _ => Tone::Flat,
        },
        tube: if is_on(spec, names::ALT_TUBE) {
            ParallelTube::Alternate
        } else {
            ParallelTube::Usual
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::{harmonic_decibels, stray_decibels_under};
    use crate::dsp::testing::{decibels, rms, sine, RATE, SECOND};

    const HALF: f64 = 0.5;
    /// How long the loudness match takes to settle on a tone, as its gain moves over most of two seconds.
    const SETTLING_SECONDS: usize = 4;
    const NOTE: f64 = 220.0;
    const SECOND_HARMONIC: usize = 2;
    const THIRD_HARMONIC: usize = 3;
    const NO_AMOUNTS: [(&str, f64); 3] = [
        (names::PENTODE, 0.0),
        (names::TRIODE, 0.0),
        (names::IRON, 0.0),
    ];

    /// The effect with nothing but the amounts given.
    fn effect(amounts: &[(&str, f64)]) -> TubeSaturator {
        let mut pairs: Vec<(Value, Value)> = amounts
            .iter()
            .map(|(key, amount)| ((*key).into(), (*amount).into()))
            .collect();
        for (key, _) in amounts {
            if *key == names::SATURATION {
                pairs.push((names::SATURATION_ON.into(), true.into()));
            }
        }
        TubeSaturator::compiled(&Value::Map(pairs), RATE)
    }

    /// A second of a tone, once the loudness match has settled on it.
    fn played(effect: &mut TubeSaturator, hertz: f64, level: f64) -> Vec<f32> {
        let settled = SECOND * SETTLING_SECONDS;
        let all: Vec<f32> = (0..settled + SECOND)
            .map(|place| effect.process(sine(hertz, level, place)) as f32)
            .collect();
        all[settled..].to_vec()
    }

    fn harmonic(amounts: &[(&str, f64)], hertz: f64, number: usize) -> f64 {
        let out = played(&mut effect(amounts), hertz, HALF);
        harmonic_decibels(&out, SECOND, hertz as usize, number)
    }

    /// Everything on the page turned all the way up.
    const EVERYTHING: [(&str, f64); 4] = [
        (names::PENTODE, 1.0),
        (names::TRIODE, 1.0),
        (names::IRON, 1.0),
        (names::SATURATION, 1.0),
    ];

    /// The page's starting amounts.
    const DEFAULTS: [(&str, f64); 3] = [
        (names::PENTODE, 0.4),
        (names::TRIODE, 0.4),
        (names::IRON, 0.4),
    ];
    /// A loud part's level.
    const LOUD: f64 = 0.7;

    #[test]
    fn the_defaults_add_warm_harmonics_that_grow_toward_all_the_way_up() {
        let level = |amounts: &[(&str, f64)]| {
            let out = played(&mut effect(amounts), NOTE, LOUD);
            harmonic_decibels(&out, SECOND, NOTE as usize, SECOND_HARMONIC)
        };
        let (least, most, richer) = (-36.0, -26.0, -24.0);
        let warm = level(&DEFAULTS);
        assert!((least..most).contains(&warm), "{warm:.1} dB");
        let triode = level(&[(names::TRIODE, 1.0)]);
        assert!(triode > richer, "{triode:.1} dB");
    }

    #[test]
    fn a_loud_passage_is_held_down_as_it_comes_in() {
        // The supply sags within a few milliseconds of a loud note after a quiet one: the note's first two milliseconds
        // against its fortieth to sixtieth.
        let (quiet, least, most) = (0.1, 1.5, 5.0);
        let (first, from, to) = (96, 1_920, 2_880);
        let mut chain = effect(&DEFAULTS);
        played(&mut chain, NOTE, quiet);
        let burst: Vec<f32> = (0..to)
            .map(|place| chain.process(sine(NOTE, LOUD, place)) as f32)
            .collect();
        let held = decibels(rms(&burst[..first]) / rms(&burst[from..to]));
        assert!((least..most).contains(&held), "{held:.1} dB");
        let mut clean = effect(&NO_AMOUNTS);
        played(&mut clean, NOTE, quiet);
        let plain: Vec<f32> = (0..to)
            .map(|place| clean.process(sine(NOTE, LOUD, place)) as f32)
            .collect();
        let none = decibels(rms(&plain[..first]) / rms(&plain[from..to]));
        assert!(none.abs() < least, "{none:.1} dB");
    }

    #[test]
    fn iron_lifts_the_top_of_the_band() {
        // The loudness match levels the whole, so the top is heard against a middle tone played with it.
        let (quiet, middle, eighteenth, lift) = (0.05, 1_000, 18, 0.3);
        let settled = SECOND * SETTLING_SECONDS;
        let top_against_middle = |iron: f64| {
            let mut chain = effect(&[(names::IRON, iron)]);
            let out: Vec<f32> = (0..settled + SECOND)
                .map(|place| {
                    let low = sine(f64::from(middle), quiet, place);
                    let high = sine(f64::from(middle * eighteenth), quiet, place);
                    chain.process(low + high) as f32
                })
                .collect();
            harmonic_decibels(&out, SECOND, middle as usize, eighteenth as usize)
        };
        let lifted = top_against_middle(1.0) - top_against_middle(0.0);
        assert!(lifted > lift, "{lifted:.2} dB");
    }

    #[test]
    fn it_is_clean_at_nothing_and_each_tube_adds_its_own_harmonics() {
        let clean = -45.0;
        assert!(harmonic(&NO_AMOUNTS, NOTE, SECOND_HARMONIC) < clean);
        assert!(harmonic(&NO_AMOUNTS, NOTE, THIRD_HARMONIC) < clean);
        let pentode = [(names::PENTODE, 1.0)];
        assert!(
            harmonic(&pentode, NOTE, THIRD_HARMONIC) > harmonic(&pentode, NOTE, SECOND_HARMONIC)
        );
        let triode = [(names::TRIODE, 1.0)];
        assert!(harmonic(&triode, NOTE, SECOND_HARMONIC) > harmonic(&triode, NOTE, THIRD_HARMONIC));
    }

    #[test]
    fn iron_saturates_the_bass_and_leaves_the_treble() {
        let iron = [(names::IRON, 1.0)];
        let (bass, treble, rich, clean) = (40.0, 2_000.0, -25.0, -60.0);
        assert!(harmonic(&iron, bass, THIRD_HARMONIC) > rich);
        assert!(harmonic(&iron, treble, THIRD_HARMONIC) < clean);
    }

    #[test]
    fn the_loudness_is_matched() {
        let (level, near) = (0.2, 3.0);
        let full = std::f64::consts::FRAC_1_SQRT_2 * level;
        for amounts in [&NO_AMOUNTS[..], &[(names::SATURATION, 1.0)], &EVERYTHING] {
            let moved = decibels(rms(&played(&mut effect(amounts), NOTE, level)) / full);
            assert!(moved.abs() < near, "{amounts:?}: {moved:.1} dB");
        }
    }

    #[test]
    fn a_high_note_stays_clean_where_it_is_heard() {
        let (hertz, loud, heard_under, most_stray) = (5_003, 0.8, 18_000, -60.0);
        // A high note's loudness is far from the matched sound's, so its gain is given twice as long to settle, lest its
        // last movement spread the note across the spectrum.
        let mut chain = effect(&EVERYTHING);
        played(&mut chain, f64::from(hertz), loud);
        let out = played(&mut chain, f64::from(hertz), loud);
        let stray = stray_decibels_under(&out, SECOND, hertz as usize, heard_under);
        assert!(stray < most_stray, "{stray:.1} dB");
    }

    #[test]
    fn silence_stays_silent_and_loud_bass_and_bad_numbers_are_survived() {
        let (bass, most) = (20.0, 2.0);
        let mut chain = effect(&EVERYTHING);
        assert!((0..SECOND).all(|_| chain.process(0.0) == 0.0));
        let loud = played(&mut chain, bass, 1.0);
        assert!(loud.iter().all(|sample| f64::from(sample.abs()) < most));
        chain.process(f64::NAN);
        chain.reset();
        let again = played(&mut chain, NOTE, HALF);
        assert!(again.iter().all(|sample| sample.is_finite()));
    }
}
