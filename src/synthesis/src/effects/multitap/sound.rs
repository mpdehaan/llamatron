// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap: a digital delay read at four taps, each its own time, level and switch, one of them fed back through a low
//! cut and a darkening low pass so that the figure repeats softer and thinner.
//!
//! The line is a power of two long, so that a read wraps by a mask rather than a division, and every read is a 4-point
//! Hermite interpolation, exact where a time falls on a whole sample. A changed time, as a synced tap's is when the tempo
//! moves, never jumps: Fade crossfades from the old read head to the new over half the delay, held between 10 and 500 ms,
//! and Glide slews the read time so that the echoes bend in pitch, as tape does. The crossfade's timing follows Surge's
//! sst-effects Delay.h (the Surge Synth Team, GPL-3.0-or-later); the implementation here is our own.

use std::f64::consts::PI;

use llamatron_core::editing::described::HasSettings;

use super::bucket_brigade::{BucketBrigade, Design};
use super::settings::{DelayMode, MultiTapEffect, TapSettings, TimeChange};
use super::{
    DARKNESS, DRIVE, FEEDBACK, FEEDBACK_FROM, FLUTTER, LOW_CUT, MODE, NOISE, SYNC, TAPS,
    TIME_CHANGE, TONE, WOW,
};
use crate::dsp::hiss::TAIL_SECONDS;
use crate::dsp::{
    cubic, flushed, FIRST_TEMPO, HIGHEST_SHARE, MILLISECONDS_A_SECOND, PERCENT, SECONDS_A_MINUTE,
};
use crate::effects::sides::Side;
use crate::synth::speeds;

/// The taps, and the longest time a tap reaches, in seconds: a bar of 4/4 at 60 quarter notes a minute.
pub(crate) const TAP_COUNT: usize = 4;
/// A tap's crossfade lasts half its new delay, within its shortest and longest.
const FADE_SHARE: f64 = 0.5;
const LONGEST_DELAY_SECONDS: f64 = 4.0;
/// An echo counts as gone once it has fallen 120 dB; a tail is never followed past this many repeats; and the filters and
/// the interpolation are given this much more to settle.
const TAIL_FLOOR: f64 = 1e-6;
const MOST_TAIL_REPEATS: f64 = 200.0;
const TAIL_MARGIN_SECONDS: f64 = 0.05;
/// The most feedback, short of a repeat as loud as the last, so that it can never run away.
const MOST_FEEDBACK: f64 = 0.9;
/// The shortest time a tap reads, in samples: the interpolation reads one sample newer than its own.
const SHORTEST_DELAY: f64 = 2.0;
/// A Fade lasts half the delay, held between these, in seconds; a change under half a sample is no change.
const SHORTEST_FADE_SECONDS: f64 = 0.01;
const LONGEST_FADE_SECONDS: f64 = 0.5;
const SMALLEST_CHANGE: f64 = 0.5;
/// How long a Glide takes to cover most of a change, in seconds: its one-pole's time constant.
const GLIDE_SECONDS: f64 = 0.15;

/// When a tap sounds: a share of a quarter note that follows the song's tempo, or seconds of its own.
#[derive(Clone, Copy)]
enum TapTime {
    Quarters(f64),
    Seconds(f64),
}

/// One tap: its time, whether it sounds, its level, where it reads now in samples behind the write head, and while a
/// Fade runs, where it read before, how far the fade has come and how far a sample moves it, with a change that came
/// while it ran.
#[derive(Clone, Copy)]
struct Tap {
    time: TapTime,
    on: bool,
    level: f64,
    behind: f64,
    target: f64,
    from: f64,
    fade: f64,
    fade_step: f64,
    waiting: Option<f64>,
}

/// A one-pole low pass in its zero-delay form, its share of the way to the input a sample.
#[derive(Clone, Copy)]
struct OnePole {
    share: f64,
    state: f64,
}

impl OnePole {
    /// A one-pole with its cutoff at some hertz.
    fn new(hertz: f64, rate: f64) -> OnePole {
        let g = (PI * hertz.min(HIGHEST_SHARE * rate) / rate).tan();
        OnePole { share: g / (1.0 + g), state: 0.0 }
    }

    /// The sample's share under the cutoff.
    #[inline]
    fn low(&mut self, input: f64) -> f64 {
        let moved = (input - self.state) * self.share;
        let low = moved + self.state;
        self.state = low + moved;
        low
    }
}

