// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The grid a subgenre's band and drums play on (WIZ-26.19): eighths, sixteenths, or eighth triplets, three to a beat,
//! for a shuffle or a twelve-eight. A bar written in eighths is placed on the grid: on sixteenths each eighth falls on
//! every other step; on triplets a beat's first eighth falls on its first triplet and its "and" on its third, so that
//! a pair of eighths plays long and short, as a shuffle swings. A bar written on another grid is placed by time, a
//! stroke between this grid's steps left out.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_music_theory::tune::TICKS_IN_AN_EIGHTH;
use llamatron_strings::labels;

use crate::subgenre::{EIGHTHS_IN_A_BAR, TICKS_IN_A_BAR};
use crate::touch::{Touch, TouchBar};

/// The grid a style plays on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RhythmGrid {
    Eighths,
    Sixteenths,
    Triplets,
}

/// Every grid, in the order a person picks among them, each by the name a person sees.
impl ClosedSet for RhythmGrid {
    const ALL: &'static [RhythmGrid] =
        &[RhythmGrid::Eighths, RhythmGrid::Sixteenths, RhythmGrid::Triplets];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_GRID_EIGHTHS,
        labels::MSG_WIZARD_GRID_SIXTEENTHS,
        labels::MSG_WIZARD_GRID_TRIPLETS,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The steps a beat holds on each grid.
pub(crate) const EIGHTHS_IN_A_BEAT: usize = 2;
const SIXTEENTHS_IN_A_BEAT: usize = 4;
const TRIPLETS_IN_A_BEAT: usize = 3;
/// The beats of a bar.
const BEATS_IN_A_BAR: usize = EIGHTHS_IN_A_BAR / EIGHTHS_IN_A_BEAT;
/// The triplet a beat's "and" falls on, counted from 0: the third, the short note of the shuffle's pair.
const SHUFFLED_AND: usize = 2;
/// The eighth a beat's "and" falls on, counted from 0: the second.
const EIGHTHS_AND: usize = 1;
/// How each grid's step is written as a length, such as a guitar's cell.
const EIGHTH: &str = "1/8";
const SIXTEENTH: &str = "1/16";
const TRIPLET: &str = "1/12";

/// What a grid's steps are: how many a beat holds, how a step's length is written, and the step a beat's "and" falls
/// on, counted from 0.
struct GridSteps {
    in_a_beat: usize,
    length: &'static str,
    and_step: usize,
}

impl RhythmGrid {
    fn grid_steps(self) -> GridSteps {
        let (in_a_beat, length, and_step) = match self {
            RhythmGrid::Eighths => (EIGHTHS_IN_A_BEAT, EIGHTH, EIGHTHS_AND),
            RhythmGrid::Sixteenths => {
                (SIXTEENTHS_IN_A_BEAT, SIXTEENTH, SIXTEENTHS_IN_A_BEAT / EIGHTHS_IN_A_BEAT)
            }
            RhythmGrid::Triplets => (TRIPLETS_IN_A_BEAT, TRIPLET, SHUFFLED_AND),
        };
        GridSteps { in_a_beat, length, and_step }
    }

    pub(crate) fn steps_in_a_beat(self) -> usize {
        self.grid_steps().in_a_beat
    }

    pub fn steps_in_a_bar(self) -> usize {
        self.steps_in_a_beat() * BEATS_IN_A_BAR
    }

    /// A step's length in whole notes.
    pub(crate) fn step_size(self) -> Rational {
        Rational::new(1, self.steps_in_a_bar() as i128)
    }

    /// A step's length as a length is written, such as a guitar's cell.
    pub(crate) fn step_length(self) -> &'static str {
        self.grid_steps().length
    }

    /// The ticks of the tune a step lasts.
    pub(crate) fn ticks_in_a_step(self) -> usize {
        TICKS_IN_A_BAR / self.steps_in_a_bar()
    }

