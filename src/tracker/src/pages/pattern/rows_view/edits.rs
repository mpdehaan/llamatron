// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides what a key on a row of the rows view changes or asks. The pattern editor makes the change.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_GATE, MAX_OCTAVE, MIN_DEGREE};
use llamatron_model::schema::validation::plain_data;
use llamatron_names::file_format::{Row, CHORD_SYMBOLS, GATE_LENGTH_CHOICES};
use llamatron_names::fill;
use llamatron_names::midi::MAX_MIDI_NUMBER;
use llamatron_strings::{errors, labels, messages, named};

use super::keys::{RowCell, RowKey};
use super::statements::StatementQuestion;
use super::{data_text, described, Rows, DEFAULT_STEP_DIVISOR, DRUM_GRAB_NOTE};
use crate::document::settings::{named_in, shown_octave};
use crate::music::keyswitches::slot_of_row;
use crate::music::patterns::value;
use crate::tables::choices::scales::SCALE_TYPES_IN_ORDER;

/// What a key does to the cursor's step. `continues` is true if a typed digit extends the number in the last undo step.
#[derive(Default)]
pub struct RowEdit {
    pub writes: Vec<(String, Option<Data>)>,
    pub clear_sound: bool,
    pub statement: Option<(&'static str, Option<Data>)>,
    pub typed: Option<String>,
    pub continues: bool,
    pub refusal: Option<String>,
    pub question: Option<RowQuestion>,
}

pub enum RowQuestion {
    Number {
        row: String,
        title: String,
        value: i64,
        lowest: i64,
        highest: i64,
    },
    Length {
        row: String,
        title: String,
        value: String,
        most: Rational,
    },
    Chord {
        opens_on: usize,
    },
    Statement(StatementQuestion),
}

impl RowEdit {
    pub(super) fn write(row: &str, value: Option<Data>) -> RowEdit {
        RowEdit {
            writes: vec![(row.to_string(), value)],
            ..RowEdit::default()
        }
    }

    pub(super) fn question(question: RowQuestion) -> RowEdit {
        RowEdit {
            question: Some(question),
            ..RowEdit::default()
        }
    }

