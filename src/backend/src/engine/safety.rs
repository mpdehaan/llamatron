// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What keeps the built-in synths safe for ears and speakers whatever a patch does, with no setting that turns it off
//! (../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md, section 14).
//!
//! An instrument's chunk that holds a number not finite, or a peak far past anything a patch makes, is a fault: the
//! instrument is silenced and set back to rest. The output's guard then finishes the whole mix, both sides together, in
//! order:
//!
//! - anything not finite becomes silence, and the band filters start again;
//! - the mix is turned down 6 dB (`HEADROOM`), so that the limiter has little to do;
//! - a second-order Butterworth high pass at 14.5 Hz takes out DC and rumble, 12 dB an octave, half a decibel down at
//!   25 Hz: steep enough for the rumble, and gentle enough that its shift of timing raises a bass note's peaks little,
//!   where a steeper one raises them more; and a second-order low pass at 18 kHz takes the ultrasonic hash;
//! - a limiter (limiter.rs) keeps every sample of both sides under one ceiling, by one gain;
//! - and a latch: three faults within a second, or the limiter pulling down 20 dB for half a second, fade the output to
//!   silence until the window's silence (Ctrl+T) clears it.

use llamatron_synthesis::dsp::{decibel_gain, Biquad, BUTTERWORTH_Q, HIGHEST_SHARE, MOST_FRAMES};

use super::limiter::Limiter;
use crate::constants::audio::{HEADROOM, STEREO};

pub(crate) const RUNAWAY: f32 = 16.0;
const RUMBLE_HERTZ: f64 = 14.5;
const HIGHEST_KEPT: f64 = 18000.0;
const FAULTS_TO_LATCH: usize = 3;
const FAULT_WINDOW_SECONDS: f64 = 1.0;
const HARD_LIMITING_DB: f64 = 20.0;
const HARD_LIMITING_SECONDS: f64 = 0.5;
const UNMUTE_SECONDS: f64 = 0.05;
/// A side's filter's sections, the high pass's and the low pass's.
const SECTIONS: usize = 2;

/// Whether an instrument's chunk is a fault: a number not finite, or far louder than any patch makes.
pub(crate) fn is_runaway(buffer: &[f32]) -> bool {
    buffer.iter().any(|sample| !sample.is_finite() || sample.abs() > RUNAWAY)
}

/// One side of the mix on its way out: its band filters, and the chunk being made safe.
struct GuardedSide {
    sections: [Biquad; SECTIONS],
    work: Vec<f64>,
}

impl GuardedSide {
    fn new(rate: f64) -> GuardedSide {
        let ultrasonic = HIGHEST_KEPT.min(HIGHEST_SHARE * rate);
        GuardedSide {
            sections: [
                Biquad::high_pass(RUMBLE_HERTZ, BUTTERWORTH_Q, rate),
                Biquad::low_pass(ultrasonic, BUTTERWORTH_Q, rate),
            ],
            work: vec![0.0; MOST_FRAMES],
        }
    }

    /// The band filters back at rest.
    fn reset(&mut self) {
        for section in &mut self.sections {
            section.reset();
        }
    }

    /// Take a chunk of the mix in, turned down to its headroom and through the band filters.
    fn take(&mut self, mix: &[f32]) {
        for (sample, played) in self.work.iter_mut().zip(mix) {
            let turned_down = f64::from(*played) * HEADROOM;
            *sample = self
                .sections
                .iter_mut()
                .fold(turned_down, |sample, section| section.process(sample));
        }
        for section in &mut self.sections {
            section.flush();
        }
    }
}

/// The output's guard.
pub(crate) struct OutputGuard {
    sides: [GuardedSide; STEREO],
    limiter: Limiter,
    muted: bool,
    unmuting: f64,
    fault_times: [f64; FAULTS_TO_LATCH],
    fault_count: usize,
    hard_for: usize,
    played: usize,
    rate: f64,
    pub(crate) faults: u64,
}

