// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's or a mixer's effects in order, each faded out and in by its Bypass. A mono sound stays mono until
//! the first effect that is stereo. An edit that moves effects lets the effects it finds again ring on in their new
//! places; where it changes the order they play in, they first fade out in the old order, as if bypassed, and fade in
//! once in the new one (3597 B).

use llamatron_core::data::Data;

use super::fade::{self, BypassFade, Hearing};
use super::{compiled, Effect, EFFECT_BLOCKS};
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
    /// Each effect's fade, which both its sides' copies share.
    fades: Vec<BypassFade>,
    /// Where the sound becomes stereo in the chain's own order, if it does.
    stereo_from: Option<usize>,
    /// The order the effects play in now.
    playing: PlayingOrder,
}

/// The order a chain's effects play in, by their places in the chain, and where among them the sound becomes stereo:
/// the chain's own order, or, while a move waits, the order they stood in before it, fading out.
#[derive(Clone, Copy)]
struct PlayingOrder {
    places: [usize; EFFECT_BLOCKS],
    count: usize,
    stereo_from: Option<usize>,
    is_waiting: bool,
}

impl PlayingOrder {
    /// The chain's own order, of a count of effects.
    fn own(count: usize, stereo_from: Option<usize>) -> PlayingOrder {
        let places = std::array::from_fn(|place| place);
        PlayingOrder { places, count, stereo_from, is_waiting: false }
    }

    fn places(&self) -> &[usize] {
        &self.places[..self.count]
    }
}

impl EffectChain {
    pub fn compiled(specs: &[Data], input: ChainInput, rate: f64) -> EffectChain {
        let left = compiled(specs, rate);
        let stereo_from = match input {
            ChainInput::Stereo => Some(0),
            ChainInput::Mono => left.iter().position(Effect::is_stereo),
        };
        let fades = left.iter().map(|effect| BypassFade::new(effect.hearing(), rate)).collect();
        let playing = PlayingOrder::own(left.len(), stereo_from);
        let right = match stereo_from {
            Some(_) => compiled(specs, rate),
            None => Vec::new(),
        };
        let mut chain = EffectChain { left, right, fades, stereo_from, playing };
        for place in 0..chain.left.len() {
            if chain.has_sides(place) {
                chain.left[place].place_on(Side::Left);
                chain.right[place].place_on(Side::Right);
            }
        }
        chain
    }

    /// The chain for a sound that is multiplied by a gain after its effects, to be as loud as other instruments.
    pub fn with_gain_after(mut self, gain: f64) -> EffectChain {
        for effect in self.left.iter_mut().chain(&mut self.right) {
            effect.set_gain_after(gain);
        }
        self
    }

    /// Whether the effect at a place plays each side of the sound by a copy of its own, with that side's parts, as one
    /// that is not stereo itself does once the sound is stereo.
    fn has_sides(&self, place: usize) -> bool {
        self.stereo_from.is_some_and(|from| place >= from) && !self.left[place].is_stereo()
    }

    /// Whether any effect is heard, fading, or passes the sound by later than it came.
    pub fn has_effects(&self) -> bool {
        !self.fades.iter().all(BypassFade::is_silent)
            || self.left.iter().any(|effect| effect.delay() > 0)
    }

    pub fn is_stereo(&self) -> bool {
        self.stereo_from.is_some()
    }

    pub fn apply_mono(&mut self, buffer: &mut [f32]) {
        for &place in self.playing.places() {
            fade::play_mono(&mut self.left[place], &mut self.fades[place], buffer);
        }
        self.end_wait();
    }

    /// Shape both sides. The right is only read once the sound has become stereo.
    pub fn apply_stereo(&mut self, left: &mut [f32], right: &mut [f32], input: ChainInput) {
        let stereo_from = self.playing.stereo_from.unwrap_or(0);
        for (position, &place) in self.playing.places().iter().enumerate() {
            if position == stereo_from && input == ChainInput::Mono {
                right.copy_from_slice(left);
            }
            let (effect, fade) = (&mut self.left[place], &mut self.fades[place]);
            if position < stereo_from {
                fade::play_mono(effect, fade, left);
            } else if effect.is_stereo() {
                fade::play_stereo(effect, fade, left, right);
            } else {
                fade::play_sides((effect, &mut self.right[place]), fade, left, right);
            }
        }
        self.end_wait();
    }

    /// Once every effect playing in the order a move left has faded out, the effects play in their own order, each
    /// fading in that is not bypassed.
    fn end_wait(&mut self) {
        if !self.playing.is_waiting {
            return;
        }
        if self.playing.places().iter().all(|&place| self.fades[place].is_silent()) {
            self.playing = PlayingOrder::own(self.left.len(), self.stereo_from);
            for (fade, effect) in self.fades.iter_mut().zip(&self.left) {
                fade.turn(effect.hearing());
            }
        }
    }