    pub(super) fn clear_step_sound() -> RowEdit {
        RowEdit {
            clear_sound: true,
            ..RowEdit::default()
        }
    }
}

pub(super) fn chord_prompt(row: &str) -> RowEdit {
    use crate::dialogs::chord::{QUALITY_LIST, SCALE_LIST, TENSION_LIST};
    let opens_on = match row {
        _ if row == Row::TENSION => TENSION_LIST,
        _ if row == Row::CHORD_SCALE => SCALE_LIST,
        _ => QUALITY_LIST,
    };
    RowEdit::question(RowQuestion::Chord { opens_on })
}

pub(super) fn type_number(row: &str, pressed: &RowKey<'_>) -> RowEdit {
    let (lowest, highest) = number_range(row);
    let digits = typed_number(pressed.typed, pressed.key, lowest, highest);
    write_typed(digits, |number| {
        RowEdit::write(row, Some(Data::whole(number)))
    })
}

fn number_range(row: &str) -> (i64, i64) {
    let described = described(row);
    (
        described.lowest.unwrap_or(0),
        described.highest.unwrap_or(MAX_MIDI_NUMBER),
    )
}

fn number_default(row: &str) -> i64 {
    match described(row).default.as_ref().map(plain_data) {
        Some(Data::Whole(whole)) => whole as i64,
        _ => 0,
    }
}

fn chord_options(row: &str) -> Vec<Option<Data>> {
    let mut options = vec![None];
    if row == Row::CHORD {
        options.extend(CHORD_SYMBOLS.iter().map(|symbol| {
            Some(
                symbol
                    .parse::<i128>()
                    .map_or_else(|_| Data::text(symbol), Data::Whole),
            )
        }));
    } else if row == Row::TENSION {
        options.extend(
            described(row)
                .choices
                .iter()
                .map(|tension| Some(Data::List(vec![plain_data(tension)]))),
        );
    } else {
        options.extend(
            SCALE_TYPES_IN_ORDER
                .iter()
                .map(|kind| Some(Data::text(kind))),
        );
    }
    options
}

fn write_typed(digits: TypedNumber, write: impl FnOnce(i64) -> RowEdit) -> RowEdit {
    let Some(number) = digits.number else {
        return RowEdit {
            typed: Some(String::new()),
            ..RowEdit::default()
        };
    };
    let mut edit = write(number);
    edit.typed = Some(digits.text);
    edit.continues = digits.continues;
    edit
}

struct TypedNumber {
    number: Option<i64>,
    text: String,
    continues: bool,
}

fn typed_number(typed: &str, digit: &str, lowest: i64, highest: i64) -> TypedNumber {
    for text in [format!("{typed}{digit}"), digit.to_string()] {
        if let Ok(number) = text.parse::<i64>() {
            if (lowest..=highest).contains(&number) {
                let continues = !typed.is_empty() && text != digit;
                return TypedNumber {
                    number: Some(number),
                    text,
                    continues,
                };
            }
        }
    }
    TypedNumber {
        number: None,
        text: String::new(),
        continues: false,
    }
}

impl<'a> Rows<'a> {
    fn set_slot(&self, slot: usize, step: usize, on: bool) -> RowEdit {
        let mut slots: Vec<i128> = value(self.pattern, Row::KEYSWITCH, step)
            .and_then(Data::as_list)
            .map_or(Vec::new(), |held| {
                held.iter().filter_map(Data::as_whole).collect()
            });
        slots.retain(|each| *each != slot as i128);
        if on {
            slots.push(slot as i128);
        }
        slots.sort_unstable();
        let written =
            (!slots.is_empty()).then(|| Data::List(slots.into_iter().map(Data::Whole).collect()));
        RowEdit::write(Row::KEYSWITCH, written)
    }

    pub fn edit(&self, row: &str, step: usize, pressed: &RowKey<'_>) -> RowEdit {
        let place = RowCell { row, step };
        let entries = Self::kind_of(row).key_entries();
        match entries.iter().find(|entry| pressed.item.is(entry.binding)) {
            Some(entry) => (entry.action)(self, place, pressed),
            None => RowEdit::default(),
        }
    }

    pub(super) fn drum_note(&self, step: usize, key: &str) -> RowEdit {
        let note = Data::text(&key.to_uppercase());
        self.with_note(step, RowEdit::write(Row::DEGREE, Some(note)))
    }

    pub(super) fn type_degree(&self, step: usize, pressed: &RowKey<'_>) -> RowEdit {
        let limit = self.degree_limit() as i64;
        let digits = typed_number(pressed.typed, pressed.key, MIN_DEGREE, limit);
        write_typed(digits, |number| {
            self.with_note(step, RowEdit::write(Row::DEGREE, Some(Data::whole(number))))
        })
    }

    pub(super) fn toggle_note(&self, step: usize) -> RowEdit {
        if self.is_note(step) {
            return RowEdit::clear_step_sound();
        }
        let first = RowEdit::write(Row::DEGREE, Some(Data::whole(MIN_DEGREE)));
        self.with_note(step, first)
    }

    pub(super) fn octave_range() -> (i64, i64) {
        let described = described(Row::OCTAVE);
        (
            described.lowest.unwrap_or(0),
            described.highest.unwrap_or(MAX_OCTAVE),
        )
    }

    pub(super) fn type_octave(&self, pressed: &RowKey<'_>) -> RowEdit {
        let (lowest, highest) = Self::octave_range();
        let shown = |octave| shown_octave(self.setlist, octave);
        let digits = typed_number(pressed.typed, pressed.key, shown(lowest), shown(highest));
        write_typed(digits, |number| {
            let stored = number - shown(0);
            RowEdit::write(Row::OCTAVE, Some(Data::whole(stored)))
        })
    }

