// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What keeps the built-in synths safe for ears and speakers whatever a patch does, with no setting that turns it off
//! (../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md, section 14).
//!
//! An instrument's chunk that holds a number not finite, or a peak far past anything a patch makes, is a fault: the
//! instrument is silenced and set back to rest. The output's guard then finishes the whole mix, in order:
//!
//! - anything not finite becomes silence, and the band filters start again;
//! - an eighth-order high pass at 20 Hz takes out DC and subsonic movement, 50 dB and more under 10 Hz, and a
//!   second-order low pass at 18 kHz the ultrasonic hash;
//! - a limiter looking ahead within the chunk holds every sample under the ceiling, -3 dB of full scale, rising back at
//!   30 dB a second;
//! - a slow guard against sustained loudness: past -8 dBFS over about three seconds turns the whole down at 2 dB a second,
//!   by 12 dB at most, and back up at 1 dB a second;
//! - and a latch: three faults within a second, or the limiter pulling down 20 dB for half a second, fade the output to
//!   silence until the window's silence (Ctrl+T) clears it.

use llamatron_synthesis::dsp::{
    Biquad, BUTTERWORTH_EIGHT_Q, BUTTERWORTH_Q, CEILING, DECIBELS_A_DECADE, DECIBEL_BASE,
    HIGHEST_SHARE, MOST_FRAMES,
};

pub(crate) const RUNAWAY: f32 = 16.0;
const LOWEST_KEPT: f64 = 20.0;
const HIGHEST_KEPT: f64 = 18000.0;
const RELEASE_DB_PER_SECOND: f64 = 30.0;
const LOUDNESS_SECONDS: f64 = 3.0;
const LOUDEST: f64 = 0.158_489_319_246_111_35;
const TURN_DOWN_DB_PER_SECOND: f64 = 2.0;
const TURN_UP_DB_PER_SECOND: f64 = 1.0;
const MOST_TURNED_DOWN_DB: f64 = 12.0;
const FAULTS_TO_LATCH: usize = 3;
const FAULT_WINDOW_SECONDS: f64 = 1.0;
const HARD_LIMITING_DB: f64 = 20.0;
const HARD_LIMITING_SECONDS: f64 = 0.5;
const UNMUTE_SECONDS: f64 = 0.05;
/// The guard's filter's sections, the high pass's four and the low pass's one, and the quietest level it reads, so that
/// silence divides by nothing.
const SECTIONS: usize = BUTTERWORTH_EIGHT_Q.len() + 1;
const QUIETEST: f64 = 1e-12;

/// Whether an instrument's chunk is a fault: a number not finite, or far louder than any patch makes.
pub(crate) fn is_runaway(buffer: &[f32]) -> bool {
    buffer.iter().any(|sample| !sample.is_finite() || sample.abs() > RUNAWAY)
}

/// A gain's decibels, a silent gain's held at the quietest the guard reads.
fn decibels(gain: f64) -> f64 {
    DECIBELS_A_DECADE * gain.max(QUIETEST).log10()
}

/// A gain of some decibels.
fn gain_of(decibels: f64) -> f64 {
    DECIBEL_BASE.powf(decibels / DECIBELS_A_DECADE)
}

/// The output's guard.
pub(crate) struct OutputGuard {
    sections: [Biquad; SECTIONS],
    gain: f64,
    loudness: f64,
    turned: f64,
    muted: bool,
    unmuting: f64,
    fault_times: [f64; FAULTS_TO_LATCH],
    fault_count: usize,
    hard_for: usize,
    played: usize,
    rate: f64,
    pub(crate) faults: u64,
    ahead: Vec<f64>,
    work: Vec<f64>,
}