impl OutputGuard {
    pub(crate) fn new(rate: f64) -> OutputGuard {
        OutputGuard {
            sides: [GuardedSide::new(rate), GuardedSide::new(rate)],
            limiter: Limiter::new(rate),
            muted: false,
            unmuting: 1.0,
            fault_times: [f64::NEG_INFINITY; FAULTS_TO_LATCH],
            fault_count: 0,
            hard_for: 0,
            played: 0,
            rate,
            faults: 0,
        }
    }

    pub(crate) fn is_muted(&self) -> bool {
        self.muted
    }

    /// Clear the latch, as the window's silence does: the output fades back in.
    pub(crate) fn clear(&mut self) {
        if self.muted {
            self.muted = false;
            self.unmuting = 0.0;
        }
        self.fault_times = [f64::NEG_INFINITY; FAULTS_TO_LATCH];
        self.hard_for = 0;
    }

    /// Count a fault; enough of them close together latch the output silent.
    pub(crate) fn fault(&mut self) {
        self.faults += 1;
        let now = self.played as f64 / self.rate;
        self.fault_times[self.fault_count % FAULTS_TO_LATCH] = now;
        self.fault_count += 1;
        if self.fault_times.iter().all(|time| now - time < FAULT_WINDOW_SECONDS) {
            self.muted = true;
        }
    }

    /// Make a chunk of the mix safe, its two sides in place.
    pub(crate) fn guard(&mut self, left: &mut [f32], right: &mut [f32]) {
        let count = left.len().min(right.len()).min(MOST_FRAMES);
        let mut mix = [&mut left[..count], &mut right[..count]];
        self.played += count;
        if mix.iter().any(|side| side.iter().any(|sample| !sample.is_finite())) {
            self.fault();
            for (side, played) in self.sides.iter_mut().zip(&mut mix) {
                side.reset();
                played.fill(0.0);
            }
        }
        for (side, played) in self.sides.iter_mut().zip(&mix) {
            side.take(played);
        }
        let least = self.limiter.limit(self.sides.each_mut().map(|side| &mut side.work[..count]));
        self.watch_hard_limiting(least, count);
        let fade = self.latch_fade(count);
        for (side, played) in self.sides.iter().zip(&mut mix) {
            for (place, (sample, guarded)) in played.iter_mut().zip(&side.work).enumerate() {
                *sample = (guarded * fade.gain_at(place)) as f32;
            }
        }
    }

    /// Latch the output silent once the limiter has pulled down hard, chunk after chunk, for too long: by the least
    /// gain of a chunk and its samples.
    fn watch_hard_limiting(&mut self, least: f64, count: usize) {
        if least >= decibel_gain(-HARD_LIMITING_DB) {
            self.hard_for = 0;
            return;
        }
        self.hard_for += count;
        if self.hard_for as f64 >= HARD_LIMITING_SECONDS * self.rate {
            self.muted = true;
        }
    }

    /// How a chunk of some samples fades: to silence while the latch is set, and back in once it is cleared.
    fn latch_fade(&mut self, count: usize) -> LatchFade {
        let from = self.unmuting;
        let step = 1.0 / (UNMUTE_SECONDS * self.rate);
        self.unmuting = if self.muted { 0.0 } else { (from + count as f64 * step).min(1.0) };
        LatchFade { from, step: (self.unmuting - from) / count.max(1) as f64 }
    }
}

/// The latch's gain through a chunk: where it starts, and how much it moves a sample.
struct LatchFade {
    from: f64,
    step: f64,
}

impl LatchFade {
    fn gain_at(&self, place: usize) -> f64 {
        self.from + self.step * place as f64
    }
}

#[cfg(test)]
mod tests {
    use llamatron_math::constants::units::PAIR;
    use llamatron_synthesis::dsp::testing::speaker_limits::{SpeakerBreach, SpeakerLimit};
    use llamatron_synthesis::dsp::testing::{decibels, rms, sine, RATE, SECOND};