    pub(super) fn toggle_slot(&self, place: RowCell<'_>) -> RowEdit {
        let Some(slot) = slot_of_row(place.row) else {
            return RowEdit::default();
        };
        self.set_slot(slot, place.step, !self.slot_is_on(slot, place.step))
    }

    pub(super) fn turn_slot_off(&self, place: RowCell<'_>) -> RowEdit {
        let Some(slot) = slot_of_row(place.row) else {
            return RowEdit::default();
        };
        let switched_off = false;
        self.set_slot(slot, place.step, switched_off)
    }

    pub(super) fn gate_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let most = described(place.row)
            .most
            .map_or(Rational::whole(i128::from(MAX_GATE)), |most| {
                Rational::whole(most as i128)
            });
        let shown = value(self.pattern, place.row, place.step)
            .and_then(Data::as_str)
            .unwrap_or_default()
            .to_string();
        RowEdit::question(RowQuestion::Length {
            row: place.row.to_string(),
            title: messages::MSG_GATE_PROMPT.to_string(),
            value: shown,
            most,
        })
    }

    pub(super) fn number_prompt(&self, place: RowCell<'_>) -> RowEdit {
        let row = place.row;
        let (lowest, highest) = number_range(row);
        let label = named_in(labels::MSG_ROW_LABELS, row);
        let title = named(
            messages::MSG_NUMBER_PROMPT,
            &[
                (fill::ROW, label.as_str().into()),
                (fill::LOW, lowest.into()),
                (fill::HIGH, highest.into()),
            ],
        );
        let now = value(self.pattern, row, place.step)
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::question(RowQuestion::Number {
            row: row.to_string(),
            title,
            value: now,
            lowest,
            highest,
        })
    }

    /// Adds the default octave, and removes a tie, because a step with a note cannot be tied.
    fn with_note(&self, step: usize, mut edit: RowEdit) -> RowEdit {
        if value(self.pattern, Row::TIE, step).is_some_and(|tie| tie.is_true()) {
            edit.writes
                .push((Row::TIE.to_string(), Some(Data::Bool(false))));
        }
        if value(self.pattern, Row::OCTAVE, step).is_none() {
            edit.writes.push((
                Row::OCTAVE.to_string(),
                Some(Data::whole(self.default_octave)),
            ));
        }
        edit
    }

    pub(super) fn toggle(&self, row: &str, step: usize) -> RowEdit {
        let on = value(self.pattern, row, step).is_some_and(|value| value.is_true());
        let mut edit = RowEdit::default();
        if row == Row::GRAB && !on && !self.is_note(step) {
            let note = if self.is_drum() {
                Data::text(DRUM_GRAB_NOTE)
            } else {
                Data::whole(MIN_DEGREE)
            };
            edit = self.with_note(step, RowEdit::write(Row::DEGREE, Some(note)));
        }
        edit.writes.push((row.to_string(), Some(Data::Bool(!on))));
        edit
    }

