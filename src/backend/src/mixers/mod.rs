// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixers: four submixers, each the stereo sum of the instruments that play into it, and the master mixer the
//! submixers feed, each with its Character, its effects and its Volume. Nothing in them is modulated.

pub mod mixer;

use llamatron_core::data::Data;
use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
use llamatron_synthesis::values::{as_number, field, list};

use self::mixer::Mixer;
use crate::constants::spec::{FLUID_EFFECTS, FLUID_SUBMIXERS, MASTER, MIXERS};
use crate::fluid::FLUID_CHANNELS;

/// How many submixers a song has, and how many effect blocks each mixer has.
pub const SUBMIXERS: usize = 4;
pub const MIXER_EFFECT_BLOCKS: usize = 4;
/// How far a pan moves a side from the middle before that side is at full level: a balance, so that the middle leaves
/// both sides as they were.
const BALANCE_REACH: f64 = 2.0;
/// The middle of a pan.
pub const CENTER: f64 = 0.5;
/// Where FluidSynth channels' effects' seeds start, past the mixers' own.
const FLUID_SEEDS: u64 = 64;

pub struct Mixers {
    submixers: [Mixer; SUBMIXERS],
    master: Mixer,
    /// The submixer each FluidSynth channel plays into, counted from 0, and the effect blocks of the instrument it
    /// plays, which shape its two sides before they reach the submixer.
    fluid_submixers: [usize; FLUID_CHANNELS],
    fluid_effects: Vec<EffectChain>,
}

/// Where an instrument plays into the mixers: its submixer, counted from 0, its pan, from 0 left to 1 right, and its
/// volume.
#[derive(Clone, Copy)]
pub struct MixerSend {
    pub submixer: usize,
    pub pan: f64,
    pub volume: f64,
}

impl Mixers {
    /// The mixers from their spec, a map of the submixers' list and the master's spec; a missing one changes nothing.
    pub fn compiled(spec: &Data, rate: f64) -> Mixers {
        let submixers = list(spec, MIXERS);
        let fluid = list(spec, FLUID_SUBMIXERS);
        let fluid_effects = list(spec, FLUID_EFFECTS);
        Mixers {
            submixers: std::array::from_fn(|place| Mixer::compiled(submixers.get(place), rate)),
            master: Mixer::compiled(field(spec, MASTER), rate),
            fluid_submixers: std::array::from_fn(|channel| submixer_of(fluid.get(channel))),
            fluid_effects: (0..FLUID_CHANNELS)
                .map(|channel| fluid_chain(fluid_effects.get(channel), rate))
                .collect(),
        }
    }

    /// Shape a FluidSynth channel's two sides, counted from 0, through its instrument's effect blocks.
    pub fn shape_fluid(&mut self, channel: usize, left: &mut [f32], right: &mut [f32]) {
        if let Some(chain) = self.fluid_effects.get_mut(channel) {
            if chain.has_effects() {
                chain.apply_stereo(left, right, ChainInput::Stereo);
            }
        }
    }

    /// Where a FluidSynth channel, counted from 0, plays: into its submixer, in the middle, since FluidSynth pans its
    /// own channels, at full level.
    pub fn fluid_placing(&self, channel: usize) -> MixerSend {
        MixerSend {
            submixer: self.fluid_submixers.get(channel).copied().unwrap_or(0),
            pan: CENTER,
            volume: 1.0,
        }
    }

    /// Mixers that change nothing, which a song has until it says otherwise.
    pub fn plain(rate: f64) -> Mixers {
        Mixers::compiled(&Data::Null, rate)
    }

    /// Empty every sum for a chunk of frames.
    pub fn clear(&mut self, frames: usize) {
        for mixer in &mut self.submixers {
            mixer.clear(frames);
        }
    }

    /// Add an instrument's two sides into its submixer, at its volume and its pan.
    pub fn add(&mut self, sides: (&[f32], &[f32]), placing: MixerSend) {
        let place = placing.submixer.min(SUBMIXERS - 1);
        let (left, right) = balance(placing.pan);
        let volume = placing.volume as f32;
        self.submixers[place].add(sides, (volume * left, volume * right));
    }

    /// Run each submixer and sum them into the master, run it, and leave the chunk in the two channels.
    pub fn finish(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        let (left, right) = (&mut left[..frames], &mut right[..frames]);
        let Mixers { submixers, master, .. } = self;
        for (place, submixer) in submixers.iter_mut().enumerate() {
            submixer.finish(frames);
            if place == 0 {
                left.copy_from_slice(&submixer.left[..frames]);
                right.copy_from_slice(&submixer.right[..frames]);
                continue;
            }
            add_into(&submixer.left[..frames], left);
            add_into(&submixer.right[..frames], right);
        }
        master.left[..frames].copy_from_slice(left);
        master.right[..frames].copy_from_slice(right);
        master.finish(frames);
        left.copy_from_slice(&master.left[..frames]);
        right.copy_from_slice(&master.right[..frames]);
    }

