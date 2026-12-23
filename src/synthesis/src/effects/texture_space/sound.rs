// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Texture Space (../llamatron_designs/notes/synthesis/EFFECTS_RESEARCH.md, 7.10): the sound cut below 20 Hz and fed in
//! through a gain that Kill and Hold close; a pre-delay, read once on the decay side or by a row of rising taps on the
//! swell side; four rotating all-passes a side; the turning network of sixteen lines; and the Low and High levels after
//! it, outside every loop.

use llamatron_core::editing::described::HasSettings;

use super::settings::{ShimmerInterval, TextureSpaceEffect};
use super::{
    DAMPING, HIGH, HOLD, INTERVAL, KILL, LOW, MILLISECONDS_A_SECOND, MOTION, PACE, PRE_DELAY,
    SHIMMER, SIZE, SYNC,
};
use crate::dsp::delay_line::{DelayLine, ReadPoint};
use crate::dsp::edited_filter::EditedFilter;
use crate::dsp::first_order_shelf::{FirstOrderShelf, ShelfCorners};
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::{EditShare, Smoother, SETTLED};
use crate::dsp::turning_network::{NetworkTuning, RotatingAllpass, TurningNetwork, FULL_SIZE};
use crate::dsp::{
    decibel_gain, Biquad, Random, BUTTERWORTH_Q, FIRST_TEMPO, GOLDEN_GAMMA, HALF, OCTAVE, PERCENT,
    SECONDS_A_MINUTE,
};
use crate::effects::knobs::{Knob, KNOB_COUNT};
use crate::effects::pictures::{tail_picture, TailBounds};
use crate::pictures::{Picture, PictureInputs};

const SIDES: usize = 2;
/// Below this the sound is cut before it enters, so that nothing steady can enter a loop that may never forget.
const INPUT_CUT_HERTZ: f64 = 20.0;
/// How long the feed takes to close and open, in seconds.
const FEED_SECONDS: f64 = 0.02;
/// The input diffusers' lengths at full size, in seconds, a side each, and their coefficients.
const DIFFUSERS: usize = 4;
const DIFFUSER_SECONDS: [[f64; DIFFUSERS]; SIDES] =
    [[0.004_77, 0.003_59, 0.012_73, 0.009_30], [0.004_43, 0.003_83, 0.013_37, 0.008_91]];
const DIFFUSER_COEFFICIENTS: [f64; DIFFUSERS] = [0.7, 0.7, 0.62, 0.62];
/// The swell's taps a side, the decibels it rises over its time, and the network's own short decay behind it, in
/// seconds; the middle's taps drawn into a cluster this long.
const TAPS: usize = 24;
const SWELL_RISE_DECIBELS: f64 = 36.0;
const SWELL_DECAY_SECONDS: f64 = 0.6;
const MIDDLE_SWELL_SECONDS: f64 = 0.06;
/// The longest a free swell and a synced one may last, in seconds: a synced one's division at a slow tempo is held to
/// it.
const MOST_FREE_SWELL_SECONDS: f64 = 4.0;
const MOST_SYNCED_SWELL_SECONDS: f64 = 8.0;
/// How long the network takes to answer at full size, in seconds, by which the taps are drawn earlier so that the
/// swell peaks where it is set; it grows with Size.
const ONSET_SECONDS: f64 = 0.12;
/// The sixteenths in a quarter note, by which a synced swell's sixteenths of a whole note become beats.
const SIXTEENTHS_A_QUARTER: f64 = 4.0;
/// The Low and High levels' corners.
const LOW_HERTZ: f64 = 350.0;
const HIGH_HERTZ: f64 = 2000.0;
/// How much sooner the highs die at full Damping: their decay this share of the middle's.
const MOST_DAMPING: f64 = 0.9;
/// The shimmer's grains and the low-pass that darkens each pass.
const GRAIN_SECONDS: f64 = 0.12;
const SHIMMER_TONE_HERTZ: f64 = 6000.0;
/// A fifth up as a ratio, by equal temperament.
const FIFTH_SEMITONES: f64 = 7.0;
const SEMITONES_AN_OCTAVE: f64 = 12.0;
/// How far under the loudest the tail falls before it counts as gone, against the 60 dB a decay is measured by.
const GONE_DECIBELS: f64 = 100.0;
const DECAY_DECIBELS: f64 = 60.0;
/// What the network's sound is turned by, so that it plays short plucked notes at the reverbs' one level.
const LEVEL: f64 = 0.196;
/// Where a toggle the Mod Matrix moves counts as on: past half its turn.
const TOGGLE_ON: f64 = HALF;
/// What separates the two sides' swell draws.
const SWELL_SEEDS: u64 = 0x5EED_5E11;