    pub(super) fn nudge(&self, row: &str, step: usize, offset: i64) -> RowEdit {
        let held = value(self.pattern, row, step).cloned();
        if row == Row::DEGREE {
            return self.nudge_degree(step, offset);
        }
        if row == Row::OCTAVE {
            let described = described(Row::OCTAVE);
            let now = held
                .as_ref()
                .and_then(Data::as_whole)
                .map_or(self.default_octave, |whole| whole as i64);
            let moved = (now + offset).clamp(
                described.lowest.unwrap_or(0),
                described.highest.unwrap_or(MAX_OCTAVE),
            );
            return RowEdit::write(row, Some(Data::whole(moved)));
        }
        if row == Row::GATE {
            return RowEdit::write(
                row,
                Some(Data::text(&self.next_gate(held.as_ref(), offset))),
            );
        }
        if Self::statement_place(row).is_some() {
            return self.nudge_statement(row, step, offset);
        }
        if row == Row::CHORD || row == Row::TENSION || row == Row::CHORD_SCALE {
            let options = chord_options(row);
            let shown = held.as_ref().map(data_text);
            let place = options
                .iter()
                .position(|option| option.as_ref().map(data_text) == shown)
                .unwrap_or(0) as i64;
            let moved = (place + offset).clamp(0, options.len() as i64 - 1) as usize;
            return RowEdit::write(row, options[moved].clone());
        }
        let described = described(row);
        if !described.choices.is_empty() {
            let mut choices = vec![described.blank];
            choices.extend(described.choices.iter().copied());
            let blank = plain_data(&described.blank);
            let now = held.unwrap_or(blank);
            let place = choices
                .iter()
                .position(|choice| plain_data(choice) == now)
                .unwrap_or(0) as i64;
            let moved = (place + offset).rem_euclid(choices.len() as i64) as usize;
            let chosen = plain_data(&choices[moved]);
            return RowEdit::write(row, (!chosen.is_null()).then_some(chosen));
        }
        let (lowest, highest) = number_range(row);
        let now = held
            .as_ref()
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::write(
            row,
            Some(Data::Whole((now + offset).clamp(lowest, highest) as i128)),
        )
    }

    fn nudge_degree(&self, step: usize, offset: i64) -> RowEdit {
        let Some(size) = self.scale_size() else {
            let now = value(self.pattern, Row::DEGREE, step)
                .and_then(Data::as_i64)
                .unwrap_or(0);
            let moved = (now + offset).clamp(MIN_DEGREE, self.degree_limit() as i64);
            return self.with_note(step, RowEdit::write(Row::DEGREE, Some(Data::whole(moved))));
        };
        let size = size as i64;
        let mut edit = RowEdit::default();
        let degree = match self.shown_degree(step) {
            None => MIN_DEGREE,
            Some(current) => {
                let degree = current + offset;
                let scale = self.scale.clone().unwrap_or_default();
                if degree > size {
                    edit.refusal = Some(named(
                        errors::ERR_TOP_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    size
                } else if degree < MIN_DEGREE {
                    edit.refusal = Some(named(
                        errors::ERR_BOTTOM_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    MIN_DEGREE
                } else {
                    degree
                }
            }
        };
        let shift = self.octave_shift(step);
        if shift != 0 {
            let now = value(self.pattern, Row::OCTAVE, step)
                .and_then(Data::as_whole)
                .map_or(self.default_octave, |whole| whole as i64);
            edit.writes
                .push((Row::OCTAVE.to_string(), Some(Data::whole(now + shift))));
        }
        edit.writes
            .push((Row::DEGREE.to_string(), Some(Data::whole(degree))));
        // The octave above must not be replaced with the default one.
        let mut filled = self.with_note(step, RowEdit::default());
        filled
            .writes
            .retain(|(row, _)| !(row == Row::OCTAVE && shift != 0));
        edit.writes.extend(filled.writes);
        edit
    }

    fn next_gate(&self, held: Option<&Data>, offset: i64) -> String {
        // A pattern with a step size of its own starts a blank gate from it only when it writes a fraction.
        let written = if self.pattern.step_size().is_some() {
            self.pattern.step_size_fraction()
        } else {
            self.setlist.step_size_fraction()
        };
        let step = written
            .and_then(|text| Rational::parse(&text).ok())
            .unwrap_or_else(|| Rational::new(1, DEFAULT_STEP_DIVISOR));
        let now = held
            .and_then(Data::as_str)
            .and_then(|text| Rational::parse(text).ok())
            .unwrap_or(step);
        let lengths: Vec<Rational> = GATE_LENGTH_CHOICES
            .iter()
            .filter_map(|length| Rational::parse(length).ok())
            .collect();
        let chosen = if offset > 0 {
            lengths
                .iter()
                .find(|length| **length > now)
                .copied()
                .unwrap_or(lengths[lengths.len() - 1])
        } else {
            lengths
                .iter()
                .rev()
                .find(|length| **length < now)
                .copied()
                .unwrap_or(lengths[0])
        };
        chosen.to_string()
    }
}
