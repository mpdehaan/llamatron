// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixers: four submixers, each the stereo sum of the instruments that play into it, and the master mixer the
//! submixers feed, each with its Character, its effects and its Volume. Nothing in them is modulated.

pub(crate) mod level;
pub(crate) mod mixer;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
use llamatron_synthesis::mixers::{MixerPlace, SUBMIXERS};
use llamatron_synthesis::song_mixers::SongMixers;

use self::level::SoundLevel;
use self::mixer::Mixer;
use crate::engine::plugin_slot::MOST_PLUGINS;
use crate::fluid::FLUID_CHANNELS;
use crate::input::MOST_INPUTS;

/// How far a pan moves a side from the middle before that side is at full level: a balance, so that the middle leaves
/// both sides as they were.
const BALANCE_REACH: f64 = 2.0;
/// Where the outside sounds' effects' seeds start, past the mixers' own.
const OUTSIDE_SEEDS: u64 = 64;
/// How many outside sounds the mixers take: every FluidSynth channel, every plugin's slot, then every sound input's.
pub const OUTSIDE_SOUNDS: usize = FLUID_CHANNELS + MOST_PLUGINS + MOST_INPUTS;

/// A sound made outside llamatron's own synths, which plays into its submixer through its instrument's effect blocks:
/// a FluidSynth channel, a plugin's slot or a sound input's, each counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutsideSound {
    FluidChannel(usize),
    Plugin(usize),
    Input(usize),
}

impl OutsideSound {
    /// Its place among the outside sounds, the FluidSynth channels first; the lists playback sends are in this order.
    pub fn index(self) -> usize {
        match self {
            OutsideSound::FluidChannel(channel) => channel,
            OutsideSound::Plugin(slot) => FLUID_CHANNELS + slot,
            OutsideSound::Input(slot) => FLUID_CHANNELS + MOST_PLUGINS + slot,
        }
    }
}

pub struct Mixers {
    submixers: [Mixer; SUBMIXERS],
    master: Mixer,
    /// The submixer each outside sound plays into, counted from 0, the effect blocks of the instrument it plays, which
    /// shape its two sides before they reach the submixer, and the level its instrument's Volume turns it to after
    /// them, by its index.
    outside_submixers: [usize; OUTSIDE_SOUNDS],
    outside_effects: Vec<EffectChain>,
    outside_levels: Vec<SoundLevel>,
    /// The seed of the play they were put in place for.
    play: PlaySeed,
}

/// Where an instrument plays into the mixers: its submixer, counted from 0, its pan, from 0 left to 1 right, and its
/// volume.
#[derive(Clone, Copy)]
pub struct MixerSend {
    pub submixer: usize,
    pub pan: f64,
    pub volume: f64,
}

/// An instrument's level on each side, by its volume and its pan.
pub(crate) struct SideLevels {
    left: SoundLevel,
    right: SoundLevel,
}

impl SideLevels {
    /// The levels of an instrument where it plays into the mixers, at a sample rate.
    pub(crate) fn new(placing: &MixerSend, rate: f64) -> SideLevels {
        let (left, right) = balance(placing.pan);
        let volume = placing.volume as f32;
        SideLevels {
            left: SoundLevel::new(volume * left, rate),
            right: SoundLevel::new(volume * right, rate),
        }
    }

    /// Go on from the levels of the instrument an edit replaces, heading to its own.
    pub(crate) fn carry(&mut self, from: &SideLevels) {
        self.left.carry(&from.left);
        self.right.carry(&from.right);
    }

    /// Head to silence on both sides.
    pub(crate) fn turn_off(&mut self) {
        self.left.aim(0.0);
        self.right.aim(0.0);
    }

    /// The level of the left side and of the right as they are now.
    pub(crate) fn current(&self) -> (f32, f32) {
        (self.left.current(), self.right.current())
    }

    /// Take the instrument to have been silent through a block, so that new levels are taken at once.
    pub(crate) fn rest(&mut self) {
        self.left.rest();
        self.right.rest();
    }
}

