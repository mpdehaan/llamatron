// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of a Chords generator's progression: which rows a key works on, and what stepping, typing and clearing
//! do to the row under the cursor.

use llamatron_model::schema::tables::limits::{
    MAX_PROGRESSION_DEGREE, MAX_PROGRESSION_INVERSION, MIN_PROGRESSION_DEGREE,
};
use llamatron_names::file_format::{PROGRESSION_CHORDS, TENSIONS};

use super::{
    ChordsEditor, ACCIDENTAL_CYCLE, ACCIDENTAL_ROW, CHORD_ROW, INVERSION_ROW, QUALITY_ROW,
    SCALE_ROW, STOPPING_ROWS, TENSION_ROW,
};
use crate::keybindings::ChordsEditor as Keys;
use crate::page_core::app::App;
use crate::pages::one_row_editor::{on_every_step, RowPress, StepKeyEntry};
use crate::tables::choices::scales::SCALE_TYPES_IN_ORDER;

fn cycle_of(choices: &[&str]) -> Vec<String> {
    choices
        .iter()
        .filter(|choice| !choice.is_empty())
        .map(|choice| choice.to_string())
        .collect()
}

/// What stepping a cycle of choices does at its ends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ends {
    Stop,
    GoRound,
}

/// The choice a step away in a cycle that starts with none: stopping at both ends, or going round.
fn stepped_choice(
    choices: &[String],
    current: Option<&str>,
    offset: i64,
    ends: Ends,
) -> Option<String> {
    let length = choices.len() as i64 + 1;
    let here = current
        .and_then(|current| choices.iter().position(|choice| choice == current))
        .map_or(0, |place| place as i64 + 1);
    let place = if ends == Ends::Stop {
        (here + offset).clamp(0, length - 1)
    } else {
        (here + offset).rem_euclid(length)
    };
    if place == 0 {
        None
    } else {
        Some(choices[(place - 1) as usize].clone())
    }
}

/// The chords editor's own keys: `[` and `]` on every row; digits on the chord and the inversion; the next value on the
/// accidental and the inversion; ENTER to choose, the next choice and Bksp on the quality, the tensions and the scale; and
/// the key that picks a ready progression.
pub(super) static OFFERS: &[StepKeyEntry<ChordsEditor>] = &[
    StepKeyEntry {
        binding: &Keys::LESS,
        when: on_every_step,
        action: |row, app, press| row.nudge(app, press.step, -1),
    },
    StepKeyEntry {
        binding: &Keys::MORE,
        when: on_every_step,
        action: ChordsEditor::nudge_up,
    },
    StepKeyEntry {
        binding: &Keys::TYPE,
        when: ChordsEditor::on_a_typed_row,
        action: ChordsEditor::type_digit,
    },
    StepKeyEntry {
        binding: &Keys::NEXT,
        when: ChordsEditor::on_a_cycled_row,
        action: ChordsEditor::nudge_up,
    },
    StepKeyEntry {
        binding: &Keys::CHOOSE,
        when: ChordsEditor::on_a_stopping_row,
        action: |row, app, press| row.pick_chord(app, press.step),
    },
    StepKeyEntry {
        binding: &Keys::NEXT_CHOICE,
        when: ChordsEditor::on_a_stopping_row,
        action: ChordsEditor::nudge_up,
    },
    StepKeyEntry {
        binding: &Keys::CLEAR,
        when: ChordsEditor::on_a_stopping_row,
        action: ChordsEditor::clear,
    },
    StepKeyEntry {
        binding: &Keys::PICK,
        when: on_every_step,
        action: |row, app, _| row.pick_progression(app),
    },
];