/// MultiTap: the line, made ahead and never grown while it plays, its mask and where it writes next; the taps; which tap
/// feeds back and how much; the loop's darkening low pass and its low cut; and how a changed time is reached.
pub(crate) struct MultiTap {
    line: Vec<f32>,
    mask: usize,
    write: usize,
    taps: [Tap; TAP_COUNT],
    feedback_from: usize,
    feedback: f64,
    tone: OnePole,
    low_cut: OnePole,
    change: TimeChange,
    glide_share: f64,
    rate: f64,
    analog: Option<Box<BucketBrigade>>,
    looped: f64,
    /// The song's tempo it was last told, in quarter notes a minute, which an edit's new delay takes up.
    tempo: f64,
}

/// The tap the echoes feed back from, by its place from 0: the one its setting names, written as its number.
fn feedback_tap(effect: &MultiTapEffect) -> usize {
    usize::try_from(effect.get(&FEEDBACK_FROM) - 1).unwrap_or_default()
}

/// A tap's time, level and whether it is on, from its settings; a synced tap's time is a division of the beat, any
/// other's in milliseconds.
fn read_tap(tap: &mut Tap, effect: &MultiTapEffect, keys: &TapSettings, synced: bool) {
    tap.time = if synced {
        TapTime::Quarters(speeds::quarters_in(effect.get(&keys.division)))
    } else {
        TapTime::Seconds(effect.get(&keys.ms) as f64 / MILLISECONDS_A_SECOND)
    };
    tap.level = effect.get(&keys.level) as f64 / PERCENT;
    tap.on = effect.get(&keys.on);
}

/// The quietest trip whose echoes are listed, 40 dB under the sound, and the most echoes listed.
const QUIETEST_ECHO: f64 = 0.01;
const MOST_ECHOES: usize = 240;

impl MultiTap {
    /// MultiTap from its object: its taps, its feedback and where from, its tone and low cut in hertz, and how a time
    /// changes, at the song's tempo until told another.
    pub(crate) fn compiled(effect: &MultiTapEffect, rate: f64) -> MultiTap {
        let mut taps = [Tap {
            time: TapTime::Seconds(0.0),
            on: true,
            level: 0.0,
            behind: SHORTEST_DELAY,
            target: SHORTEST_DELAY,
            from: SHORTEST_DELAY,
            fade: 1.0,
            fade_step: 0.0,
            waiting: None,
        }; TAP_COUNT];
        let synced = effect.get(&SYNC);
        for (tap, keys) in taps.iter_mut().zip(&TAPS) {
            read_tap(tap, effect, keys, synced);
        }
        let length = ((LONGEST_DELAY_SECONDS * rate) as usize + cubic::POINTS).next_power_of_two();
        let mut delay = MultiTap {
            line: vec![0.0; length],
            mask: length - 1,
            write: 0,
            taps,
            feedback_from: feedback_tap(effect),
            feedback: (effect.get(&FEEDBACK) as f64 / PERCENT).clamp(0.0, MOST_FEEDBACK),
            tone: OnePole::new(effect.get(&TONE) as f64, rate),
            low_cut: OnePole::new(effect.get(&LOW_CUT) as f64, rate),
            change: effect.get(&TIME_CHANGE),
            glide_share: 1.0 - (-1.0 / (GLIDE_SECONDS * rate)).exp(),
            rate,
            analog: None,
            looped: 0.0,
            tempo: FIRST_TEMPO,
        };
        // The first times are reached at once: nothing has been written to fade from yet.
        delay.place_taps(delay.targets(FIRST_TEMPO));
        if effect.get(&MODE) == DelayMode::Analog {
            delay.analog = Some(Box::new(delay.bucket_brigade(effect)));
        }
        delay
    }

    /// The Analog mode's device: every tap's time a share of the longest, as taps along one chain on one clock are, a
    /// tap switched off silent, and the device's own settings.
    fn bucket_brigade(&self, effect: &MultiTapEffect) -> BucketBrigade {
        let longest = self.taps.iter().map(|tap| tap.target).fold(SHORTEST_DELAY, f64::max);
        let share = |percent: i64| percent as f64 / PERCENT;
        let design = Design {
            shares: self.taps.map(|tap| tap.target / longest),
            levels: self.taps.map(|tap| if tap.on { tap.level } else { 0.0 }),
            feedback_from: Some(self.feedback_from).filter(|tap| self.taps[*tap].on),
            darkness: share(effect.get(&DARKNESS)),
            noise: share(effect.get(&NOISE)),
            drive: share(effect.get(&DRIVE)),
            wow: share(effect.get(&WOW)),
            flutter: share(effect.get(&FLUTTER)),
        };
        BucketBrigade::new(&design, longest / self.rate, self.rate)
    }

