// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An envelope drawn: one note struck from rest at full velocity, played by the envelope's own code and read at even
//! times through each of its stages, so that a picture of it shows only what plays.

use crate::synth::envelopes::NoteTime;

/// The levels read across each stage, its ends included.
const LEVELS_A_STAGE: usize = 48;
/// The level at which a falling stage is drawn as over: -60 dB, as the stages' own times are reckoned.
pub(crate) const FADED: f64 = 1e-3;
/// The first step a stage's end is looked for at, and the longest a stage is drawn, in seconds.
const FIRST_STEP: f64 = 0.001;
const LONGEST_STAGE: f64 = 60.0;
/// The halvings that find a stage's end between two steps.
const HALVINGS: usize = 24;

/// What the key is doing through a stage: held while the level moves, held while it stays (the sustain), or let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotePart {
    Held,
    Sustained,
    Released,
}

/// One stage of a drawn note: what the key does through it, how long it lasts in seconds (none for a sustain, which
/// lasts as long as the key is held), and its levels read at even times across it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub part: NotePart,
    pub seconds: f64,
    pub levels: Vec<f64>,
}

/// A note's stages, each its part and length, read from a level at a time into the note; the key is let go where the
/// first released stage starts, or never. A stage that moves for no time, such as a Hold of nothing, is left out.
pub(crate) fn drawn(
    lengths: &[(NotePart, f64)],
    mut level: impl FnMut(NoteTime) -> f64,
) -> Vec<Stage> {
    let is_released = |part: &NotePart| *part == NotePart::Released;
    let before_release = lengths.iter().take_while(|(part, _)| !is_released(part));
    let held: f64 = before_release.map(|(_, seconds)| seconds).sum();
    let released = lengths.iter().any(|(part, _)| is_released(part)).then_some(held);
    let lasting_stages =
        lengths.iter().filter(|(part, seconds)| *seconds > 0.0 || *part == NotePart::Sustained);
    let mut start = 0.0;
    let mut stages = Vec::new();
    for &(part, seconds) in lasting_stages {
        let last = (LEVELS_A_STAGE - 1) as f64;
        let levels = (0..LEVELS_A_STAGE)
            .map(|step| level(NoteTime { age: start + seconds * step as f64 / last, released }))
            .collect();
        stages.push(Stage { part, seconds, levels });
        start += seconds;
    }
    stages
}

/// How long after a start a stage lasts until it is over, by doubling steps and then halving between the last two;
/// at most the longest stage drawn.
pub(crate) fn lasting(start: f64, mut is_over: impl FnMut(f64) -> bool) -> f64 {
    let mut short = 0.0;
    let mut long = FIRST_STEP;
    while long < LONGEST_STAGE && !is_over(start + long) {
        short = long;
        long *= 2.0;
    }
    let long = long.min(LONGEST_STAGE);
    let (mut short, mut long) = (short, long);
    for _ in 0..HALVINGS {
        let middle = (short + long) / 2.0;
        if is_over(start + middle) {
            long = middle;
        } else {
            short = middle;
        }
    }
    long
}
