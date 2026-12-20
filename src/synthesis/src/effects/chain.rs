// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's effects in order. A mono sound stays mono until the first effect that is stereo.

use llamatron_core::data::Data;

use super::{compiled, Effect};
use crate::effects::knobs::KnobModulation;
use crate::effects::sides::Side;

/// What the effects are given.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChainInput {
    Mono,
    Stereo,
}

pub struct EffectChain {
    left: Vec<Effect>,
    /// The right side's copy of each effect, which a stereo effect has no use for.
    right: Vec<Effect>,
    /// Where the sound becomes stereo, if it does.
    stereo_from: Option<usize>,
}

impl EffectChain {
    pub fn compiled(specs: &[Data], input: ChainInput, rate: f64) -> EffectChain {
        let mut left = compiled(specs, rate);
        let stereo_from = match input {
            ChainInput::Stereo => Some(0),
            ChainInput::Mono => left.iter().position(Effect::is_stereo),
        };
        let mut right = match stereo_from {
            Some(_) => compiled(specs, rate),
            None => Vec::new(),
        };
        // Once the sound is stereo, each side's copy of an effect that is not stereo itself plays that side, with that
        // side's parts.
        if let Some(from) = stereo_from {
            for (index, (effect, other)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
                if index >= from && !effect.is_stereo() {
                    effect.place_on(Side::Left);
                    other.place_on(Side::Right);
                }
            }
        }
        EffectChain { left, right, stereo_from }
    }

    /// Whether it holds any effect at all.
    pub fn has_effects(&self) -> bool {
        !self.left.is_empty()
    }

    pub fn is_stereo(&self) -> bool {
        self.stereo_from.is_some()
    }

    pub fn apply_mono(&mut self, buffer: &mut [f32]) {
        for effect in self.left.iter_mut() {
            effect.apply(buffer);
        }
    }

    /// Shape both sides. The right is only read once the sound has become stereo.
    pub fn apply_stereo(&mut self, left: &mut [f32], right: &mut [f32], input: ChainInput) {
        let stereo_from = self.stereo_from.unwrap_or(0);
        for (index, effect) in self.left.iter_mut().enumerate() {
            if index < stereo_from {
                effect.apply(left);
                continue;
            }
            if index == stereo_from && input == ChainInput::Mono {
                right.copy_from_slice(left);
            }
            if effect.is_stereo() {
                effect.apply_stereo(left, right);
                continue;
            }
            effect.apply(left);
            self.right[index].apply(right);
        }
    }