    /// Each tap's time in samples at a tempo, held between the shortest the interpolation reads and the line's length.
    fn targets(&self, tempo: f64) -> [f64; TAP_COUNT] {
        let longest = (self.line.len() - cubic::POINTS) as f64;
        std::array::from_fn(|place| {
            let seconds = match self.taps[place].time {
                TapTime::Quarters(quarters) => quarters * SECONDS_A_MINUTE / tempo.max(1.0),
                TapTime::Seconds(seconds) => seconds,
            };
            (seconds * self.rate).clamp(SHORTEST_DELAY, longest)
        })
    }

    /// The longest time of a tap that sounds at a tempo, in seconds; the longest of all where none sounds.
    pub(super) fn longest_tap_seconds(&self, tempo: f64) -> f64 {
        let times = self.targets(tempo);
        let sounding = self.taps.iter().zip(times).filter(|(tap, _)| tap.on);
        let longest_sounding = sounding.map(|(_, time)| time).reduce(f64::max);
        let longest = longest_sounding.unwrap_or_else(|| times.into_iter().fold(0.0, f64::max));
        longest / self.rate
    }

    /// The echoes of a sound at a tempo within some seconds of it, each its time in seconds and its level: every
    /// sounding tap's, and theirs again for each trip through the feedback.
    pub(super) fn echoes(&self, tempo: f64, seconds: f64) -> Vec<(f64, f64)> {
        let times = self.targets(tempo).map(|samples| samples / self.rate);
        let trip = times[self.feedback_from];
        let returned = if self.taps[self.feedback_from].on { self.feedback } else { 0.0 };
        let mut echoes = Vec::new();
        let (mut started, mut level) = (0.0, 1.0);
        while started < seconds && level > QUIETEST_ECHO && echoes.len() < MOST_ECHOES {
            for (tap, time) in self.taps.iter().zip(times).filter(|(tap, _)| tap.on) {
                echoes.push((started + time, tap.level * level));
            }
            started += trip;
            level *= returned;
        }
        echoes.retain(|(time, _)| *time <= seconds);
        echoes
    }

    /// The first echo of each tap that sounds at a tempo, by the tap's number from 1: its time in seconds and its level.
    pub(super) fn first_echoes(&self, tempo: f64) -> Vec<(i64, (f64, f64))> {
        let times = self.targets(tempo).map(|samples| samples / self.rate);
        let numbered = (1..).zip(self.taps.iter().zip(times));
        let sounding = numbered.filter(|(_, (tap, _))| tap.on);
        sounding.map(|(number, (tap, time))| (number, (time, tap.level))).collect()
    }

    /// Stand every tap at its time, with no move to it under way or waiting.
    fn place_taps(&mut self, targets: [f64; TAP_COUNT]) {
        for (tap, target) in self.taps.iter_mut().zip(targets) {
            (tap.behind, tap.target, tap.from) = (target, target, target);
            (tap.fade, tap.waiting) = (1.0, None);
        }
    }