/// The time a swell takes to peak: free in seconds, or sixteenths of a whole note at the song's tempo.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SwellTime {
    Seconds(f64),
    Sixteenths(f64),
}

/// One tap of the swell: how far back it reads, in samples, fading from where an edit found it, and its signed level.
#[derive(Clone, Copy, Debug)]
struct SwellTap {
    delay: ReadPoint,
    level: f64,
}

/// A tap before the swell places it.
const UNPLACED_TAP: SwellTap = SwellTap { delay: ReadPoint::new(0), level: 0.0 };

/// The swell's row of rising taps on each side, drawn from a seed: each tap's place in its slot and its sign.
struct Swell {
    time: SwellTime,
    /// The song's tempo it was last told, none before the first, and the one its taps stand at or fade to.
    told: Option<f64>,
    tempo: f64,
    /// How much of the taps' move is left, at an edit or a change of the tempo.
    fade: EditShare,
    taps: [[SwellTap; TAPS]; SIDES],
    draws: [[(f64, f64); TAPS]; SIDES],
    pre_delay: usize,
    onset: f64,
    rate: f64,
}

pub(crate) struct TextureSpace {
    network: TurningNetwork,
    input_cuts: [Biquad; SIDES],
    feed: Smoother,
    pre: [DelayLine; SIDES],
    pre_delay: ReadPoint,
    diffusers: [[RotatingAllpass; DIFFUSERS]; SIDES],
    swell: Option<Swell>,
    /// The Low level's shelf with its gain after it, and the High level's shelf.
    lows: [EditedFilter<FirstOrderShelf>; SIDES],
    highs: [EditedFilter<FirstOrderShelf>; SIDES],
    /// How much of an edit's move is left, which its pre-delay's read glides through.
    edit: EditShare,
    /// Hold and Kill as set, each as a share of its knob's turn, and what the Mod Matrix moves them by.
    hold_set: f64,
    kill_set: f64,
    hold_moved: f64,
    kill_moved: f64,
    /// What it sounds on after its input falls silent and it no longer holds, in samples.
    tail: usize,
}

/// The highest frequency that its tail is drawn at, in hertz: all that is heard.
const TOP_HERTZ: f64 = 20_000.0;

/// The picture of a Texture Space's tail: its pre-delay, with the time that a swell takes to its peak, then each
/// frequency's tail in its network, with nothing held.
pub(super) fn tail_of(effect: &TextureSpaceEffect, inputs: &PictureInputs<'_>) -> Picture {
    let mut space = TextureSpace::compiled(effect, inputs.rate);
    space.set_tempo(inputs.tempo());
    let swells = space.swell.as_ref().map_or(0.0, Swell::seconds);
    let pre_delay = effect.get(&PRE_DELAY) as f64 / MILLISECONDS_A_SECOND as f64;
    let bounds = TailBounds { begins: pre_delay + swells, top_hertz: TOP_HERTZ };
    tail_picture(bounds, |hertz| space.network.tail_seconds(hertz))
}