impl OutputGuard {
    pub(crate) fn new(rate: f64) -> OutputGuard {
        let [first, second, third, fourth] =
            BUTTERWORTH_EIGHT_Q.map(|quality| Biquad::high_pass(LOWEST_KEPT, quality, rate));
        let ultrasonic =
            Biquad::low_pass(HIGHEST_KEPT.min(HIGHEST_SHARE * rate), BUTTERWORTH_Q, rate);
        let sections = [first, second, third, fourth, ultrasonic];
        OutputGuard {
            sections,
            gain: 1.0,
            loudness: 0.0,
            turned: 1.0,
            muted: false,
            unmuting: 1.0,
            fault_times: [f64::NEG_INFINITY; FAULTS_TO_LATCH],
            fault_count: 0,
            hard_for: 0,
            played: 0,
            rate,
            faults: 0,
            ahead: vec![0.0; MOST_FRAMES],
            work: vec![0.0; MOST_FRAMES],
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

    /// Make a chunk of the mix safe, in place.
    pub(crate) fn guard(&mut self, mix: &mut [f32]) {
        let count = mix.len().min(MOST_FRAMES);
        self.played += count;
        if mix.iter().any(|sample| !sample.is_finite()) {
            self.fault();
            mix.fill(0.0);
            for section in self.sections.iter_mut() {
                section.reset();
            }
        }
        for place in 0..count {
            let mut sample = mix[place] as f64;
            for section in self.sections.iter_mut() {
                sample = section.process(sample);
            }
            self.work[place] = sample;
        }
        for section in self.sections.iter_mut() {
            section.flush();
        }
        self.limit(count);
        self.hold_down(count);
        for (sample, guarded) in mix[..count].iter_mut().zip(&self.work[..count]) {
            *sample = *guarded as f32;
        }
        self.latch(&mut mix[..count]);
    }

    /// Hold the chunk under the ceiling: each sample's gain at most what every later peak of the chunk needs, ramped from
    /// the last chunk's gain and rising back in decibels.
    fn limit(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        let peak = self.work[..count].iter().fold(0.0_f64, |most, sample| most.max(sample.abs()));
        if self.gain >= 1.0 && peak <= CEILING {
            self.hard_for = 0;
            return;
        }
        let mut lowest = 1.0_f64;
        for place in (0..count).rev() {
            lowest = lowest.min((CEILING / self.work[place].abs().max(QUIETEST)).min(1.0));
            self.ahead[place] = lowest;
        }
        let released = self.gain * gain_of(RELEASE_DB_PER_SECOND * count as f64 / self.rate);
        let end = 1.0_f64.min(released).min(self.ahead[count - 1]);
        let mut least = 1.0_f64;
        for place in 0..count {
            let ramp = if count > 1 {
                self.gain + (end - self.gain) * place as f64 / (count - 1) as f64
            } else {
                end
            };
            let gain = ramp.min(self.ahead[place]);
            least = least.min(gain);
            self.work[place] *= gain;
            if place == count - 1 {
                self.gain = gain;
            }
        }
        if decibels(least) < -HARD_LIMITING_DB {
            self.hard_for += count;
            if self.hard_for as f64 >= HARD_LIMITING_SECONDS * self.rate {
                self.muted = true;
            }
        } else {
            self.hard_for = 0;
        }
    }

    /// Turn the chunk down slowly while it has stayed far louder than music does.
    fn hold_down(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        let power =
            self.work[..count].iter().map(|sample| sample * sample).sum::<f64>() / count as f64;
        self.loudness += (1.0 - (-(count as f64) / (LOUDNESS_SECONDS * self.rate)).exp())
            * (power - self.loudness);
        let seconds = count as f64 / self.rate;
        let before = self.turned;
        if self.loudness > LOUDEST {
            self.turned = gain_of(-MOST_TURNED_DOWN_DB)
                .max(self.turned * gain_of(-TURN_DOWN_DB_PER_SECOND * seconds));
        } else if self.turned < 1.0 {
            self.turned = 1.0_f64.min(self.turned * gain_of(TURN_UP_DB_PER_SECOND * seconds));
        }
        if before == 1.0 && self.turned == 1.0 {
            return;
        }
        for place in 0..count {
            self.work[place] *= before + (self.turned - before) * place as f64 / count as f64;
        }
    }

    /// Fade the chunk to silence while the latch holds, and back in once cleared.
    fn latch(&mut self, mix: &mut [f32]) {
        let count = mix.len();
        if count == 0 {
            return;
        }
        if self.muted {
            let from = self.unmuting;
            for (place, sample) in mix.iter_mut().enumerate() {
                *sample *= (from * (1.0 - place as f64 / count as f64)) as f32;
            }
            self.unmuting = 0.0;
        } else if self.unmuting < 1.0 {
            let from = self.unmuting;
            let after = 1.0_f64.min(from + count as f64 / (UNMUTE_SECONDS * self.rate));
            for (place, sample) in mix.iter_mut().enumerate() {
                *sample *= (from + (after - from) * place as f64 / count as f64) as f32;
            }
            self.unmuting = after;
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::dsp::testing::speaker_limits::{SpeakerBreach, SpeakerLimit};
    use llamatron_synthesis::dsp::testing::{sine, RATE, SECOND};

    use super::*;

    /// The chunk the tests guard at a time, in samples, and how long each hostile signal is fed in, in samples.
    const CHUNK: usize = 128;
    const FED: usize = 4 * SECOND;

    /// A signal fed through a fresh guard a chunk at a time, as the engine feeds it: what comes out.
    fn guarded(signal: impl Fn(usize) -> f64) -> Vec<f32> {
        let mut guard = OutputGuard::new(RATE);
        let mut out = Vec::with_capacity(FED);
        for start in (0..FED).step_by(CHUNK) {
            let mut mix: Vec<f32> =
                (start..start + CHUNK).map(|place| signal(place) as f32).collect();
            guard.guard(&mut mix);
            out.extend_from_slice(&mix);
        }
        out
    }

    /// What a guarded signal measures past the limits: nothing where it keeps to them.
    fn breaches(out: &[f32], limits: &[SpeakerLimit]) -> Vec<SpeakerBreach> {
        limits.iter().filter_map(|limit| limit.breach(out, RATE)).collect()
    }

    /// A square four times full scale at 480 Hz comes out with no sample over the ceiling, -3 dB of full scale, and no
    /// point between its samples over -1 dB.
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

    /// A loud 7 Hz movement, and a 16 Hz one, each under a 60 Hz tone as loud, come out with the energy under 10 Hz at
    /// least 50 dB under the whole: the 7 Hz a speaker's cone follows, unheard, and the 16 Hz an octave under the
    /// lowest note's.
    #[test]
    fn subsonic_movement_under_a_tone_comes_out_50_db_under_it() {
        let (tone, level) = (60.0, 0.25);
        let lows = [7.0, 16.0];
        for low in lows {
            let out = guarded(|place| sine(low, level, place) + sine(tone, level, place));
            assert_eq!(breaches(&out, &[SpeakerLimit::Subsonic]), Vec::new(), "{low} Hz");
        }
    }

    /// A step of DC half a percent of full scale, a second in, comes out with its mean under a tenth of a percent.
    #[test]
    fn a_step_of_dc_comes_out_with_no_steady_level() {
        let (step, at) = (0.005, SECOND);
        let out = guarded(|place| if place < at { 0.0 } else { step });
        assert_eq!(breaches(&out, &[SpeakerLimit::SteadyLevel]), Vec::new());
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

    /// A sample that is not a number comes out as silence.
    #[test]
    fn a_number_not_finite_becomes_silence() {
        let mut guard = OutputGuard::new(RATE);
        let mut mix = vec![f32::NAN; CHUNK];
        guard.guard(&mut mix);
        assert!(mix.iter().all(|sample| *sample == 0.0));
    }
}