    /// The song's tempo now, in quarter notes a minute: each synced tap moves to its new time, by Fade or Glide, or in
    /// the Analog mode at once, where the chain's own clock moves its taps.
    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        self.tempo = tempo;
        let targets = self.targets(tempo);
        if let Some(device) = &mut self.analog {
            let longest = targets.iter().copied().fold(SHORTEST_DELAY, f64::max);
            device.set_longest(longest / self.rate);
            self.place_taps(targets);
            return;
        }
        let (change, rate) = (self.change, self.rate);
        for (tap, target) in self.taps.iter_mut().zip(targets) {
            move_tap(tap, target, change, rate);
        }
    }

    /// Go on from the delay an edit replaces: its line's echoes, the loop and its filters' states, the Analog mode's
    /// chain, and where each tap reads, each moving from there to its own new time at the song's tempo the other was
    /// told by Time change, so that the echoes ring on and no read head jumps.
    pub(crate) fn carry(&mut self, from: &mut MultiTap) {
        if self.line.len() == from.line.len() {
            std::mem::swap(&mut self.line, &mut from.line);
            self.write = from.write;
        }
        self.looped = from.looped;
        if let (Some(analog), Some(old)) = (self.analog.as_mut(), from.analog.as_mut()) {
            analog.carry(old);
        }
        self.tone.state = from.tone.state;
        self.low_cut.state = from.low_cut.state;
        for (tap, old) in self.taps.iter_mut().zip(&from.taps) {
            let Tap { behind, target: was, from: read_from, fade, fade_step, waiting, .. } = *old;
            (tap.behind, tap.target, tap.from) = (behind, was, read_from);
            (tap.fade, tap.fade_step, tap.waiting) = (fade, fade_step, waiting);
        }
        self.set_tempo(from.tempo);
    }

    /// Copy what another delay's line and chain hold, each as long as this one's.
    pub(crate) fn copy_lines(&mut self, from: &MultiTap) {
        self.line.copy_from_slice(&from.line);
        if let (Some(analog), Some(other)) = (self.analog.as_mut(), from.analog.as_ref()) {
            analog.copy_stages(other);
        }
    }

    /// The line's sample a whole number of samples behind the write head.
    #[inline]
    fn at(&self, behind: usize) -> f64 {
        self.line[self.write.wrapping_sub(behind) & self.mask] as f64
    }

    /// The line read a fractional number of samples behind the write head, by 4-point Hermite interpolation: exact on a
    /// whole sample, smooth between, and steady as the time moves.
    #[inline]
    fn read(&self, behind: f64) -> f64 {
        let whole = behind.floor();
        let t = behind - whole;
        let whole = whole as usize;
        cubic::between(std::array::from_fn(|place| self.at(whole - 1 + place)), t)
    }

    /// A tap's sound now: its read head, or the crossfade from its old one while a Fade runs.
    #[inline]
    fn tap_out(&self, tap: &Tap) -> f64 {
        if tap.fade < 1.0 {
            self.read(tap.from) * (1.0 - tap.fade) + self.read(tap.behind) * tap.fade
        } else {
            self.read(tap.behind)
        }
    }

    /// One sample: the sounding taps' sum; the chosen tap, if it sounds, fed back through the low cut and the tone with
    /// the sample into the line; and each tap's read head moved on toward its time.
    #[inline]
    pub(crate) fn process(&mut self, dry: f64) -> f64 {
        if let Some(device) = &mut self.analog {
            let (wet, fed) = device.process(dry + self.looped);
            let darkened = self.tone.low(fed);
            self.looped = flushed((darkened - self.low_cut.low(darkened)) * self.feedback);
            return wet;
        }
        let mut wet = 0.0;
        let mut fed = 0.0;
        for (place, tap) in self.taps.iter().enumerate() {
            if !tap.on {
                continue;
            }
            let out = self.tap_out(tap);
            wet += out * tap.level;
            if place == self.feedback_from {
                fed = out;
            }
        }
        let darkened = self.tone.low(fed);
        let thinned = darkened - self.low_cut.low(darkened);
        self.line[self.write] = flushed(dry + thinned * self.feedback) as f32;
        self.write = (self.write + 1) & self.mask;
        let (change, glide_share, rate) = (self.change, self.glide_share, self.rate);
        for tap in self.taps.iter_mut() {
            match change {
                TimeChange::Glide => tap.behind += (tap.target - tap.behind) * glide_share,
                TimeChange::Fade if tap.fade < 1.0 => fade_on(tap, rate),
                TimeChange::Fade => {}
            }
        }
        wet
    }

    /// How many samples the delay keeps sounding after its input falls silent: its longest sounding tap, repeated through
    /// the feedback until the echoes have fallen 120 dB, never past the line's length a few times over; and where the
    /// Analog mode hisses, the hiss's fall after them, as a tape's.
    pub(crate) fn tail_samples(&self) -> usize {
        let longest = self
            .taps
            .iter()
            .filter(|tap| tap.on)
            .map(|tap| tap.target.max(tap.behind))
            .fold(0.0f64, f64::max);
        let repeats =
            if self.feedback > 0.0 { (TAIL_FLOOR.ln() / self.feedback.ln()).ceil() } else { 0.0 };
        let samples =
            longest * (1.0 + repeats.min(MOST_TAIL_REPEATS)) + self.rate * TAIL_MARGIN_SECONDS;
        let echoes = samples.min(self.line.len() as f64 * MOST_TAIL_REPEATS) as usize;
        let hisses = self.analog.as_ref().is_some_and(|device| device.has_hiss());
        let hiss_fall = if hisses { (TAIL_SECONDS * self.rate) as usize } else { 0 };
        echoes + hiss_fall
    }

    /// Play one side of a stereo sound: in the Analog mode, the device's parts are that side's; the Digital mode has
    /// no parts to differ.
    pub(crate) fn place_on(&mut self, side: Side) {
        if let Some(device) = &mut self.analog {
            device.place_on(side);
        }
    }

    /// Seed the Analog mode's clock wander and hiss by the instrument's number; the Digital mode draws nothing.
    pub(crate) fn seed(&mut self, number: u64) {
        if let Some(device) = &mut self.analog {
            device.seed(number);
        }
    }

    /// Back to rest: the line and the loop's filters silent.
    pub(crate) fn reset(&mut self) {
        self.line.fill(0.0);
        self.looped = 0.0;
        if let Some(device) = &mut self.analog {
            device.reset();
        }
        self.tone.state = 0.0;
        self.low_cut.state = 0.0;
    }
}