impl ChordsEditor {
    fn nudge(&self, app: &mut App, step: usize, offset: i64) {
        let mut rows = self.rows(app);
        match self.edited_row {
            CHORD_ROW => {
                rows.chords[step] = (rows.chords[step] + offset)
                    .clamp(MIN_PROGRESSION_DEGREE, MAX_PROGRESSION_DEGREE);
            }
            ACCIDENTAL_ROW => {
                rows.accidentals[step] = stepped_choice(
                    &cycle_of(&ACCIDENTAL_CYCLE),
                    rows.accidentals[step].as_deref(),
                    offset,
                    Ends::GoRound,
                );
            }
            QUALITY_ROW => {
                rows.qualities[step] = stepped_choice(
                    &cycle_of(PROGRESSION_CHORDS),
                    rows.qualities[step].as_deref(),
                    offset,
                    Ends::Stop,
                );
            }
            SCALE_ROW => {
                rows.scales[step] = stepped_choice(
                    &cycle_of(SCALE_TYPES_IN_ORDER),
                    rows.scales[step].as_deref(),
                    offset,
                    Ends::Stop,
                );
            }
            TENSION_ROW => {
                let cycle: Vec<String> = TENSIONS
                    .iter()
                    .map(|(tension, _)| tension.to_string())
                    .collect();
                let current =
                    (rows.tensions[step].len() == 1).then(|| rows.tensions[step][0].clone());
                rows.tensions[step] =
                    stepped_choice(&cycle, current.as_deref(), offset, Ends::Stop)
                        .into_iter()
                        .collect();
            }
            _ => {
                let cycle: Vec<String> = (1..=MAX_PROGRESSION_INVERSION)
                    .map(|inversion| inversion.to_string())
                    .collect();
                let current = rows.inversions[step].map(|inversion| inversion.to_string());
                rows.inversions[step] =
                    stepped_choice(&cycle, current.as_deref(), offset, Ends::GoRound)
                        .and_then(|inversion| inversion.parse().ok());
            }
        }
        self.store(app, rows);
    }

    /// Whether the cursor edits a row a digit types: the chord or the inversion.
    fn on_a_typed_row(&self, _app: &App, _step: usize) -> bool {
        [CHORD_ROW, INVERSION_ROW].contains(&self.edited_row)
    }

    /// Whether the cursor edits a row a key cycles: the accidental or the inversion.
    fn on_a_cycled_row(&self, _app: &App, _step: usize) -> bool {
        [ACCIDENTAL_ROW, INVERSION_ROW].contains(&self.edited_row)
    }

    /// Whether the cursor edits a row whose values stop at either end and are chosen from a list.
    fn on_a_stopping_row(&self, _app: &App, _step: usize) -> bool {
        STOPPING_ROWS.contains(&self.edited_row)
    }

    /// The next value on the cursor's row.
    fn nudge_up(&mut self, app: &mut App, press: &RowPress<'_>) {
        self.nudge(app, press.step, 1);
    }

    /// Bksp: the quality, the tensions or the scale on the cursor's step taken off.
    fn clear(&mut self, app: &mut App, press: &RowPress<'_>) {
        let step = press.step;
        let mut rows = self.rows(app);
        match self.edited_row {
            QUALITY_ROW => rows.qualities[step] = None,
            TENSION_ROW => rows.tensions[step].clear(),
            _ => rows.scales[step] = None,
        }
        self.store(app, rows);
    }

    /// A digit: the chord's degree, or its inversion, where the digit is one the row takes.
    fn type_digit(&mut self, app: &mut App, press: &RowPress<'_>) {
        let Ok(digit) = press.key.parse::<i64>() else {
            return;
        };
        let step = press.step;
        let mut rows = self.rows(app);
        if self.edited_row == CHORD_ROW
            && (MIN_PROGRESSION_DEGREE..=MAX_PROGRESSION_DEGREE).contains(&digit)
        {
            rows.chords[step] = digit;
        } else if self.edited_row == INVERSION_ROW
            && (0..=MAX_PROGRESSION_INVERSION).contains(&digit)
        {
            rows.inversions[step] = (digit != 0).then_some(digit);
        } else {
            return;
        }
        self.store(app, rows);
    }
}