impl Mixers {
    /// The mixers a song's mixers' data holds (`SongMixers`); a mixer it leaves out changes nothing.
    pub(crate) fn compiled(spec: &Data, rate: f64) -> Mixers {
        let mixers = SongMixers::from_data(spec);
        let mixer = |place: MixerPlace| Mixer::compiled(&mixers.mixer(place), rate);
        let outside_chain = |index: usize| {
            EffectChain::compiled(&mixers.outside_effects(index), ChainInput::Stereo, rate)
        };
        let outside_level =
            |index: usize| SoundLevel::new(mixers.outside_level(index) as f32, rate);
        Mixers {
            submixers: std::array::from_fn(|place| mixer(MixerPlace::Submixer(place))),
            master: mixer(MixerPlace::Master),
            outside_submixers: std::array::from_fn(|index| mixers.outside_submixer(index)),
            outside_effects: (0..OUTSIDE_SOUNDS).map(outside_chain).collect(),
            outside_levels: (0..OUTSIDE_SOUNDS).map(outside_level).collect(),
            play: PlaySeed::default(),
        }
    }

    /// Shape an outside sound's two sides through its instrument's effect blocks, then turn them to its Volume.
    pub(crate) fn shape_outside(
        &mut self,
        sound: OutsideSound,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        if let Some(chain) = self.outside_effects.get_mut(sound.index()) {
            if chain.has_effects() {
                chain.apply_stereo(left, right, ChainInput::Stereo);
            }
        }
        if let Some(level) = self.outside_levels.get_mut(sound.index()) {
            level.turn(left, Some(right));
        }
    }

    /// Add an outside sound's two sides into its submixer as they are, since their pan is set where they are made, and
    /// shaping set its level.
    pub(crate) fn add_outside(&mut self, sound: OutsideSound, sides: (&[f32], &[f32])) {
        let place = self.outside_submixers.get(sound.index()).copied().unwrap_or_default();
        let submixer = &mut self.submixers[place.min(SUBMIXERS - 1)];
        add_into(sides.0, &mut submixer.left);
        add_into(sides.1, &mut submixer.right);
    }

    /// Mixers that change nothing, which a song has until it says otherwise.
    pub(crate) fn plain(rate: f64) -> Mixers {
        Mixers::compiled(&Data::Null, rate)
    }

    /// Empty every sum for a chunk of frames.
    pub(crate) fn clear(&mut self, frames: usize) {
        for mixer in &mut self.submixers {
            mixer.clear(frames);
        }
    }

    /// Add an instrument's two sides into its submixer, counted from 0, each turned to its level.
    pub(crate) fn add(
        &mut self,
        sides: (&[f32], &[f32]),
        submixer: usize,
        levels: &mut SideLevels,
    ) {
        let submixer = &mut self.submixers[submixer.min(SUBMIXERS - 1)];
        levels.left.add_turned(sides.0, &mut submixer.left);
        levels.right.add_turned(sides.1, &mut submixer.right);
    }

    /// Run each submixer and sum them into the master, run it, and leave the chunk in the two channels.
    pub(crate) fn finish(&mut self, left: &mut [f32], right: &mut [f32]) {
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

    /// The two sides of what a mixer sent out in the chunk last finished, after its Character, its effects and its Volume.
    pub(crate) fn sides(&self, place: MixerPlace, frames: usize) -> (&[f32], &[f32]) {
        let mixer = match place {
            MixerPlace::Submixer(index) => &self.submixers[index.min(SUBMIXERS - 1)],
            MixerPlace::Master => &self.master,
        };
        (&mixer.left[..frames], &mixer.right[..frames])
    }

    /// Hear the plugin effects so many spans later than they are given a sound, live, from now on.
    pub(crate) fn set_plugin_reserve(&mut self, spans: usize) {
        for mixer in self.every_mut() {
            mixer.set_plugin_reserve(spans);
        }
        for chain in &mut self.outside_effects {
            chain.set_plugin_reserve(spans);
        }
    }

    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        for mixer in self.every_mut() {
            mixer.set_tempo(tempo);
        }
        for chain in &mut self.outside_effects {
            chain.set_tempo(tempo);
        }
    }

