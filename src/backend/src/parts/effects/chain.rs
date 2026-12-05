// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's effects in order. A mono sound stays mono until the first effect that is stereo.

use rmpv::Value;

use super::{compiled, Effect};
use crate::instrument::clip_scale::ClipScale;
use crate::parts::effects::knobs::KnobMoves;
use crate::parts::effects::sides::Side;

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
    pub fn compiled(specs: &[Value], input: ChainInput, rate: f64) -> EffectChain {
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
        EffectChain {
            left,
            right,
            stereo_from,
        }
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
    pub fn carry(&mut self, from: &EffectChain) {
        for (effect, old) in self.left.iter_mut().zip(&from.left) {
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

    /// Follow its instrument's notes and clip's scale, as an instrument's chain does; a mixer's hears neither.
    pub fn hear_notes(mut self) -> EffectChain {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.hear_notes();
        }
        self
    }

    pub fn note_on(&mut self, pitch: i64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.note_on(pitch);
        }
    }

    pub fn note_off(&mut self, pitch: i64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.note_off(pitch);
        }
    }

    pub fn notes_off(&mut self) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.notes_off();
        }
    }

    pub fn set_scale(&mut self, scale: ClipScale) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.set_scale(scale);
        }
    }

    /// Move each block's knobs, by its place.
    pub fn move_knobs(&mut self, moves: &KnobMoves) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.move_knobs(moves);
        }
    }

    /// How long the effects keep sounding after their input ends.
    pub fn tail_samples(&self) -> usize {
        self.left
            .iter()
            .map(Effect::tail_samples)
            .max()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_names::spec;

    use super::*;
    use crate::dsp::testing::{sine, HALF_SECOND, RATE};
    use crate::parts::effects::{bitcrush, multitap, new_effect_spec, program_eq, shelf_eq, tape};

    const SEED: u64 = 3;
    const TONE_HERTZ: f64 = 3_000.0;
    const LEVEL: f64 = 0.5;

    fn spec_of(pairs: &[(&str, Value)]) -> Value {
        Value::Map(
            pairs
                .iter()
                .map(|(key, value)| (Value::from(*key), value.clone()))
                .collect(),
        )
    }

    /// The analog effects, each set so that its parts or its noise are heard: a worn, hissing tape, MultiTap's
    /// Analog mode with its chip noise, Bitcrush with dither, and a Shelf EQ lifting its treble.
    fn analog_effects() -> Vec<Value> {
        let crushed_bits = 8.0;
        let lift = 12;
        let boost_turned = 0.6;
        vec![
            spec_of(&[
                (spec::EFFECT, tape::names::NAME.into()),
                (tape::names::HISS, 1.0.into()),
                (tape::names::WEAR, 1.0.into()),
            ]),
            analog_multitap(),
            spec_of(&[
                (spec::EFFECT, bitcrush::names::NAME.into()),
                (bitcrush::names::BITS, crushed_bits.into()),
                (bitcrush::names::DITHER, true.into()),
            ]),
            spec_of(&[
                (spec::EFFECT, shelf_eq::names::NAME.into()),
                (shelf_eq::names::HIGH_GAIN, lift.into()),
            ]),
            spec_of(&[
                (spec::EFFECT, program_eq::names::NAME.into()),
                (program_eq::names::LOW_BOOST, boost_turned.into()),
            ]),
        ]
    }

    /// A new MultiTap in its Analog mode, its chip noise turned all the way up.
    fn analog_multitap() -> Value {
        let new = new_effect_spec(&multitap::MULTITAP, spec::MODE, spec::ANALOG);
        let mut pairs = new.as_map().cloned().unwrap_or_default();
        pairs.push((spec::EFFECT.into(), multitap::names::NAME.into()));
        pairs.push((spec::NOISE.into(), 1.0.into()));
        Value::Map(pairs)
    }

    /// Half a second of a tone played into both sides of a chain, as each side came out.
    fn played_stereo(chain: &mut EffectChain) -> (Vec<f32>, Vec<f32>) {
        let mut left: Vec<f32> = (0..HALF_SECOND)
            .map(|place| sine(TONE_HERTZ, LEVEL, place) as f32)
            .collect();
        let mut right = left.clone();
        chain.apply_stereo(&mut left, &mut right, ChainInput::Stereo);
        (left, right)
    }

    /// Once the sound reaching an analog effect is stereo, each side plays with parts and noises of its own, so the
    /// two sides of one tone come out apart; a mono sound plays the page's parts alone, as the effect itself does.
    #[test]
    fn an_analog_effect_reached_by_stereo_plays_each_side_with_its_own_parts() {
        for effect in analog_effects() {
            let name = effect
                .as_map()
                .map(|pairs| pairs[0].1.to_string())
                .unwrap_or_default();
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
            let mut through_chain: Vec<f32> = (0..HALF_SECOND)
                .map(|place| sine(TONE_HERTZ, LEVEL, place) as f32)
                .collect();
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

    fn sides_apart(effect: &Value) -> SidesApart {
        let mut stereo =
            EffectChain::compiled(std::slice::from_ref(effect), ChainInput::Stereo, RATE);
        let (left, right) = played_stereo(&mut stereo);
        let mut alone = compiled(std::slice::from_ref(effect), RATE);
        let mut middle: Vec<f32> = (0..HALF_SECOND)
            .map(|place| sine(TONE_HERTZ, LEVEL, place) as f32)
            .collect();
        alone[0].apply(&mut middle);
        let level = |sound: &[f32]| crate::dsp::testing::rms(&sound[HALF_SECOND / 2..]);
        let decibels = |one: f64, other: f64| crate::dsp::testing::decibels(one / other);
        let (left, right, middle) = (level(&left), level(&right), level(&middle));
        SidesApart {
            apart: decibels(left, right).abs(),
            from_the_page: decibels((left + right) / 2.0, middle).abs(),
        }
    }

    /// A Shelf EQ's two sides differ only by a well-matched unit's tolerance: their lifts at a tone in the treble are
    /// apart, by less than half a decibel, and their average is the page's.
    #[test]
    fn a_shelf_eqs_two_sides_differ_by_a_matched_units_tolerance() {
        let lift = 24;
        let effect = spec_of(&[
            (spec::EFFECT, shelf_eq::names::NAME.into()),
            (shelf_eq::names::HIGH_GAIN, lift.into()),
        ]);
        let sides = sides_apart(&effect);
        let (least, most) = (0.001, 0.5);
        let apart = sides.apart;
        assert!(apart > least && apart < most, "{apart} dB apart");
        let near = 0.01;
        assert!(
            sides.from_the_page < near,
            "{} dB from the page's",
            sides.from_the_page
        );
    }

    /// A Program EQ's two sides differ only by a well-matched unit's tolerance: with its high boost turned up, they
    /// play a tone apart, by less than half a decibel, and their average is the page's.
    #[test]
    fn a_program_eqs_two_sides_differ_by_a_matched_units_tolerance() {
        let boost_turned = 0.6;
        let effect = spec_of(&[
            (spec::EFFECT, program_eq::names::NAME.into()),
            (program_eq::names::HIGH_BOOST, boost_turned.into()),
        ]);
        let sides = sides_apart(&effect);
        let (least, most) = (0.001, 0.5);
        let apart = sides.apart;
        assert!(apart > least && apart < most, "{apart} dB apart");
        let near = 0.01;
        assert!(
            sides.from_the_page < near,
            "{} dB from the page's",
            sides.from_the_page
        );
    }
}