    pub fn reset(&mut self) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.reset();
        }
    }

    /// Go on from the chain an edit replaces: each effect found there with the same settings, wherever it stood, takes
    /// its sound over whole; one found there that played the sides of the sound otherwise, and any other from the one
    /// in its place, goes on from its motion; and each goes on from its fade, fading toward its own Bypass. Where the
    /// effects found play in another order than they did, they first fade out in the order they played in.
    pub fn carry(&mut self, from: &mut EffectChain) {
        let found = self.found_in(from);
        for (place, old) in found.iter().enumerate().take(self.left.len()) {
            let is_free = place < from.left.len() && !found.contains(&Some(place));
            match *old {
                Some(old) if self.has_sides(place) == from.has_sides(old) => {
                    self.take_over(place, from, old);
                }
                Some(old) => self.go_on(place, from, old),
                None if is_free => self.go_on(place, from, place),
                None => {}
            }
        }
        self.wait_for_order(from, &found);
    }

    /// The place in another chain of each of its effects found there with the same settings, none for one not found.
    fn found_in(&self, from: &EffectChain) -> [Option<usize>; EFFECT_BLOCKS] {
        let mut found = [None; EFFECT_BLOCKS];
        let mut is_taken = [false; EFFECT_BLOCKS];
        for (place, effect) in self.left.iter().enumerate() {
            let same = |&old: &usize| !is_taken[old] && from.left[old].is_same_effect(effect);
            found[place] = (0..from.left.len()).find(same);
            if let Some(old) = found[place] {
                is_taken[old] = true;
            }
        }
        found
    }

    /// An effect at a place taking over the one found at a place of another chain: its sound on both sides, and its
    /// fade's level, fading toward its own Bypass.
    fn take_over(&mut self, place: usize, from: &mut EffectChain, old: usize) {
        self.left[place].take_over(&mut from.left[old]);
        if let (Some(right), Some(old_right)) = (self.right.get_mut(place), from.right.get_mut(old))
        {
            right.take_over(old_right);
        }
        self.fades[place].carry(&from.fades[old]);
    }

    /// An effect at a place going on from the motion of the one at a place of another chain, each side from its own
    /// and both from the one the sound had while it was still mono; and from its fade's level.
    fn go_on(&mut self, place: usize, from: &mut EffectChain, old: usize) {
        self.fades[place].carry(&from.fades[old]);
        let had_sides = from.has_sides(old);
        if !self.has_sides(place) {
            self.left[place].carry(&mut from.left[old]);
        } else if had_sides {
            self.left[place].carry(&mut from.left[old]);
            self.right[place].carry(&mut from.right[old]);
        } else {
            self.right[place].carry(&mut from.left[old]);
            self.left[place].carry(&mut from.left[old]);
            self.left[place].copy_lines(&self.right[place]);
        }
    }

    /// Where the effects found play in another order than another chain played them, they play in that order until
    /// they have faded out.
    fn wait_for_order(&mut self, from: &EffectChain, found: &[Option<usize>; EFFECT_BLOCKS]) {
        let mut waiting = PlayingOrder { count: 0, stereo_from: None, ..from.playing };
        let place_of = |old: usize| found.iter().position(|found| *found == Some(old));
        for (position, &old) in from.playing.places().iter().enumerate() {
            let Some(place) = place_of(old) else { continue };
            let is_stereo_here = from.playing.stereo_from.is_some_and(|from| position >= from);
            if is_stereo_here && waiting.stereo_from.is_none() {
                waiting.stereo_from = Some(waiting.count);
            }
            waiting.places[waiting.count] = place;
            waiting.count += 1;
        }
        if waiting.places().is_sorted() {
            return;
        }
        for (place, fade) in self.fades.iter_mut().enumerate() {
            if waiting.places().contains(&place) {
                fade.turn(Hearing::PassedBy);
            } else {
                fade.silence();
            }
        }
        waiting.is_waiting = true;
        self.playing = waiting;
    }

    pub fn seed(&mut self, number: u64) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.seed(number);
        }
    }

    /// Hear its plugin effects so many spans later than they are given a sound, live, from now on.
    pub fn set_plugin_reserve(&mut self, spans: usize) {
        for effect in self.left.iter_mut().chain(self.right.iter_mut()) {
            effect.set_plugin_reserve(spans);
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

    /// How long the effects not bypassed keep sounding after their input ends.
    pub fn tail_samples(&self) -> usize {
        let heard = self.left.iter().filter(|effect| effect.hearing() == Hearing::Heard);
        heard.map(Effect::tail_samples).max().unwrap_or(0)
    }

    /// Whether any effect holds its sound, so that the instrument must go on running however long no note plays.
    pub fn is_holding(&self) -> bool {
        self.left.iter().any(Effect::is_holding)
    }

    /// Whether any effect is played outside llamatron, as a plugin that has loaded is.
    pub fn has_outside_effect(&self) -> bool {
        self.left.iter().any(Effect::is_played_outside)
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

    /// Every effect put back to rest after a sound that ran away, one sample of it as large as a sample can be, plays
    /// the next sound on both sides, near as loud as one that has heard nothing else.
    #[test]
    fn every_effect_put_to_rest_after_a_runaway_sound_plays_the_next() {
        let near_decibels = 1.0;
        let silent: Vec<String> = crate::effects::REGISTRY
            .iter()
            .filter_map(|entry| {
                let effect = spec_of(&[(EFFECT, entry.name.into())]);
                let new_chain = || {
                    EffectChain::compiled(std::slice::from_ref(&effect), ChainInput::Stereo, RATE)
                };
                let mut rested = new_chain();
                rested.apply_stereo(&mut [f32::MAX], &mut [f32::MAX], ChainInput::Stereo);
                rested.reset();
                let (played, own) = (played_stereo(&mut rested), played_stereo(&mut new_chain()));
                let level = |sound: &[f32]| crate::dsp::testing::rms(sound);
                let apart = [(played.0, own.0), (played.1, own.1)].map(|(played, own)| {
                    crate::dsp::testing::decibels(level(&played) / level(&own))
                });
                let is_near = apart.iter().all(|decibels| decibels.abs() < near_decibels);
                (!is_near).then(|| format!("{}: {apart:?} dB", entry.name))
            })
            .collect();
        assert!(silent.is_empty(), "{silent:#?}");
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

    /// An equalizer of a mono sound that an edit makes stereo plays each side with that side's own parts from then on,
    /// as one that was stereo all along does.
    #[test]
    fn an_equalizer_whose_sound_an_edit_makes_stereo_plays_each_side_with_its_own_parts() {
        let settled = |side: &[f32]| crate::dsp::testing::rms(&side[HALF_SECOND / 2..]);
        let near = 1e-4;
        for effect in equalizers() {
            let chain_of =
                |input| EffectChain::compiled(std::slice::from_ref(&effect), input, RATE);
            let mut mono = chain_of(ChainInput::Mono);
            mono.apply_mono(&mut [LEVEL as f32; HALF_SECOND]);
            let mut edited = chain_of(ChainInput::Stereo);
            edited.carry(&mut mono);
            let (left, right) = played_stereo(&mut edited);
            let (own_left, own_right) = played_stereo(&mut chain_of(ChainInput::Stereo));
            for (played, own) in [(left, own_left), (right, own_right)] {
                let (played, own) = (settled(&played), settled(&own));
                assert!((played - own).abs() < near, "{effect:?}: {played}, not {own}");
            }
        }
    }

    /// A Bitcrush block, heard or bypassed.
    fn crusher(hearing: Hearing) -> Data {
        let bypass = hearing == Hearing::PassedBy;
        spec_of(&[(EFFECT, bitcrush::constants::NAME.into()), (spec::BYPASS, bypass.into())])
    }

    /// Half a second of a tone played through a chain, one side.
    fn played_mono(chain: &mut EffectChain) -> Vec<f32> {
        let mut tone: Vec<f32> =
            (0..HALF_SECOND).map(|place| sine(TONE_HERTZ, LEVEL, place) as f32).collect();
        chain.apply_mono(&mut tone);
        tone
    }

    /// An effect bypassed while it plays is still heard as its fade begins, and passed by once the fade has ended; one
    /// bypassed from the start is passed by at once.
    #[test]
    fn a_bypassed_effect_fades_out_from_where_it_was_heard() {
        let mut on = EffectChain::compiled(&[crusher(Hearing::Heard)], ChainInput::Mono, RATE);
        played_mono(&mut on);
        let passed_by = crusher(Hearing::PassedBy);
        let mut bypassed = EffectChain::compiled(&[passed_by], ChainInput::Mono, RATE);
        assert!(!bypassed.has_effects(), "bypassed from the start");
        bypassed.carry(&mut on);
        assert!(bypassed.has_effects(), "still heard as its fade begins");
        played_mono(&mut bypassed);
        assert!(!bypassed.has_effects(), "passed by once faded");
    }

    /// Effects moved into another order play on in the order they stood in until they have faded out, then in their
    /// new order; effects moved with their order kept play on at once.
    #[test]
    fn effects_moved_into_another_order_fade_out_in_the_old_order_first() {
        let (first, second) = (analog_multitap(), crusher(Hearing::Heard));
        let mut before =
            EffectChain::compiled(&[first.clone(), second.clone()], ChainInput::Mono, RATE);
        played_mono(&mut before);
        let mut swapped =
            EffectChain::compiled(&[second.clone(), first.clone()], ChainInput::Mono, RATE);
        swapped.carry(&mut before);
        assert!(swapped.playing.is_waiting, "the old order plays first");
        assert_eq!(swapped.playing.places(), [1, 0]);
        played_mono(&mut swapped);
        assert!(!swapped.playing.is_waiting, "the new order once faded");
        let gap = Data::Null;
        let mut spread = EffectChain::compiled(&[second, gap, first], ChainInput::Mono, RATE);
        spread.carry(&mut swapped);
        assert!(!spread.playing.is_waiting, "the order kept");
    }
}