    /// Seed what wanders in each mixer's effects, each mixer by its own place and the play's seed.
    pub(crate) fn seed(&mut self, play: PlaySeed) {
        self.play = play;
        for (place, mixer) in self.every_mut().enumerate() {
            mixer.seed(play.mixed(place as u64));
        }
        for (index, chain) in self.outside_effects.iter_mut().enumerate() {
            chain.seed(play.mixed(OUTSIDE_SEEDS + index as u64));
        }
    }

    /// Go on from the sound of the mixers these replace, each mixer and each outside sound from its own; and, where
    /// an edit replaces them in the middle of a play, from their Volumes, which a new play starts at at once.
    pub(crate) fn carry(&mut self, from: &mut Mixers) {
        let is_one_play = self.play == from.play;
        for (mixer, old) in self.every_mut().zip(from.every_mut()) {
            mixer.carry_sound(old);
            if is_one_play {
                mixer.carry_volume(old);
            }
        }
        for (chain, old) in self.outside_effects.iter_mut().zip(&mut from.outside_effects) {
            chain.carry(old);
        }
        if is_one_play {
            for (level, old) in self.outside_levels.iter_mut().zip(&from.outside_levels) {
                level.carry(old);
            }
        }
    }

    fn every_mut(&mut self) -> impl Iterator<Item = &mut Mixer> {
        self.submixers.iter_mut().chain(std::iter::once(&mut self.master))
    }
}

/// Each side's level for a pan: the middle leaves both at full level, and moving to one side turns the other down.
pub(crate) fn balance(pan: f64) -> (f32, f32) {
    let pan = pan.clamp(0.0, 1.0);
    let left = ((1.0 - pan) * BALANCE_REACH).min(1.0);
    let right = (pan * BALANCE_REACH).min(1.0);
    (left as f32, right as f32)
}