    pub fn set_tempo(&mut self, tempo: f64) {
        for mixer in self.every_mut() {
            mixer.set_tempo(tempo);
        }
        for chain in &mut self.fluid_effects {
            chain.set_tempo(tempo);
        }
    }

    /// Seed what wanders in each mixer's effects, each mixer by its own place.
    pub fn seed(&mut self) {
        for (place, mixer) in self.every_mut().enumerate() {
            mixer.seed(place as u64);
        }
        for (channel, chain) in self.fluid_effects.iter_mut().enumerate() {
            chain.seed(FLUID_SEEDS + channel as u64);
        }
    }

    fn every_mut(&mut self) -> impl Iterator<Item = &mut Mixer> {
        self.submixers.iter_mut().chain(std::iter::once(&mut self.master))
    }
}

/// Each side's level for a pan: the middle leaves both at full level, and moving to one side turns the other down.
fn balance(pan: f64) -> (f32, f32) {
    let pan = pan.clamp(0.0, 1.0);
    let left = ((1.0 - pan) * BALANCE_REACH).min(1.0);
    let right = (pan * BALANCE_REACH).min(1.0);
    (left as f32, right as f32)
}

/// A FluidSynth channel's effect blocks, from its instrument's list of them; none where the spec gives none.
fn fluid_chain(blocks: Option<&Data>, rate: f64) -> EffectChain {
    let specs = blocks.and_then(Data::as_list).unwrap_or(&[]);
    EffectChain::compiled(specs, ChainInput::Stereo, rate)
}

/// A submixer counted from 0, from its number counted from 1; the first for none, and the last past the last.
pub(crate) fn submixer_of(number: Option<&Data>) -> usize {
    let counted_from_one = number.and_then(as_number).unwrap_or(1.0) as usize;
    counted_from_one.clamp(1, SUBMIXERS) - 1
}

