// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Spoken pitch: a line's speaking melody around its note, by Fujisaki's model, one phrase command at the line's start
//! and an accent over each stressed vowel (`../llamatron_designs/notes/synthesis/SPEECH.md` 4.4), as half steps from the note for
//! each of the line's frames.

use super::frames::{Frame, FRAME_LENGTH};
use super::stress::Stress;

/// The phrase command's and the accents' amplitudes, a question's last accent's, and the model's time constants a
/// second and the accent's ceiling (SPEECH.md 4.4).
const PHRASE_AMPLITUDE: f64 = 0.5;
const ACCENT_AMPLITUDE: f64 = 0.3;
const QUESTION_AMPLITUDE: f64 = 0.5;
const PHRASE_RATE: f64 = 3.0;
const ACCENT_RATE: f64 = 20.0;
const ACCENT_CEILING: f64 = 0.9;
const MILLISECONDS: f64 = 1000.0;
const SEMITONES_AN_OCTAVE: f64 = 12.0;
/// How many of a question's last frames its last accent lifts: its final syllable, about 150 ms.
const QUESTION_FRAMES: usize = 30;

/// An accent command: from its frame to the frame after its end, and its amplitude.
struct Accent {
    start: f64,
    end: f64,
    amplitude: f64,
}

/// Each frame's pitch, in half steps from the note: the phrase component less its mean, so the line is centered on the
/// note, and the accents; a question ends rising.
pub(super) fn spoken_pitch(frames: &[Frame], is_question: bool) -> Vec<f64> {
    let seconds = |frame: usize| frame as f64 * f64::from(FRAME_LENGTH) / MILLISECONDS;
    let mut accents = stressed_runs(frames, &seconds);
    if is_question && !frames.is_empty() {
        let start = seconds(frames.len().saturating_sub(QUESTION_FRAMES));
        accents.push(Accent { start, end: seconds(frames.len()), amplitude: QUESTION_AMPLITUDE });
    }
    let phrase: Vec<f64> =
        (0..frames.len()).map(|frame| PHRASE_AMPLITUDE * phrase_response(seconds(frame))).collect();
    let mean = phrase.iter().sum::<f64>() / phrase.len().max(1) as f64;
    phrase
        .iter()
        .enumerate()
        .map(|(frame, phrase)| {
            let time = seconds(frame);
            let lift: f64 = accents
                .iter()
                .map(|accent| {
                    accent.amplitude
                        * (accent_response(time - accent.start)
                            - accent_response(time - accent.end))
                })
                .sum();
            (phrase - mean + lift) * SEMITONES_AN_OCTAVE / std::f64::consts::LN_2
        })
        .collect()
}

/// The runs of frames of a stressed sound, each an accent.
fn stressed_runs(frames: &[Frame], seconds: &dyn Fn(usize) -> f64) -> Vec<Accent> {
    let mut accents = Vec::new();
    let mut start = None;
    for (at, frame) in frames.iter().enumerate() {
        let is_stressed = frame.stress == Stress::Stressed && frame.source.is_voiced();
        match (is_stressed, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                accents.push(Accent {
                    start: seconds(from),
                    end: seconds(at),
                    amplitude: ACCENT_AMPLITUDE,
                });
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        accents.push(Accent {
            start: seconds(from),
            end: seconds(frames.len()),
            amplitude: ACCENT_AMPLITUDE,
        });
    }
    accents
}

/// The phrase command's response: a rise and a slow fall.
fn phrase_response(time: f64) -> f64 {
    if time < 0.0 {
        return 0.0;
    }
    PHRASE_RATE * PHRASE_RATE * time * (-PHRASE_RATE * time).exp()
}

/// An accent command's step response: a smooth rise to its ceiling.
fn accent_response(time: f64) -> f64 {
    if time < 0.0 {
        return 0.0;
    }
    (1.0 - (1.0 + ACCENT_RATE * time) * (-ACCENT_RATE * time).exp()).min(ACCENT_CEILING)
}
