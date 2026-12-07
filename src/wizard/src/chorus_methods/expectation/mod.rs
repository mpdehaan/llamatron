// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A writer that draws a tune from a listener's expectations (Huron, *Sweet Anticipation*; Narmour; Temperley;
//! Pearce): a middle note the tune keeps returning to, each note drawn by how strongly a listener expects it, and each
//! line drawn again until it is as surprising as a plain line or a hook should be. Its hook's one surprise is the leap
//! into the hook's long note. Its answer takes another rhythm of the hook's family and starts inside the range, near
//! the hook's last note. Which line is which, and how each ends, is the line plan's.

pub mod hook;
pub mod line;
pub mod weights;

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::expectation::hook::hook_of;
use crate::chorus_methods::expectation::weights::{
    DegreeWeights, LineContext, MAJOR_DEGREE_WEIGHTS, MINOR_DEGREE_WEIGHTS, RANGE,
};
use crate::chorus_methods::lines::home_step;
use crate::chorus_methods::writer::{NewNotes, Writer};
use crate::main_idea::rhythm::{Row, RHYTHM_FAMILIES};

/// The degrees the tune's middle note may be.
const MIDDLE_DEGREES: [i64; 2] = [3, 5];
/// How an answer may start against the hook's last note, in scale steps: on it, or a third away.
const ANSWER_STARTS: [i64; 3] = [0, -2, 2];

/// The expectation writer for one chorus: its middle note, and the rhythms of its hook and its answer.
pub struct ExpectationWriter {
    middle: i64,
    degree_weights: &'static DegreeWeights,
    hook_row: Row,
    answer_row: Row,
}

impl ExpectationWriter {
    /// A writer with its middle note and its rhythms drawn: the hook's and the answer's two rows of one family.
    pub fn drawn(scale: KeyScale, generator: &mut MersenneTwister) -> ExpectationWriter {
        let family = *generator.choice(&RHYTHM_FAMILIES);
        let rows = family.rows(generator);
        let hook_place = generator.choice_place(rows.len());
        let answer_place = (hook_place + 1) % rows.len().max(1);
        let degree_weights = match scale {
            KeyScale::Major => &MAJOR_DEGREE_WEIGHTS,
            KeyScale::Minor => &MINOR_DEGREE_WEIGHTS,
        };
        ExpectationWriter {
            middle: home_step(*generator.choice(&MIDDLE_DEGREES)),
            degree_weights,
            hook_row: rows.get(hook_place).cloned().unwrap_or_default(),
            answer_row: rows.get(answer_place).cloned().unwrap_or_default(),
        }
    }

    fn context<'a>(&self, chords: &'a [Numeral], row: &'a Row) -> LineContext<'a> {
        LineContext {
            chords,
            middle: self.middle,
            row,
            degree_weights: self.degree_weights,
        }
    }

    /// A step kept inside the tune's range.
    fn inside(&self, step: i64) -> i64 {
        step.clamp(self.middle - RANGE, self.middle + RANGE)
    }
}

impl Writer for ExpectationWriter {
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        hook_of(&self.context(chords, &self.hook_row), generator)
    }

    fn answer(
        &self,
        hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        let last = hook.last().map_or(self.middle, |note| note.step);
        let from = self.inside(last + *generator.choice(&ANSWER_STARTS));
        self.context(chords, &self.answer_row)
            .plain_line(from, generator)
    }

    fn notes_on(&self, line: &NewNotes<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let row: Row = line.rhythm.to_vec();
        let from = self.inside(line.from);
        self.context(line.chords, &row).plain_line(from, generator)
    }
}