/// Move a tap toward a new time by Time change, where it is far enough from the time it heads for: gliding there, or
/// crossfading there once any crossfade under way is done.
fn move_tap(tap: &mut Tap, target: f64, change: TimeChange, rate: f64) {
    if (target - tap.target).abs() < SMALLEST_CHANGE {
        return;
    }
    match change {
        TimeChange::Glide => tap.target = target,
        TimeChange::Fade if tap.fade < 1.0 => tap.waiting = Some(target),
        TimeChange::Fade => start_fade(tap, target, rate),
    }
}

/// Move a tap's crossfade on a sample, and where it is done, start the fade to the time waiting for it.
#[inline]
fn fade_on(tap: &mut Tap, rate: f64) {
    tap.fade = (tap.fade + tap.fade_step).min(1.0);
    if tap.fade < 1.0 {
        return;
    }
    tap.from = tap.behind;
    if let Some(waiting) = tap.waiting.take() {
        start_fade(tap, waiting, rate);
    }
}

/// Start a tap's crossfade from where it reads now to a new time, over half the new delay, but no less than 10 ms and no
/// more than 500 ms.
fn start_fade(tap: &mut Tap, target: f64, rate: f64) {
    let seconds = (FADE_SHARE * target / rate).clamp(SHORTEST_FADE_SECONDS, LONGEST_FADE_SECONDS);
    tap.from = tap.behind;
    tap.behind = target;
    tap.target = target;
    tap.fade = 0.0;
    tap.fade_step = 1.0 / (seconds * rate);
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;
    use llamatron_math::Rational;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::RATE;
    use crate::dsp::{FIRST_TEMPO, PERCENT, SECONDS_A_MINUTE};
    use crate::effects::compiled_effect;

    /// The four taps' levels and lengths in quarter notes, a falling figure on the eighth, quarter, dotted quarter and
    /// half; the loop's tone and low cut held open; how loud a sample is to count as an echo; and how long the tests
    /// listen for echoes.
    const TAP_LEVELS: [f64; TAP_COUNT] = [0.7, 0.5, 0.35, 0.25];
    /// The taps' times, an eighth, a quarter, a dotted quarter and a half: 0.5, 1, 1.5 and 2 quarter notes.
    const TAP_DIVISIONS: [Rational; TAP_COUNT] = [
        Rational::from_lowest_terms(1, 8),
        Rational::from_lowest_terms(1, 4),
        Rational::from_lowest_terms(3, 8),
        Rational::from_lowest_terms(1, 2),
    ];
    const TAP_QUARTERS: [f64; TAP_COUNT] = [0.5, 1.0, 1.5, 2.0];
    const OPEN_TONE_HERTZ: i64 = 18_000;
    const LOWEST_CUT_HERTZ: i64 = 20;
    const HEARD: f64 = 0.01;
    const LISTENED_SECONDS: f64 = 1.2;

    /// MultiTap of four synced taps at their levels and switches, with feedback from a tap, its Low Cut at the bottom.
    fn multitap(
        feedback: f64,
        change: &str,
        on: [bool; TAP_COUNT],
        feedback_from: i64,
    ) -> MultiTap {
        let keys = [
            (
                crate::effects::multitap::constants::TAP1_DIVISION,
                crate::effects::multitap::constants::TAP1_LEVEL,
                crate::effects::multitap::constants::TAP1_ON,
            ),
            (
                crate::effects::multitap::constants::TAP2_DIVISION,
                crate::effects::multitap::constants::TAP2_LEVEL,
                crate::effects::multitap::constants::TAP2_ON,
            ),
            (
                crate::effects::multitap::constants::TAP3_DIVISION,
                crate::effects::multitap::constants::TAP3_LEVEL,
                crate::effects::multitap::constants::TAP3_ON,
            ),
            (
                crate::effects::multitap::constants::TAP4_DIVISION,
                crate::effects::multitap::constants::TAP4_LEVEL,
                crate::effects::multitap::constants::TAP4_ON,
            ),
        ];
        // A set holds each share as a whole percent, and the tap feedback comes from by its number as a word.
        let percent = |share: f64| Data::whole((share * PERCENT).round() as i64);
        let mut pairs: Vec<(Data, Data)> = Vec::new();
        for (place, (division, level, switch)) in keys.into_iter().enumerate() {
            pairs.push((division.into(), Data::fraction(TAP_DIVISIONS[place])));
            pairs.push((level.into(), percent(TAP_LEVELS[place])));
            pairs.push((switch.into(), on[place].into()));
        }
        pairs.extend(vec![
            (spec::FEEDBACK.into(), percent(feedback)),
            (crate::effects::multitap::constants::FEEDBACK_FROM.into(), Data::whole(feedback_from)),
            (crate::effects::multitap::constants::TONE.into(), Data::whole(OPEN_TONE_HERTZ)),
            (crate::effects::multitap::constants::LOW_CUT.into(), Data::whole(LOWEST_CUT_HERTZ)),
            (crate::effects::multitap::constants::TIME_CHANGE.into(), change.into()),
        ]);
        MultiTap::compiled(&MultiTapEffect::from_data(&Data::Map(pairs)), RATE)
    }

    /// The echoes of a click, each loud sample after the click's own and where it falls.
    fn echoes(delay: &mut MultiTap, seconds: f64) -> Vec<(usize, f64)> {
        let samples = (seconds * RATE) as usize;
        (0..samples)
            .map(|place| delay.process(if place == 0 { 1.0 } else { 0.0 }))
            .enumerate()
            .filter(|(_, sample)| sample.abs() > HEARD)
            .collect()
    }

    fn beat(quarters: f64, tempo: f64) -> usize {
        (quarters * SECONDS_A_MINUTE / tempo * RATE).round() as usize
    }

    /// A click comes back at each tap's time, an eighth, a quarter, a dotted quarter and a half note at 120, at the tap's
    /// level, exactly on its sample; a tap switched off is silent.
    #[test]
    fn each_tap_echoes_on_its_beat_and_a_tap_off_is_silent() {
        let all = [true; TAP_COUNT];
        let last_tap = 4;
        let mut delay = multitap(0.0, crate::effects::multitap::constants::FADE, all, last_tap);
        let expected: Vec<(usize, f64)> = TAP_QUARTERS
            .iter()
            .zip(TAP_LEVELS)
            .map(|(quarters, level)| (beat(*quarters, FIRST_TEMPO), level))
            .collect();
        let heard = echoes(&mut delay, LISTENED_SECONDS);
        assert_eq!(heard.len(), expected.len());
        for ((place, level), (at, want)) in heard.iter().zip(&expected) {
            assert_eq!(place, at);
            let exact = 1e-6;
            assert!((level - want).abs() < exact, "{level} against {want}");
        }
        let mut second_off = multitap(
            0.0,
            crate::effects::multitap::constants::FADE,
            [true, false, true, true],
            last_tap,
        );
        let heard = echoes(&mut second_off, LISTENED_SECONDS);
        assert!(heard.iter().all(|(place, _)| *place != beat(1.0, FIRST_TEMPO)));
    }

    /// The loudest sample of a millisecond's burst's echoes around a place, a burst rather than a click so that the
    /// loop's filters smoothing one sample do not count.
    fn heard_around(delay: &mut MultiTap, place: usize) -> f64 {
        let milliseconds_a_second = 1000.0;
        let burst = (RATE / milliseconds_a_second) as usize;
        let out: Vec<f64> = (0..place + burst + burst)
            .map(|at| delay.process(if at < burst { 1.0 } else { 0.0 }))
            .collect();
        out[place..].iter().fold(0.0, |most, sample| most.max(sample.abs()))
    }

    /// Feedback repeats from the tap chosen: from the dotted quarter, the quarter tap comes again a dotted quarter later,
    /// at its level times the feedback; a tap switched off feeds nothing back.
    #[test]
    fn feedback_comes_from_the_tap_chosen() {
        let feedback = 0.5;
        let (quarter_place, dotted_place) = (1, 2);
        let again = beat(TAP_QUARTERS[dotted_place], FIRST_TEMPO)
            + beat(TAP_QUARTERS[quarter_place], FIRST_TEMPO);
        let dotted_quarter_tap = 3;
        let mut delay = multitap(
            feedback,
            crate::effects::multitap::constants::FADE,
            [true; TAP_COUNT],
            dotted_quarter_tap,
        );
        let repeat = heard_around(&mut delay, again);
        let near = 0.03;
        assert!((repeat - TAP_LEVELS[quarter_place] * feedback).abs() < near, "{repeat}");
        let mut silent_source = multitap(
            feedback,
            crate::effects::multitap::constants::FADE,
            [true, true, false, true],
            dotted_quarter_tap,
        );
        assert!(heard_around(&mut silent_source, again) < HEARD);
    }

    /// A tempo change never jumps a read head: a steady tone through a tap stays free of clicks as the tempo halves, by
    /// Fade and by Glide alike, where an abrupt jump would leave a step between two samples.
    #[test]
    fn a_tempo_change_moves_the_taps_without_a_click() {
        for change in [crate::effects::multitap::constants::FADE, spec::GLIDE] {
            let last_tap = 4;
            let mut delay = multitap(0.0, change, [true, false, false, false], last_tap);
            let hertz = 110.0;
            let tone = |place: usize| (TAU * hertz * place as f64 / RATE).sin();
            let settle = RATE as usize;
            for place in 0..settle {
                delay.process(tone(place));
            }
            let mut last = delay.process(tone(settle));
            let halved = 2.0;
            delay.set_tempo(FIRST_TEMPO / halved);
            let mut largest_step: f64 = 0.0;
            for place in settle + 1..settle + RATE as usize {
                let out = delay.process(tone(place));
                largest_step = largest_step.max((out - last).abs());
                last = out;
            }
            // A sine of this pitch at this level moves at most this far between samples; a jump would move much further.
            let margin = 1.5;
            let steepest = TAP_LEVELS[0] * TAU * hertz / RATE;
            assert!(largest_step < steepest * margin, "{change}: {largest_step}");
        }
    }

    /// A click's echo's length in quarter notes, and how near a level counts as exact.
    const ECHO_QUARTERS: f64 = 0.5;
    const EXACT: f64 = 1e-6;

    /// MultiTap keeps the sound whole and adds its echoes by Mix: a click comes through at the effect's make-up gain, and
    /// its first echo at the tap's level times the Mix, under that gain.
    #[test]
    fn multitap_adds_its_echoes_under_the_whole_sound() {
        const EIGHTH: Rational = Rational::from_lowest_terms(1, 8);
        let (mix_percent, level_percent) = (35, 70);
        let (mix, level) = (mix_percent as f64 / PERCENT, level_percent as f64 / PERCENT);
        let eighth = EIGHTH;
        let mut delay = compiled_effect(&[
            (spec::EFFECT, crate::effects::multitap::constants::NAME.into()),
            (crate::effects::multitap::constants::TAP1_DIVISION, Data::fraction(eighth)),
            (crate::effects::multitap::constants::TAP1_LEVEL, Data::whole(level_percent)),
            (crate::effects::multitap::constants::TAP2_ON, false.into()),
            (crate::effects::multitap::constants::TAP3_ON, false.into()),
            (crate::effects::multitap::constants::TAP4_ON, false.into()),
            (spec::MIX, Data::whole(mix_percent)),
        ]);
        let mut buffer = vec![0.0f32; RATE as usize];
        buffer[0] = 1.0;
        delay.apply(&mut buffer);
        let echo = (ECHO_QUARTERS * SECONDS_A_MINUTE / FIRST_TEMPO * RATE).round() as usize;
        let gain = crate::dsp::decibel_gain(crate::effects::multitap::ENTRY.gain_decibels);
        assert_eq!(buffer[0], gain as f32);
        assert!((buffer[echo] as f64 - level * mix * gain).abs() < EXACT, "{}", buffer[echo]);
    }
}