    use super::super::limiter::CEILING;
    use super::*;

    /// The chunk the tests guard at a time, in samples, and how long each signal is fed in, in samples.
    const CHUNK: usize = 128;
    const FED: usize = 4 * SECOND;
    /// A level the limiter leaves alone.
    const LEVEL: f64 = 0.25;

    /// A signal fed to both sides of a fresh guard a chunk at a time, as the engine feeds it: what comes out of one.
    fn guarded(signal: impl Fn(usize) -> f64) -> Vec<f32> {
        let mut guard = OutputGuard::new(RATE);
        let mut out = Vec::with_capacity(FED);
        for start in (0..FED).step_by(CHUNK) {
            let mut left: Vec<f32> =
                (start..start + CHUNK).map(|place| signal(place) as f32).collect();
            let mut right = left.clone();
            guard.guard(&mut left, &mut right);
            out.extend_from_slice(&left);
        }
        out
    }

    /// The loudest sample of a signal once it has settled, a second in.
    fn settled_peak(samples: impl Iterator<Item = f64>) -> f64 {
        samples.skip(SECOND).fold(0.0, |most, sample| most.max(sample.abs()))
    }

    /// How far a tone's level comes out from the headroom's, once it has settled, in decibels.
    fn tone_change(hertz: f64) -> f64 {
        let out = guarded(|place| sine(hertz, LEVEL, place)).split_off(SECOND);
        let fed: Vec<f32> = (SECOND..FED).map(|place| sine(hertz, LEVEL, place) as f32).collect();
        decibels(rms(&out) / (HEADROOM * rms(&fed)))
    }

    /// What a guarded signal measures past the limits: nothing where it keeps to them.
    fn breaches(out: &[f32], limits: &[SpeakerLimit]) -> Vec<SpeakerBreach> {
        limits.iter().filter_map(|limit| limit.breach(out, RATE)).collect()
    }

    /// The harmonics of a bass note under the ultrasonic low pass, which leaves their timing alone.
    fn bass_wave(hertz: f64, level_of: impl Fn(usize) -> f64) -> impl Fn(usize) -> f64 {
        let highest_hertz = 4000.0;
        let harmonics = (highest_hertz / hertz) as usize;
        let level = 0.2;
        move |place| {
            (1..=harmonics)
                .map(|number| sine(hertz * number as f64, level * level_of(number), place))
                .sum()
        }
    }

    /// A square four times full scale at 480 Hz comes out with no sample over the ceiling, and no point between its
    /// samples past the limit.
    #[test]
    fn a_square_past_full_scale_comes_out_under_the_ceiling() {
        let (half_cycle, halves, level, exact) = (50, 2, 4.0, 1e-6);
        let out = guarded(
            |place| if (place / half_cycle).is_multiple_of(halves) { level } else { -level },
        );
        let most = out.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
        assert!(f64::from(most) <= CEILING + exact, "{most}");
        assert_eq!(breaches(&out, &[SpeakerLimit::TruePeak]), Vec::new());
    }

    /// Two outputs at their loudest, a song's and the keys', which the computer adds together, stay within full scale.
    #[test]
    fn a_song_and_the_keys_at_their_loudest_add_up_within_full_scale() {
        let (song_hertz, keys_hertz, level) = (110.0, 440.0, 4.0);
        let song = guarded(|place| sine(song_hertz, level, place));
        let keys = guarded(|place| sine(keys_hertz, level, place));
        let most = song
            .iter()
            .zip(&keys)
            .fold(0.0_f32, |most, (song, keys)| most.max(song.abs() + keys.abs()));
        assert!(most <= 1.0, "{most}");
    }