fn add_into(from: &[f32], into: &mut [f32]) {
    for (sample, added) in into.iter_mut().zip(from) {
        *sample += added;
    }
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::constants::spec;
    use llamatron_synthesis::constants::spec::VOLUME;
    use llamatron_synthesis::dsp::testing::{rms, sine, RATE, TENTH_SECOND};

    use super::*;

    const NOTE: f64 = 220.0;
    const LEVEL: f64 = 0.5;
    /// How near two levels count as the same, beyond single-precision rounding.
    const EXACT: f64 = 1e-5;
    const MIDDLE: MixerSend = MixerSend { submixer: 0, pan: CENTER, volume: 1.0 };

    fn tone() -> Vec<f32> {
        (0..TENTH_SECOND).map(|place| sine(NOTE, LEVEL, place) as f32).collect()
    }

    /// The mix of one tone added at a placing, through mixers of a spec.
    fn mixed(spec: &Data, placings: &[MixerSend]) -> (Vec<f32>, Vec<f32>) {
        let mut mixers = Mixers::compiled(spec, RATE);
        let played = tone();
        mixers.clear(TENTH_SECOND);
        for placing in placings {
            mixers.add((&played, &played), *placing);
        }
        let (mut left, mut right) = (vec![0.0; TENTH_SECOND], vec![0.0; TENTH_SECOND]);
        mixers.finish(&mut left, &mut right);
        (left, right)
    }

    fn map(pairs: Vec<(&str, Data)>) -> Data {
        Data::Map(pairs.into_iter().map(|(key, value)| (key.into(), value)).collect())
    }

    #[test]
    fn plain_mixers_pass_an_instrument_in_the_middle_untouched() {
        let (left, right) = mixed(&Data::Null, &[MIDDLE]);
        assert_eq!(left, tone());
        assert_eq!(right, tone());
    }

    #[test]
    fn pan_turns_the_far_side_down_and_leaves_the_near_side_whole() {
        let hard_left = MixerSend { pan: 0.0, ..MIDDLE };
        let (left, right) = mixed(&Data::Null, &[hard_left]);
        assert_eq!(left, tone());
        assert_eq!(rms(&right), 0.0);
        let (three_quarters, half) = (0.75, 0.5);
        let leaning = MixerSend { pan: three_quarters, ..MIDDLE };
        let (left, right) = mixed(&Data::Null, &[leaning]);
        assert!((rms(&left) / rms(&right) - half).abs() < EXACT);
    }

    #[test]
    fn every_submixer_reaches_the_master_at_its_volume() {
        let quiet = 0.25;
        let submixers = (0..SUBMIXERS)
            .map(|place| {
                let volume = if place == 1 { quiet } else { 1.0 };
                map(vec![(VOLUME, volume.into())])
            })
            .collect();
        let spec = map(vec![(MIXERS, Data::List(submixers))]);
        let second = MixerSend { submixer: 1, ..MIDDLE };
        let (left, _) = mixed(&spec, &[second]);
        let expected = rms(&tone()) * quiet;
        assert!((rms(&left) - expected).abs() < EXACT, "{}", rms(&left));
        let third = MixerSend { submixer: SUBMIXERS - 1, ..MIDDLE };
        let (both, _) = mixed(&spec, &[MIDDLE, third]);
        let (one, _) = mixed(&spec, &[MIDDLE]);
        assert!((rms(&both) - rms(&one) - rms(&one)).abs() < EXACT);
    }

    #[test]
    fn a_mixers_character_and_effects_change_its_sound_and_the_master_runs_last() {
        let full_percent = 100;
        let full_drive = Data::whole(full_percent);
        let curve =
            map(vec![(spec::EFFECT, spec::DRIVE_EFFECT.into()), (spec::AMOUNT, full_drive)]);
        let with_effect = map(vec![(spec::EFFECTS, Data::List(vec![curve]))]);
        let on_master = map(vec![(MASTER, with_effect)]);
        let (left, _) = mixed(&on_master, &[MIDDLE]);
        assert_ne!(left, tone());
        let transistor =
            map(vec![(spec::CHARACTER, map(vec![(spec::TYPE, spec::TRANSISTOR.into())]))]);
        let on_first = map(vec![(MIXERS, Data::List(vec![transistor]))]);
        let (left, _) = mixed(&on_first, &[MIDDLE]);
        assert_ne!(left, tone());
        let silent = map(vec![(VOLUME, 0.0.into())]);
        let master_shut = map(vec![(MASTER, silent)]);
        let (left, _) = mixed(&master_shut, &[MIDDLE]);
        assert_eq!(rms(&left), 0.0);
    }

    /// A FluidSynth channel plays into the submixer the tracker sent for it, and a channel sent none into the first,
    /// in the middle at full level, since FluidSynth pans its own channels.
    #[test]
    fn a_fluidsynth_channel_plays_into_the_submixer_sent_for_it() {
        let (sent_channel, sent_submixer) = (4, 3);
        let mut by_channel = vec![Data::from(1); FLUID_CHANNELS];
        by_channel[sent_channel] = Data::from(sent_submixer);
        let spec = map(vec![(FLUID_SUBMIXERS, Data::List(by_channel))]);
        let mixers = Mixers::compiled(&spec, RATE);
        let placing = mixers.fluid_placing(sent_channel);
        assert_eq!(placing.submixer, sent_submixer as usize - 1);
        assert_eq!(placing.pan, CENTER);
        let unsent = Mixers::plain(RATE).fluid_placing(sent_channel);
        assert_eq!(unsent.submixer, 0);
    }

    /// A FluidSynth channel plays through the effect blocks the tracker sent for its instrument, and a channel sent
    /// none plays untouched.
    #[test]
    fn a_fluidsynth_channel_plays_through_its_instruments_effects() {
        let (shaped_channel, plain_channel) = (2, 5);
        let darkest = -12;
        let tilt = map(vec![
            (spec::EFFECT, Data::from(llamatron_synthesis::effects::tilt_eq::constants::NAME)),
            (llamatron_synthesis::effects::tilt_eq::constants::TILT, Data::from(darkest)),
        ]);
        let mut by_channel = vec![Data::List(Vec::new()); FLUID_CHANNELS];
        by_channel[shaped_channel] = Data::List(vec![tilt]);
        let spec = map(vec![(FLUID_EFFECTS, Data::List(by_channel))]);
        let mut mixers = Mixers::compiled(&spec, RATE);
        let shaped_by = |mixers: &mut Mixers, channel: usize| {
            let (mut left, mut right) = (tone(), tone());
            mixers.shape_fluid(channel, &mut left, &mut right);
            (rms(&left), rms(&tone()))
        };
        let (shaped, before) = shaped_by(&mut mixers, shaped_channel);
        assert!((shaped - before).abs() > EXACT, "the shaped channel is changed");
        let (plain, before) = shaped_by(&mut mixers, plain_channel);
        assert_eq!(plain, before, "a channel with no effects plays untouched");
    }
}