    /// The one Grid a drum's bar is written on; None for a bar of eighths, which every Grid plays.
    pub(crate) fn required_by(bar: TouchBar) -> Option<RhythmGrid> {
        let is_written_on = |grid: &RhythmGrid| grid.steps_in_a_bar() == bar.len();
        let written_on = RhythmGrid::ALL.iter().copied().find(is_written_on);
        written_on.filter(|_| bar.len() != EIGHTHS_IN_A_BAR)
    }

    /// Why what only this Grid can play cannot be chosen on another.
    pub(crate) fn requirement(self) -> &'static str {
        match self {
            RhythmGrid::Eighths => labels::MSG_WIZARD_REQUIRES_EIGHTH_GRID,
            RhythmGrid::Sixteenths => labels::MSG_WIZARD_REQUIRES_SIXTEENTH_GRID,
            RhythmGrid::Triplets => labels::MSG_WIZARD_REQUIRES_TRIPLET_GRID,
        }
    }

    /// The step an eighth of a bar falls on, counted from the bar's start; the eighth after the last falls on the step
    /// after the last.
    pub(crate) fn step_of_eighth(self, eighth: usize) -> usize {
        let beat = eighth / EIGHTHS_IN_A_BEAT;
        let on_the_and = !eighth.is_multiple_of(EIGHTHS_IN_A_BEAT);
        let GridSteps { in_a_beat, and_step, .. } = self.grid_steps();
        beat * in_a_beat + usize::from(on_the_and) * and_step
    }

    /// The steps a run of eighths lasts from an eighth: from the step its first falls on to the step the eighth after
    /// its last falls on.
    pub(crate) fn steps_of_eighths(self, start: usize, eighths: usize) -> usize {
        self.step_of_eighth(start + eighths) - self.step_of_eighth(start)
    }

    /// A bar placed on the grid: one written on the grid's own steps as written; one of eighths with each eighth's
    /// touch on its step and the steps between silent.
    pub(crate) fn placed(self, eighths: &[Option<Touch>]) -> Vec<Option<Touch>> {
        if eighths.len() == self.steps_in_a_bar() {
            return eighths.to_vec();
        }
        if eighths.len() != EIGHTHS_IN_A_BAR {
            return self.placed_by_time(eighths);
        }
        (0..self.steps_in_a_bar())
            .map(|step| self.eighth_on_step(step).and_then(|eighth| eighths[eighth]))
            .collect()
    }

    /// A bar written on another grid placed on this one by time, each step taking the stroke written at its own time,
    /// a stroke that falls between this grid's steps left out, a step that falls between the written ones silent.
    fn placed_by_time(self, written: &[Option<Touch>]) -> Vec<Option<Touch>> {
        let steps = self.steps_in_a_bar();
        (0..steps)
            .map(|step| {
                let time = step * written.len();
                let on_a_written_step = time.is_multiple_of(steps);
                written.get(time / steps).copied().flatten().filter(|_| on_a_written_step)
            })
            .collect()
    }

    /// The eighth that falls on a step, where one does.
    fn eighth_on_step(self, step: usize) -> Option<usize> {
        (0..EIGHTHS_IN_A_BAR).find(|eighth| self.step_of_eighth(*eighth) == step)
    }

    /// The step a tick of the tune falls on, counted from the same start: a tick on the grid's own steps there, a tick
    /// on an eighth placed as its eighth is; None for a tick between both.
    pub(crate) fn step_of_tick(self, tick: usize) -> Option<usize> {
        let bar = tick / TICKS_IN_A_BAR;
        let within = tick % TICKS_IN_A_BAR;
        let into_the_bar = if within.is_multiple_of(self.ticks_in_a_step()) {
            within / self.ticks_in_a_step()
        } else if within.is_multiple_of(TICKS_IN_AN_EIGHTH) {
            self.step_of_eighth(within / TICKS_IN_AN_EIGHTH)
        } else {
            return None;
        };
        Some(bar * self.steps_in_a_bar() + into_the_bar)
    }

    /// The eighth of a bar a step falls in, the last eighth starting at or before it.
    pub(crate) fn eighth_of_step(self, step: usize) -> usize {
        (0..EIGHTHS_IN_A_BAR).rev().find(|eighth| self.step_of_eighth(*eighth) <= step).unwrap_or(0)
    }
}