fn add_into(from: &[f32], into: &mut [f32]) {
    for (sample, added) in into.iter_mut().zip(from) {
        *sample += added;
    }
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::constants::spec;
    use llamatron_synthesis::constants::spec::{
        MASTER, MIXERS, OUTSIDE_EFFECTS, OUTSIDE_SUBMIXERS, OUTSIDE_VOLUMES, VOLUME,
    };
    use llamatron_synthesis::dsp::testing::{rms, sine, RATE, TENTH_SECOND};
    use llamatron_synthesis::synth::sound::settings::FULL_VOLUME;

    use super::*;

    const NOTE: f64 = 220.0;
    const LEVEL: f64 = 0.5;
    /// How near two levels count as the same, beyond single-precision rounding.
    const EXACT: f64 = 1e-5;
    const MIDDLE: MixerSend = MixerSend { submixer: 0, pan: 0.5, volume: 1.0 };

    fn tone() -> Vec<f32> {
        (0..TENTH_SECOND).map(|place| sine(NOTE, LEVEL, place) as f32).collect()
    }

    /// The mix of one tone added at a placing, through mixers of a spec.
    fn mixed(spec: &Data, placings: &[MixerSend]) -> (Vec<f32>, Vec<f32>) {
        let mut mixers = Mixers::compiled(spec, RATE);
        let played = tone();
        mixers.clear(TENTH_SECOND);
        for placing in placings {
            let mut levels = SideLevels::new(placing, RATE);
            mixers.add((&played, &played), placing.submixer, &mut levels);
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
        let (quiet, full) = (25, 100);
        let submixers = (0..SUBMIXERS)
            .map(|place| {
                let volume = if place == 1 { quiet } else { full };
                map(vec![(VOLUME, Data::whole(volume))])
            })
            .collect();
        let spec = map(vec![(MIXERS, Data::List(submixers))]);
        let second = MixerSend { submixer: 1, ..MIDDLE };
        let (left, _) = mixed(&spec, &[second]);
        let expected = rms(&tone()) * quiet as f64 / full as f64;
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
        let silent = map(vec![(VOLUME, Data::whole(0))]);
        let master_shut = map(vec![(MASTER, silent)]);
        let (left, _) = mixed(&master_shut, &[MIDDLE]);
        assert_eq!(rms(&left), 0.0);
    }

    /// A FluidSynth channel and a plugin, each an outside sound, as the tests send them.
    const SENT_SOUNDS: [OutsideSound; 2] = [OutsideSound::FluidChannel(4), OutsideSound::Plugin(2)];

    /// An outside sound plays as it is into the submixer playback sent for it, and one sent none into the first: a
    /// FluidSynth channel and a plugin alike.
    #[test]
    fn an_outside_sound_plays_into_the_submixer_sent_for_it() {
        let sent_submixer = 3;
        for sent_sound in SENT_SOUNDS {
            let mut by_index = vec![Data::from(1); OUTSIDE_SOUNDS];
            by_index[sent_sound.index()] = Data::from(sent_submixer);
            let spec = map(vec![(OUTSIDE_SUBMIXERS, Data::List(by_index))]);
            let submixer_heard = |mut mixers: Mixers| {
                mixers.clear(TENTH_SECOND);
                mixers.add_outside(sent_sound, (&tone(), &tone()));
                let has_it = |mixer: &Mixer| {
                    mixer.left[..TENTH_SECOND] == tone() && mixer.right[..TENTH_SECOND] == tone()
                };
                mixers.submixers.iter().position(has_it)
            };
            let sent = submixer_heard(Mixers::compiled(&spec, RATE));
            assert_eq!(sent, Some(sent_submixer as usize - 1), "{sent_sound:?}");
            assert_eq!(submixer_heard(Mixers::plain(RATE)), Some(0), "{sent_sound:?}");
        }
    }

    /// An outside sound plays through the effect blocks playback sent for its instrument, and one sent none plays
    /// untouched: a FluidSynth channel and a plugin alike.
    #[test]
    fn an_outside_sound_plays_through_its_instruments_effects() {
        let plain_channel = 5;
        let plain_sound = OutsideSound::FluidChannel(plain_channel);
        let darkest = -12;
        let tilt = map(vec![
            (spec::EFFECT, Data::from(llamatron_synthesis::effects::tilt_eq::constants::NAME)),
            (llamatron_synthesis::effects::tilt_eq::constants::TILT, Data::from(darkest)),
        ]);
        let mut by_index = vec![Data::List(Vec::new()); OUTSIDE_SOUNDS];
        for shaped_sound in SENT_SOUNDS {
            by_index[shaped_sound.index()] = Data::List(vec![tilt.clone()]);
        }
        let spec = map(vec![(OUTSIDE_EFFECTS, Data::List(by_index))]);
        let mut mixers = Mixers::compiled(&spec, RATE);
        let shaped_by = |mixers: &mut Mixers, sound: OutsideSound| {
            let (mut left, mut right) = (tone(), tone());
            mixers.shape_outside(sound, &mut left, &mut right);
            (rms(&left), rms(&tone()))
        };
        for shaped_sound in SENT_SOUNDS {
            let (shaped, before) = shaped_by(&mut mixers, shaped_sound);
            assert!((shaped - before).abs() > EXACT, "{shaped_sound:?} is changed");
        }
        let (plain, before) = shaped_by(&mut mixers, plain_sound);
        assert_eq!(plain, before, "a sound with no effects plays untouched");
    }

    /// An outside sound plays at the Volume playback sent for its instrument, as a share of its full level, and one
    /// sent none at its full level: a FluidSynth channel and a plugin alike.
    #[test]
    fn an_outside_sound_plays_at_its_instruments_volume() {
        let (half, full) = (FULL_VOLUME / 2, FULL_VOLUME);
        let mut by_index = vec![Data::from(full); OUTSIDE_SOUNDS];
        for turned in SENT_SOUNDS {
            by_index[turned.index()] = Data::from(half);
        }
        let spec = map(vec![(OUTSIDE_VOLUMES, Data::List(by_index))]);
        let level_of = |mut mixers: Mixers, sound: OutsideSound| {
            let (mut left, mut right) = (tone(), tone());
            mixers.shape_outside(sound, &mut left, &mut right);
            (rms(&left) / rms(&tone()), rms(&right) / rms(&tone()))
        };
        let wanted = half as f64 / full as f64;
        for turned in SENT_SOUNDS {
            let (left, right) = level_of(Mixers::compiled(&spec, RATE), turned);
            assert!((left - wanted).abs() < EXACT && (right - wanted).abs() < EXACT, "{turned:?}");
            assert_eq!(level_of(Mixers::plain(RATE), turned), (1.0, 1.0), "{turned:?} sent none");
        }
    }
}
