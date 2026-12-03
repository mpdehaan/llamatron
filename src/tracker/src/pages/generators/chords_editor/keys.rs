// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the page that edits a progression.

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

fn choices_to_step(choices: &[&str]) -> Vec<String> {
    choices
        .iter()
        .filter(|choice| !choice.is_empty())
        .map(|choice| choice.to_string())
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EndBehavior {
    Stop,
    Wrap,
}

/// None is the first choice.
fn step_choice(
    choices: &[String],
    current: Option<&str>,
    offset: i64,
    ends: EndBehavior,
) -> Option<String> {
    let length = choices.len() as i64 + 1;
    let position = current
        .and_then(|current| choices.iter().position(|choice| choice == current))
        .map_or(0, |index| index as i64 + 1);
    let index = if ends == EndBehavior::Stop {
        (position + offset).clamp(0, length - 1)
    } else {
        (position + offset).rem_euclid(length)
    };
    if index == 0 {
        None
    } else {
        Some(choices[(index - 1) as usize].clone())
    }
}

pub(super) static KEY_ENTRIES: &[StepKeyEntry<ChordsEditor>] = &[
    StepKeyEntry {
        binding: &Keys::LESS,
        when: on_every_step,
        action: |row, app, press| row.step_value(app, press.step, -1),
    },
    StepKeyEntry {
        binding: &Keys::MORE,
        when: on_every_step,
        action: ChordsEditor::step_value_up,
    },
    StepKeyEntry {
        binding: &Keys::TYPE,
        when: ChordsEditor::on_typed_row,
        action: ChordsEditor::type_digit,
    },
    StepKeyEntry {
        binding: &Keys::NEXT,
        when: ChordsEditor::on_cycled_row,
        action: ChordsEditor::step_value_up,
    },
    StepKeyEntry {
        binding: &Keys::CHOOSE,
        when: ChordsEditor::on_stopping_row,
        action: |row, app, press| row.pick_chord(app, press.step),
    },
    StepKeyEntry {
        binding: &Keys::NEXT_CHOICE,
        when: ChordsEditor::on_stopping_row,
        action: ChordsEditor::step_value_up,
    },
    StepKeyEntry {
        binding: &Keys::CLEAR,
        when: ChordsEditor::on_stopping_row,
        action: ChordsEditor::clear,
    },
    StepKeyEntry {
        binding: &Keys::PICK,
        when: on_every_step,
        action: |row, app, _| row.pick_progression(app),
    },
];

impl ChordsEditor {
    fn step_value(&self, app: &mut App, step: usize, offset: i64) {
        let mut rows = self.rows(app);
        match self.edited_row {
            CHORD_ROW => {
                rows.chords[step] = (rows.chords[step] + offset)
                    .clamp(MIN_PROGRESSION_DEGREE, MAX_PROGRESSION_DEGREE);
            }
            ACCIDENTAL_ROW => {
                rows.accidentals[step] = step_choice(
                    &choices_to_step(&ACCIDENTAL_CYCLE),
                    rows.accidentals[step].as_deref(),
                    offset,
                    EndBehavior::Wrap,
                );
            }
            QUALITY_ROW => {
                rows.qualities[step] = step_choice(
                    &choices_to_step(PROGRESSION_CHORDS),
                    rows.qualities[step].as_deref(),
                    offset,
                    EndBehavior::Stop,
                );
            }
            SCALE_ROW => {
                rows.scales[step] = step_choice(
                    &choices_to_step(SCALE_TYPES_IN_ORDER),
                    rows.scales[step].as_deref(),
                    offset,
                    EndBehavior::Stop,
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
                    step_choice(&cycle, current.as_deref(), offset, EndBehavior::Stop)
                        .into_iter()
                        .collect();
            }
            _ => {
                let cycle: Vec<String> = (1..=MAX_PROGRESSION_INVERSION)
                    .map(|inversion| inversion.to_string())
                    .collect();
                let current = rows.inversions[step].map(|inversion| inversion.to_string());
                rows.inversions[step] =
                    step_choice(&cycle, current.as_deref(), offset, EndBehavior::Wrap)
                        .and_then(|inversion| inversion.parse().ok());
            }
        }
        self.store(app, rows);
    }

    fn on_typed_row(&self, _app: &App, _step: usize) -> bool {
        [CHORD_ROW, INVERSION_ROW].contains(&self.edited_row)
    }

    fn on_cycled_row(&self, _app: &App, _step: usize) -> bool {
        [ACCIDENTAL_ROW, INVERSION_ROW].contains(&self.edited_row)
    }

    fn on_stopping_row(&self, _app: &App, _step: usize) -> bool {
        STOPPING_ROWS.contains(&self.edited_row)
    }

    fn step_value_up(&mut self, app: &mut App, press: &RowPress<'_>) {
        self.step_value(app, press.step, 1);
    }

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
