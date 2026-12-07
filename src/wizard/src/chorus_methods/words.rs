// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus written words first (Pattison, *Writing Better Lyrics*; Perricone, *Melody in Songwriting*): an imagined
//! title's stresses set the rhythm, each stressed syllable on a strong beat or pushed an eighth ahead of it, the
//! unstressed ones as pickups before it, and the last stress the title's main word on the long goal note; the notes
//! then approach the goal by step. The lines are a period: the hook, the same words answering open, the hook, and the
//! same words closing home.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{eighths, TuneNote};

use crate::chorus_methods::lines::{chorus_of, end, home_step, settle_strong, Ending, LINE_TICKS};

/// Imagined titles' syllables, each stressed or not, the last stress the main word.
const TITLES: [&[bool]; 5] = [
    &[true, false, false, true],
    &[false, true, false, true],
    &[true, false, true],
    &[false, false, true, false, true],
    &[false, true, false, false, true],
];
/// Where each stress falls in the line, in eighths: beat 1 and beat 3 of the first bar, then the second bar's first
/// beat for the main word.
const STRESS_PLACES: [usize; 3] = [0, 4, 8];
/// The share of stresses but the main word pushed an eighth ahead of their beat.
const PUSH_SHARE: f64 = 0.4;
/// The degrees the goal note may be, and the side it is approached from, in scale steps.
const GOAL_DEGREES: [i64; 2] = [3, 5];
const APPROACHES: [i64; 2] = [-1, 1];

pub fn chorus(chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let title = TITLES[generator.choice_place(TITLES.len())];
    let rhythm = rhythm_of(title, generator);
    let goal = home_step(*generator.choice(&GOAL_DEGREES));
    let approach = *generator.choice(&APPROACHES);
    let hook = sung(&rhythm, goal, approach);
    let mut answer = hook.clone();
    end(&mut answer, Ending::Open);
    let mut closing = hook.clone();
    end(&mut closing, Ending::Closed);
    let mut notes = chorus_of(&[hook.clone(), answer, hook, closing]);
    settle_strong(&mut notes, chords);
    notes
}

/// Each syllable's start and length in ticks, worked out in eighths: a stress at its place, pushed or not, the unstressed syllables the
/// eighths just before the stress they lead to, and the main word held to the line's end.
fn rhythm_of(title: &[bool], generator: &mut MersenneTwister) -> Vec<(usize, usize)> {
    let stresses = title.iter().filter(|stressed| **stressed).count();
    let places = &STRESS_PLACES[STRESS_PLACES.len().saturating_sub(stresses)..];
    let mut starts = Vec::new();
    let mut stress = 0;
    let mut pickups = 0;
    for stressed in title {
        if !*stressed {
            pickups += 1;
            continue;
        }
        let pushed = stress + 1 < places.len() && generator.random() < PUSH_SHARE;
        let at = places
            .get(stress)
            .copied()
            .unwrap_or(0)
            .saturating_sub(usize::from(pushed));
        starts.extend((1..=pickups).rev().map(|before| at.saturating_sub(before)));
        starts.push(at);
        stress += 1;
        pickups = 0;
    }
    let ticks: Vec<usize> = starts.iter().map(|start| eighths(*start)).collect();
    lengths_of(&ticks)
}

/// Each start with its length: until the next start, and the last to the line's end.
fn lengths_of(starts: &[usize]) -> Vec<(usize, usize)> {
    let ends = starts.iter().skip(1).copied().chain([LINE_TICKS]);
    starts
        .iter()
        .zip(ends)
        .map(|(start, end)| (*start, end.saturating_sub(*start).max(1)))
        .collect()
}

/// The syllables sung toward the goal: the last on the goal, each before it a step further from the goal on the
/// approach's side, so that the line closes in on the main word.
fn sung(rhythm: &[(usize, usize)], goal: i64, approach: i64) -> Vec<TuneNote> {
    let last = rhythm.len().saturating_sub(1);
    rhythm
        .iter()
        .enumerate()
        .map(|(place, (start, length))| TuneNote {
            start: *start,
            length: *length,
            step: goal + approach * (last - place) as i64,
        })
        .collect()
}
