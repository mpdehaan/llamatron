// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is heard of a sound input: a sound at its pitch, as long as it was played, always as long after it was captured,
//! whatever the two interfaces' rates and however their clocks differ; and sound that was lost, counted.

use std::f64::consts::TAU;

use super::captured_queue;
use super::slot::{HeardTime, InputClock, InputRates, InputSlot};
use crate::constants::audio::STEREO;
use crate::engine::span::SPAN;

/// The two common sample rates, in hertz.
const RATE_44: f64 = 44_100.0;
const RATE_48: f64 = 48_000.0;
/// The tone played into the input: its frequency and level; and when it starts and ends, in seconds, in a test that lasts
/// longer.
const TONE_HERTZ: f64 = 997.0;
const TONE_LEVEL: f64 = 0.5;
const TONE_FROM: f64 = 10.0;
const TONE_TO: f64 = 14.0;
const TEST_SECONDS: f64 = 15.0;
/// How long after it is captured a chunk's first frame arrives, and how long before it is heard a chunk is played.
const CAPTURE_LATENCY: f64 = 0.006;
const OUTPUT_LATENCY: f64 = 0.008;
/// The most a callback comes late, in seconds.
const LATENESS: f64 = 0.0005;
/// After how many callbacks their lateness repeats.
const LATENESS_CALLBACKS: i64 = 7;
/// The tone is on where it is louder than this share of its level; and the most its clicks may reach, as such a share.
const LEAST_LOUD: f64 = 0.25;
const MOST_CLICK: f64 = 0.01;
/// The nearest two notes' moments are told apart, in seconds.
const LEAST_HEARD_SECONDS: f64 = 0.001;
/// A hundredth of a half step, which no one hears, as a share of a frequency.
const ONE_CENT: f64 = 0.000_58;

/// Two interfaces, one captured from and one played through: their rates, and how many times faster than it says the
/// first runs.
#[derive(Clone, Copy, Debug)]
struct Interfaces {
    captured: f64,
    played: f64,
    speed: f64,
}

/// What is heard through a slot, its moment on the clock for each sample, and how many times sound was lost.
struct Heard {
    samples: Vec<f32>,
    rate: f64,
    dropouts: u64,
}

/// The tone at a moment.
fn tone(moment: f64) -> f32 {
    let is_on = (TONE_FROM..TONE_TO).contains(&moment);
    if is_on {
        (TONE_LEVEL * (TAU * TONE_HERTZ * moment).sin()) as f32
    } else {
        0.0
    }
}

/// Capture the tone through one interface and play it through the other, chunk by chunk as their clocks run, the
/// chunks captured between two moments lost.
fn heard_through(interfaces: Interfaces, lost: std::ops::Range<f64>) -> Heard {
    let Interfaces { captured, played, speed } = interfaces;
    let (mut writer, reader) = captured_queue([1.0, 1.0]);
    let state = reader.state.clone();
    let is_one_clock = captured == played && speed == 1.0;
    let clock = if is_one_clock { InputClock::OfOutput } else { InputClock::Own };
    let mut slot = InputSlot::new(reader, InputRates { captured, played, clock });
    let frame_seconds = 1.0 / (captured * speed);
    let ahead = OUTPUT_LATENCY + SPAN as f64 / played;
    let (mut captured_frames, mut played_frames) = (0_i64, 0_i64);
    let mut samples = Vec::new();
    while (played_frames as f64) < TEST_SECONDS * played {
        // Each callback comes late by its own amount, repeating.
        let callback = played_frames / SPAN as i64 % LATENESS_CALLBACKS;
        let late = LATENESS * callback as f64 / LATENESS_CALLBACKS as f64;
        let now = played_frames as f64 / played + late;
        loop {
            let start = captured_frames as f64 * frame_seconds;
            if start + CAPTURE_LATENCY > now {
                break;
            }
            let frame = |place: usize| [tone(start + place as f64 * frame_seconds); STEREO];
            if !lost.contains(&start) {
                writer.write((0..SPAN).map(frame), start, CAPTURE_LATENCY);
            }
            captured_frames += SPAN as i64;
        }
        let heard = HeardTime { sample: played_frames, at: now + OUTPUT_LATENCY, ahead };
        slot.work_out(played_frames, SPAN, heard);
        samples.extend_from_slice(slot.sides_mut(SPAN).0);
        played_frames += SPAN as i64;
    }
    Heard { samples, rate: played, dropouts: state.dropouts() }
}