impl TextureSpace {
    /// Texture Space from its object, at a sample rate.
    pub(crate) fn compiled(effect: &TextureSpaceEffect, rate: f64) -> TextureSpace {
        let size = effect.get(&SIZE) as f64 / PERCENT;
        let decay = effect.decay();
        let swell_time = swell_time_of(decay, effect.get(&SYNC));
        let decay_seconds = match swell_time {
            Some(_) => SWELL_DECAY_SECONDS,
            None => decay as f64 / MILLISECONDS_A_SECOND as f64,
        };
        let network = TurningNetwork::new(network_tuning(effect, size, decay_seconds), rate);
        let pre_delay =
            (effect.get(&PRE_DELAY) as f64 / MILLISECONDS_A_SECOND as f64 * rate) as usize;
        let most_swell = match swell_time {
            Some(SwellTime::Seconds(seconds)) => seconds,
            Some(SwellTime::Sixteenths(_)) => MOST_SYNCED_SWELL_SECONDS,
            None => 0.0,
        };
        let pre_length = pre_delay + (most_swell * rate).ceil() as usize + 1;
        let swell = swell_time.map(|time| Swell::new(time, pre_delay, ONSET_SECONDS * size, rate));
        let diffusers = std::array::from_fn(|side| {
            std::array::from_fn(|place| {
                let length_at =
                    |size: f64| (DIFFUSER_SECONDS[side][place] * size.sqrt() * rate) as usize;
                let (length, longest) = (length_at(size), length_at(FULL_SIZE));
                RotatingAllpass::new(length, longest, DIFFUSER_COEFFICIENTS[place])
            })
        });
        let low_gain = decibel_gain(effect.get(&LOW) as f64);
        let shelf = |corners: ShelfCorners| {
            [(); SIDES].map(|_| EditedFilter::new(FirstOrderShelf::new(corners, rate), rate))
        };
        let lows = shelf(high_shelf(LOW_HERTZ, 1.0 / low_gain)).map(|low| low.with_level(low_gain));
        let highs = shelf(high_shelf(HIGH_HERTZ, decibel_gain(effect.get(&HIGH) as f64)));
        let gone = decay_seconds * GONE_DECIBELS / DECAY_DECIBELS;
        let tail = ((gone + network.longest_trip_seconds()) * rate) as usize + pre_length;
        let mut space = TextureSpace {
            network,
            input_cuts: [(); SIDES]
                .map(|_| Biquad::high_pass(INPUT_CUT_HERTZ, BUTTERWORTH_Q, rate)),
            feed: Smoother::at(1.0, FEED_SECONDS, rate),
            pre: [(); SIDES].map(|_| DelayLine::new(pre_length)),
            pre_delay: ReadPoint::new(pre_delay),
            diffusers,
            swell,
            lows,
            highs,
            edit: EditShare::settled(rate),
            hold_set: toggle_place(effect.get(&HOLD)),
            kill_set: toggle_place(effect.get(&KILL)),
            hold_moved: 0.0,
            kill_moved: 0.0,
            tail,
        };
        space.follow_toggles();
        space
    }

    pub(crate) fn tail_samples(&self) -> usize {
        self.tail
    }

    /// Whether it holds its sound, so that it must go on running however long no note plays.
    pub(crate) fn is_holding(&self) -> bool {
        self.network.is_holding()
    }

    /// Draw its motion, its shimmer's grains and its swell's taps from the instrument's number.
    pub(crate) fn seed(&mut self, number: u64) {
        self.network.seed(number);
        if let Some(swell) = self.swell.as_mut() {
            swell.seed(number);
        }
    }

    /// The song's tempo now, in quarter notes a minute, which a synced swell's taps follow.
    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        if let Some(swell) = self.swell.as_mut() {
            swell.set_tempo(tempo);
        }
    }

    /// Hold and Kill moved by the Mod Matrix, each by a share of its whole turn.
    pub(crate) fn move_knobs(&mut self, moved: &[f64; KNOB_COUNT]) {
        self.hold_moved = moved[Knob::Hold.index()];
        self.kill_moved = moved[Knob::Kill.index()];
        self.follow_toggles();
    }

    /// Go on from the Texture Space an edit replaces, its sound taken over whole, so that a setting moved while it
    /// sounds, Hold and Size among them, leaves the tail as it was: every read of its pre-delay, its swell, its
    /// diffusers and its network fading from where the other's read to its own, and its Low and High levels gliding
    /// from where the other's stood.
    pub(crate) fn carry(&mut self, from: &mut TextureSpace) {
        let left = from.edit.left();
        self.pre_delay.glide_from(from.pre_delay, left);
        if let (Some(swell), Some(old)) = (self.swell.as_mut(), from.swell.as_ref()) {
            swell.carry(old);
        }
        self.edit.start();
        self.network.carry(&mut from.network, left);
        for (line, old) in self.pre.iter_mut().zip(from.pre.iter_mut()) {
            line.carry(old);
        }
        let shelves = self.lows.iter_mut().chain(self.highs.iter_mut());
        for (shelf, old) in shelves.zip(from.lows.iter().chain(from.highs.iter())) {
            shelf.carry(old);
        }
        let diffusers = self.diffusers.iter_mut().flatten();
        for (diffuser, old) in diffusers.zip(from.diffusers.iter_mut().flatten()) {
            diffuser.carry(old, left);
        }
        self.feed.carry(&from.feed);
        for (cut, old) in self.input_cuts.iter_mut().zip(&from.input_cuts) {
            cut.carry(old);
        }
    }

    pub(crate) fn reset(&mut self) {
        self.network.reset();
        for side in 0..SIDES {
            self.input_cuts[side].reset();
            self.pre[side].reset();
            self.lows[side].reset();
            self.highs[side].reset();
            for diffuser in self.diffusers[side].iter_mut() {
                diffuser.reset();
            }
        }
    }

    #[inline]
    pub(crate) fn process(&mut self, input: StereoPair) -> StereoPair {
        let edit_left = if self.edit.is_moving() { self.edit.next_left() } else { SETTLED };
        self.feed.advance();
        let feed = self.feed.value();
        self.pre[0].push(self.input_cuts[0].process(input.left) * feed);
        self.pre[1].push(self.input_cuts[1].process(input.right) * feed);
        let mut taken = match self.swell.as_mut() {
            Some(swell) => {
                let left = swell.next_left();
                [swell.tapped(&self.pre[0], 0, left), swell.tapped(&self.pre[1], 1, left)]
            }
            None => [
                self.pre_delay.at(&self.pre[0], 0, edit_left),
                self.pre_delay.at(&self.pre[1], 0, edit_left),
            ],
        };
        for (side, sound) in taken.iter_mut().enumerate() {
            for diffuser in self.diffusers[side].iter_mut() {
                *sound = diffuser.process(*sound, edit_left);
            }
        }
        let (left, right) = self.network.process(taken[0], taken[1], edit_left);
        let shaped = |low: &mut EditedFilter<FirstOrderShelf>,
                      high: &mut EditedFilter<FirstOrderShelf>,
                      sound: f64| { high.process(low.process(sound * LEVEL)) };
        let [low_left, low_right] = &mut self.lows;
        let [high_left, high_right] = &mut self.highs;
        StereoPair {
            left: shaped(low_left, high_left, left),
            right: shaped(low_right, high_right, right),
        }
    }

    /// Close or open the feed and hold or let go as Hold and Kill, moved by the Mod Matrix, now stand.
    fn follow_toggles(&mut self) {
        let holds = self.hold_set + self.hold_moved > TOGGLE_ON;
        let kills = self.kill_set + self.kill_moved > TOGGLE_ON;
        self.network.set_hold(holds);
        self.feed.set_target(if holds || kills { 0.0 } else { 1.0 });
    }
}