    pub fn reset(&mut self) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.reset();
        }
    }

    /// Go on from the motion of the effects an edit replaces, each from the one in its place.
    pub fn carry(&mut self, from: &mut EffectChain) {
        for (effect, old) in self.left.iter_mut().zip(&mut from.left) {
            effect.carry(old);
        }
    }

    pub fn seed(&mut self, number: u64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.seed(number);
        }
    }

    pub fn set_tempo(&mut self, tempo: f64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.set_tempo(tempo);
        }
    }

    /// Move each block's knobs, by its place.
    pub fn move_knobs(&mut self, moves: &KnobModulation) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.move_knobs(moves);
        }
    }

    /// How long the effects keep sounding after their input ends.
    pub fn tail_samples(&self) -> usize {
        self.left.iter().map(Effect::tail_samples).max().unwrap_or(0)
    }

    /// Whether any effect holds its sound, so that the instrument must go on running however long no note plays.
    pub fn is_holding(&self) -> bool {
        self.left.iter().any(Effect::is_holding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;
    use crate::constants::spec::EFFECT;
    use crate::dsp::testing::{sine, HALF_SECOND, RATE};
    use crate::effects::{bitcrush, multitap, program_eq, shelf_eq, tape};

    const SEED: u64 = 3;
    const TONE_HERTZ: f64 = 3_000.0;
    const LEVEL: f64 = 0.5;

    fn spec_of(pairs: &[(&str, Data)]) -> Data {
        Data::map_of(pairs.to_vec())
    }

    /// The analog effects, each set so that its parts or its noise are heard: a worn, hissing tape, MultiTap's
    /// Analog mode with its chip noise, Bitcrush with dither, and a Shelf EQ lifting its treble.
    fn analog_effects() -> Vec<Data> {
        let crushed_bits = 8.0;
        let lift = 12;
        let boost_turned = 0.6;
        vec![
            spec_of(&[
                (EFFECT, tape::constants::NAME.into()),
                (tape::constants::HISS, 1.0.into()),
                (tape::constants::WEAR, 1.0.into()),
            ]),
            analog_multitap(),
            spec_of(&[
                (EFFECT, bitcrush::constants::NAME.into()),
                (bitcrush::constants::BITS, crushed_bits.into()),
                (bitcrush::constants::DITHER, true.into()),
            ]),
            spec_of(&[
                (EFFECT, shelf_eq::constants::NAME.into()),
                (shelf_eq::constants::HIGH_GAIN, lift.into()),
            ]),
            spec_of(&[
                (EFFECT, program_eq::constants::NAME.into()),
                (program_eq::constants::LOW_BOOST, boost_turned.into()),
            ]),
        ]
    }

    /// A new MultiTap in its Analog mode, mixed in whole, its chip noise turned all the way up.
    fn analog_multitap() -> Data {
        Data::map_of(vec![
            (spec::MODE, Data::text(spec::ANALOG)),
            (EFFECT, Data::text(multitap::constants::NAME)),
            (spec::MIX, Data::whole(crate::FULL_PERCENT)),
            (spec::NOISE, 1.0.into()),
        ])
    }

    /// Half a second of a tone played into both sides of a chain, as each side came out.
    fn played_stereo(chain: &mut EffectChain) -> (Vec<f32>, Vec<f32>) {
        let mut left: Vec<f32> =
            (0..HALF_SECOND).map(|place| sine(TONE_HERTZ, LEVEL, place) as f32).collect();
        let mut right = left.clone();
        chain.apply_stereo(&mut left, &mut right, ChainInput::Stereo);
        (left, right)
    }

    /// Once the sound reaching an analog effect is stereo, each side plays with parts and noises of its own, so the
    /// two sides of one tone come out apart; a mono sound plays the page's parts alone, as the effect itself does.
    #[test]
    fn an_analog_effect_reached_by_stereo_plays_each_side_with_its_own_parts() {
        for effect in analog_effects() {
            let name = effect.as_map().map(|pairs| pairs[0].1.single_quoted()).unwrap_or_default();
            let mut stereo =
                EffectChain::compiled(std::slice::from_ref(&effect), ChainInput::Stereo, RATE);
            stereo.seed(SEED);
            let (left, right) = played_stereo(&mut stereo);
            let apart = left
                .iter()
                .zip(&right)
                .map(|(one, other)| (one - other).abs())
                .fold(0.0f32, f32::max);
            assert!(apart > 0.0, "{name}: both sides alike");
            let mut mono =
                EffectChain::compiled(std::slice::from_ref(&effect), ChainInput::Mono, RATE);
            mono.seed(SEED);
            let mut alone = compiled(std::slice::from_ref(&effect), RATE);
            alone[0].seed(SEED);
            let mut through_chain: Vec<f32> =
                (0..HALF_SECOND).map(|place| sine(TONE_HERTZ, LEVEL, place) as f32).collect();
            let mut through_effect = through_chain.clone();
            mono.apply_mono(&mut through_chain);
            alone[0].apply(&mut through_effect);
            assert_eq!(
                through_chain, through_effect,
                "{name}: a mono sound plays the page's parts"
            );
        }
    }

    /// How far apart an effect's two sides play a tone, in decibels, and how far their average is from the page's own
    /// sound, the tone through the effect alone.
    struct SidesApart {
        apart: f64,
        from_the_page: f64,
    }

    fn sides_apart(effect: &Data) -> SidesApart {
        let mut stereo =
            EffectChain::compiled(std::slice::from_ref(effect), ChainInput::Stereo, RATE);
        let (left, right) = played_stereo(&mut stereo);
        let mut alone = compiled(std::slice::from_ref(effect), RATE);
        let mut middle: Vec<f32> =
            (0..HALF_SECOND).map(|place| sine(TONE_HERTZ, LEVEL, place) as f32).collect();
        alone[0].apply(&mut middle);
        let level = |sound: &[f32]| crate::dsp::testing::rms(&sound[HALF_SECOND / 2..]);
        let decibels = |one: f64, other: f64| crate::dsp::testing::decibels(one / other);
        let (left, right, middle) = (level(&left), level(&right), level(&middle));
        SidesApart {
            apart: decibels(left, right).abs(),
            from_the_page: decibels((left + right) / 2.0, middle).abs(),
        }
    }

    /// The equalizers, each turned up in the treble: a Shelf EQ lifting its high shelf, a Program EQ boosting its highs.
    fn equalizers() -> Vec<Data> {
        let (lift, boost_turned) = (24, 0.6);
        vec![
            spec_of(&[
                (EFFECT, shelf_eq::constants::NAME.into()),
                (shelf_eq::constants::HIGH_GAIN, lift.into()),
            ]),
            spec_of(&[
                (EFFECT, program_eq::constants::NAME.into()),
                (program_eq::constants::HIGH_BOOST, boost_turned.into()),
            ]),
        ]
    }

    /// An equalizer's two sides differ only by a well-matched unit's tolerance: turned up in the treble, they play a
    /// tone apart, by less than half a decibel, and their average is the page's.
    #[test]
    fn an_equalizers_two_sides_differ_by_a_matched_units_tolerance() {
        let (least, most, near) = (0.001, 0.5, 0.01);
        for effect in equalizers() {
            let sides = sides_apart(&effect);
            let apart = sides.apart;
            assert!(apart > least && apart < most, "{effect:?}: {apart} dB apart");
            let from_the_page = sides.from_the_page;
            assert!(from_the_page < near, "{effect:?}: {from_the_page} dB from the page's");
        }
    }
}