impl Heard {
    /// The seconds the tone is heard from and to.
    fn tone_span(&self) -> (f64, f64) {
        let is_loud = |sample: &f32| f64::from(sample.abs()) > TONE_LEVEL * LEAST_LOUD;
        let first = self.samples.iter().position(is_loud).expect("the tone is heard");
        let last = self.samples.iter().rposition(is_loud).expect("the tone is heard");
        (first as f64 / self.rate, last as f64 / self.rate)
    }

    /// The tone's frequency, from where it crosses zero upward.
    fn hertz(&self) -> f64 {
        let (from, to) = self.tone_span();
        let (first, last) = ((from * self.rate) as usize + SPAN, (to * self.rate) as usize - SPAN);
        let crossing = |place: &usize| self.samples[*place] < 0.0 && self.samples[place + 1] >= 0.0;
        let at = |place: usize| {
            let (before, after) =
                (f64::from(self.samples[place]), f64::from(self.samples[place + 1]));
            place as f64 + before / (before - after)
        };
        let crossings: Vec<f64> = (first..last).filter(crossing).map(at).collect();
        let cycles = (crossings.len() - 1) as f64;
        cycles * self.rate / (crossings[crossings.len() - 1] - crossings[0])
    }

    /// The loudest step between two samples of the tone past the greatest a clean tone makes, as a share of its level.
    fn worst_click(&self) -> f64 {
        let (from, to) = self.tone_span();
        let tone =
            &self.samples[(from * self.rate) as usize + SPAN..(to * self.rate) as usize - SPAN];
        let greatest = TONE_LEVEL * TAU * TONE_HERTZ / self.rate;
        let steps = tone.iter().zip(&tone[1..]).map(|(one, next)| f64::from((next - one).abs()));
        (steps.fold(0.0, f64::max) - greatest).max(0.0) / TONE_LEVEL
    }
}

/// Every pair of interfaces a person may have: one for both ways; each rate into the other; and two of one rate, or of
/// two, whose clocks are apart by more than sound cards' are, either way.
fn every_pair() -> Vec<Interfaces> {
    let fast = 1.0003;
    let slow = 0.9997;
    [
        (RATE_48, RATE_48, 1.0),
        (RATE_44, RATE_44, 1.0),
        (RATE_44, RATE_48, 1.0),
        (RATE_48, RATE_44, 1.0),
        (RATE_48, RATE_48, fast),
        (RATE_48, RATE_48, slow),
        (RATE_44, RATE_48, fast),
        (RATE_48, RATE_44, slow),
    ]
    .map(|(captured, played, speed)| Interfaces { captured, played, speed })
    .to_vec()
}

#[test]
fn a_tone_is_heard_at_its_pitch_and_length_whatever_the_interfaces_rates_and_clocks() {
    for interfaces in every_pair() {
        let heard = heard_through(interfaces, 0.0..0.0);
        assert_eq!(heard.dropouts, 0, "{interfaces:?}");
        let hertz = heard.hertz();
        assert!((hertz / TONE_HERTZ - 1.0).abs() < ONE_CENT, "{interfaces:?}: {hertz}");
        let (from, to) = heard.tone_span();
        let error = (to - from) - (TONE_TO - TONE_FROM);
        assert!(error.abs() < LEAST_HEARD_SECONDS, "{interfaces:?}: {error}");
        assert!(heard.worst_click() < MOST_CLICK, "{interfaces:?}: {}", heard.worst_click());
    }
}

/// The time from a sound's capture to its being heard is the same at the end of a long play as at its start, so that a
/// synth stays in time with the built-in tracks.
#[test]
fn a_tone_is_heard_as_long_after_it_was_played_at_its_end_as_at_its_start() {
    for interfaces in every_pair() {
        let (from, to) = heard_through(interfaces, 0.0..0.0).tone_span();
        let (at_start, at_end) = (from - TONE_FROM, to - TONE_TO);
        assert!((at_start - at_end).abs() < LEAST_HEARD_SECONDS, "{interfaces:?}");
        let most = 0.03;
        assert!((0.0..most).contains(&at_start), "{interfaces:?}: {at_start}");
    }
}

/// Sound that is lost is counted, and what follows is heard at its time again.
#[test]
fn lost_sound_is_counted_and_what_follows_is_heard_in_time() {
    for interfaces in every_pair() {
        let (_, whole_end) = heard_through(interfaces, 0.0..0.0).tone_span();
        let (lost_from, lost_to) = (11.0, 11.02);
        let heard = heard_through(interfaces, lost_from..lost_to);
        assert!(heard.dropouts > 0, "{interfaces:?}");
        let (_, end) = heard.tone_span();
        assert!((end - whole_end).abs() < LEAST_HEARD_SECONDS, "{interfaces:?}: {end} {whole_end}");
    }
}