/// A toggle as a place on its knob's turn: none off, all on.
fn toggle_place(on: bool) -> f64 {
    if on {
        1.0
    } else {
        0.0
    }
}

/// The swell a Decay sets, or none on the decay side: below zero a free swell's milliseconds or a synced one's
/// sixteenths, and the middle a short cluster.
fn swell_time_of(decay: i64, synced: bool) -> Option<SwellTime> {
    match decay {
        super::MIDDLE => Some(SwellTime::Seconds(MIDDLE_SWELL_SECONDS)),
        swell if swell < 0 && synced => Some(SwellTime::Sixteenths(-swell as f64)),
        swell if swell < 0 => {
            let seconds = -swell as f64 / MILLISECONDS_A_SECOND as f64;
            Some(SwellTime::Seconds(seconds.min(MOST_FREE_SWELL_SECONDS)))
        }
        _ => None,
    }
}

/// The network's tuning from the effect's settings.
fn network_tuning(effect: &TextureSpaceEffect, size: f64, decay_seconds: f64) -> NetworkTuning {
    let damping = effect.get(&DAMPING) as f64 / PERCENT;
    let fifth = OCTAVE.powf(FIFTH_SEMITONES / SEMITONES_AN_OCTAVE);
    let shift_ratios = match effect.get(&INTERVAL) {
        ShimmerInterval::OctaveUp => vec![OCTAVE],
        ShimmerInterval::TwoOctavesUp => vec![OCTAVE, OCTAVE],
        ShimmerInterval::FifthUp => vec![fifth],
        ShimmerInterval::OctaveDown => vec![1.0 / OCTAVE],
    };
    NetworkTuning {
        size,
        decay_seconds,
        high_decay_ratio: 1.0 - MOST_DAMPING * damping,
        motion_seconds: effect.get(&MOTION) as f64 / (MILLISECONDS_A_SECOND as f64 * TENTHS),
        pace_hertz: effect.get(&PACE) as f64 / super::HUNDREDTHS,
        shimmer: effect.get(&SHIMMER) as f64 / PERCENT,
        shift_ratios,
        shimmer_tone_hertz: SHIMMER_TONE_HERTZ,
        grain_seconds: GRAIN_SECONDS,
    }
}

/// Tenths of a millisecond in a millisecond, Motion's unit.
const TENTHS: f64 = 10.0;

/// A first-order high shelf of a gain over a corner: unit gain far below, the gain far above, the corner at the
/// geometric middle of its pole and zero.
fn high_shelf(corner: f64, gain: f64) -> ShelfCorners {
    let spread = gain.sqrt();
    ShelfCorners { zero_hertz: corner / spread, pole_hertz: corner * spread }
}