    /// The peak of a saw and of a square at C2 comes out raised by less than 3 dB and 4.5 dB over the headroom's level.
    #[test]
    fn a_bass_notes_peak_is_raised_little() {
        let hertz = 65.41;
        let (saw_most, square_most) = (3.0, 4.5);
        let rise = |wave: &dyn Fn(usize) -> f64| {
            let out = settled_peak(guarded(wave).iter().map(|sample| f64::from(*sample)));
            decibels(out / (HEADROOM * settled_peak((0..FED).map(wave))))
        };
        let saw = rise(&bass_wave(hertz, |number| 1.0 / number as f64));
        let odd_alone =
            |number: usize| if number.is_multiple_of(PAIR) { 0.0 } else { 1.0 / number as f64 };
        let square = rise(&bass_wave(hertz, odd_alone));
        assert!(saw < saw_most, "the saw's peak rises {saw} dB");
        assert!(square < square_most, "the square's peak rises {square} dB");
    }

    /// Bass comes out as loud as it goes in: from 25 Hz up within half a decibel of the headroom's level, and at 20 Hz
    /// no more than 1.5 dB under it.
    #[test]
    fn bass_comes_out_at_its_level() {
        let (deepest, near) = (20.0, 1.5);
        let change = tone_change(deepest);
        assert!(change.abs() < near, "{change} dB at {deepest} Hz");
        let (bass, half) = ([25.0, 30.0, 40.0, 60.0, 100.0], 0.5);
        for hertz in bass {
            let change = tone_change(hertz);
            assert!(change.abs() < half, "{change} dB at {hertz} Hz");
        }
    }

    /// Rumble comes out turned down 12 dB an octave under the corner, 12 dB at 7 Hz and 33 dB at 2 Hz, so that a slow
    /// 2 Hz movement half as loud as the tone over it is within the limit.
    #[test]
    fn rumble_under_a_tone_is_taken_out() {
        let (rumble, least_cut, slow, slow_cut) = (7.0, 12.0, 2.0, 33.0);
        for (low, least_cut) in [(rumble, least_cut), (slow, slow_cut)] {
            let change = tone_change(low);
            assert!(change < -least_cut, "{low} Hz comes out {change} dB");
        }
        let (tone, half) = (60.0, 0.5);
        let moved = |place| sine(slow, half * LEVEL, place) + sine(tone, LEVEL, place);
        assert_eq!(breaches(&guarded(moved), &[SpeakerLimit::Subsonic]), Vec::new());
    }

    /// A step of DC half a percent of full scale, a second in, and a steady level of full scale, come out with no steady
    /// level.
    #[test]
    fn dc_comes_out_as_no_steady_level() {
        let (step, at) = (0.005, SECOND);
        let stepped = guarded(|place| if place < at { 0.0 } else { step });
        assert_eq!(breaches(&stepped, &[SpeakerLimit::SteadyLevel]), Vec::new());
        let steady = guarded(|_| 1.0).split_off(SECOND);
        assert_eq!(breaches(&steady, &[SpeakerLimit::SteadyLevel]), Vec::new());
    }

    /// Three faults within a second latch the output, muted until cleared.
    #[test]
    fn three_faults_within_a_second_latch_the_output_until_cleared() {
        let mut guard = OutputGuard::new(RATE);
        for _ in 0..FAULTS_TO_LATCH {
            guard.fault();
        }
        assert!(guard.is_muted());
        guard.clear();
        assert!(!guard.is_muted());
    }

    /// A mix that stays a hundred times past full scale fades to silence within a second and stays silent.
    #[test]
    fn a_mix_that_stays_far_too_loud_is_silenced() {
        let (hertz, level) = (440.0, 100.0);
        let out = guarded(|place| sine(hertz, level, place));
        assert!(out[SECOND..].iter().all(|sample| *sample == 0.0));
    }

    /// A sample that is not a number, at one side, comes out as silence at both.
    #[test]
    fn a_number_not_finite_becomes_silence() {
        let mut guard = OutputGuard::new(RATE);
        let (mut left, mut right) = (vec![f32::NAN; CHUNK], vec![1.0; CHUNK]);
        guard.guard(&mut left, &mut right);
        assert!(left.iter().chain(&right).all(|sample| *sample == 0.0));
    }
}