impl Swell {
    fn new(time: SwellTime, pre_delay: usize, onset: f64, rate: f64) -> Swell {
        let mut swell = Swell {
            time,
            told: None,
            tempo: FIRST_TEMPO,
            fade: EditShare::settled(rate),
            taps: [[UNPLACED_TAP; TAPS]; SIDES],
            draws: [[(HALF, 1.0); TAPS]; SIDES],
            pre_delay,
            onset,
            rate,
        };
        swell.seed(0);
        swell
    }

    /// Draw each tap's place in its slot and its sign from a seed, a side each, and place the taps.
    fn seed(&mut self, number: u64) {
        for (side, draws) in self.draws.iter_mut().enumerate() {
            let mut random = Random::new(
                number.wrapping_mul(GOLDEN_GAMMA) ^ SWELL_SEEDS.wrapping_add(side as u64),
            );
            for draw in draws.iter_mut() {
                let sign = if random.uniform() < HALF { -1.0 } else { 1.0 };
                *draw = (random.uniform(), sign);
            }
        }
        self.place();
    }

    /// The song's tempo now: the first one told is taken at once, since nothing has played yet, and the taps fade to
    /// any other as they play.
    fn set_tempo(&mut self, tempo: f64) {
        if self.told.is_none() {
            self.tempo = tempo;
            self.place();
        }
        self.told = Some(tempo);
    }

    /// One sample's fade, and how much of the taps' move is then left. A tempo told since the taps were last placed is
    /// taken up once they have finished fading, so that a tempo that goes on changing moves them by one fade after
    /// another.
    #[inline]
    fn next_left(&mut self) -> f64 {
        if self.fade.is_moving() {
            return self.fade.next_left();
        }
        match self.told {
            Some(tempo) if tempo != self.tempo => {
                let old = self.taps;
                self.tempo = tempo;
                self.place();
                self.fade_from(&old, SETTLED);
                self.fade.next_left()
            }
            _ => SETTLED,
        }
    }

    /// The swell's time in seconds now, a synced one's at the tempo and held to its longest.
    fn seconds(&self) -> f64 {
        match self.time {
            SwellTime::Seconds(seconds) => seconds,
            SwellTime::Sixteenths(sixteenths) => {
                let beats = sixteenths / SIXTEENTHS_A_QUARTER;
                (beats * SECONDS_A_MINUTE / self.tempo.max(1.0)).min(MOST_SYNCED_SWELL_SECONDS)
            }
        }
    }

    /// Place every tap: each in its own slot of the swell's time, the last at its end, its level rising along a
    /// straight line in decibels to the end, the row's energy one, and every tap drawn earlier by the network's onset.
    fn place(&mut self) {
        let seconds = self.seconds();
        for (side, taps) in self.taps.iter_mut().enumerate() {
            let mut energy = 0.0;
            for (slot, tap) in taps.iter_mut().enumerate() {
                let (share, sign) = self.draws[side][slot];
                let along =
                    if slot == TAPS - 1 { 1.0 } else { (slot as f64 + share) / TAPS as f64 };
                let at = (along * seconds - self.onset).max(0.0);
                tap.delay = ReadPoint::new(self.pre_delay + (at * self.rate) as usize);
                tap.level = sign * decibel_gain(-SWELL_RISE_DECIBELS * (1.0 - along));
                energy += tap.level * tap.level;
            }
            let scale = 1.0 / energy.sqrt();
            for tap in taps.iter_mut() {
                tap.level *= scale;
            }
        }
    }

    /// A side's taps' sum, with as much of their move left as given.
    #[inline]
    fn tapped(&self, line: &DelayLine, side: usize, left: f64) -> f64 {
        self.taps[side].iter().map(|tap| tap.delay.at(line, 0, left) * tap.level).sum()
    }

    /// Go on from the swell an edit replaces: at the song's tempo it was told, every tap fading from where it read to
    /// its own place.
    fn carry(&mut self, old: &Swell) {
        if let Some(tempo) = old.told {
            self.set_tempo(tempo);
        }
        self.fade_from(&old.taps, old.fade.left());
    }

    /// Fade every tap from where some read, with as much of their own move left as given, to its own place.
    fn fade_from(&mut self, old: &[[SwellTap; TAPS]; SIDES], left: f64) {
        for (tap, old_tap) in self.taps.iter_mut().flatten().zip(old.iter().flatten()) {
            tap.delay.glide_from(old_tap.delay, left);
        }
        self.fade.start();
    }
}
