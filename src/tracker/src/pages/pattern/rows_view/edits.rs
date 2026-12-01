// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows view's edits: what a key makes of the cell under the cursor, a value written, a question asked or a
//! refusal, for the pattern editor to carry out.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::schema::checking::plain_data;
use llamatron_model::schema::tables::file_format::{Row, CHORD_SYMBOLS, GATE_LENGTH_CHOICES};
use llamatron_model::schema::tables::limits::{MAX_GATE, MAX_OCTAVE, MIN_DEGREE};
use llamatron_names::midi::MAX_MIDI_NUMBER;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, named};

use super::keys::{RowKey, RowPlace};
use super::statements::StatementAsking;
use super::{data_text, described, Rows, DEFAULT_STEP_DIVISOR, DRUM_GRAB_NOTE};
use crate::music::keyswitches::slot_of_row;
use crate::music::patterns::value;
use crate::settings::{named_in, shown_octave};
use crate::tables::choices::SCALE_TYPES_IN_ORDER;

/// What a key on a row of the rows view does to the pattern, which the editor makes as one change: values written on rows
/// of the cursor's step, a step's note erased, a statement stored, the number typed so far, whether the change continues
/// the one before, as a second digit typed into a cell does, a refusal to say, and a dialog to ask in.
#[derive(Default)]
pub struct RowEdit {
    pub writes: Vec<(String, Option<Data>)>,
    pub clear_sound: bool,
    pub statement: Option<(&'static str, Option<Data>)>,
    pub typed: Option<String>,
    pub continues: bool,
    pub refusal: Option<String>,
    pub asking: Option<RowAsking>,
}

/// What a row asks for in a dialog: a number in a range, or a length up to a most.
pub enum RowAsking {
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
    /// The Chord dialog, opened on one of its lists.
    Chord { opens_on: usize },
    /// A statement's part: a picker of its choices, or a prompt for its number.
    Statement(StatementAsking),
}

impl RowEdit {
    /// The edit that writes one value.
    pub(super) fn write(row: &str, value: Option<Data>) -> RowEdit {
        RowEdit {
            writes: vec![(row.to_string(), value)],
            ..RowEdit::default()
        }
    }

    /// The edit that asks in a dialog before it writes.
    pub(super) fn asking(asking: RowAsking) -> RowEdit {
        RowEdit {
            asking: Some(asking),
            ..RowEdit::default()
        }
    }

    /// The edit that clears the step's sound, its note and what goes with it.
    pub(super) fn sound_cleared() -> RowEdit {
        RowEdit {
            clear_sound: true,
            ..RowEdit::default()
        }
    }
}

/// The Chord dialog opened on a chord row's own list.
pub(super) fn chord_asked(row: &str) -> RowEdit {
    use crate::dialogs::chord::{QUALITY_LIST, SCALE_LIST, TENSION_LIST};
    let opens_on = match row {
        _ if row == Row::TENSION => TENSION_LIST,
        _ if row == Row::CHORD_SCALE => SCALE_LIST,
        _ => QUALITY_LIST,
    };
    RowEdit::asking(RowAsking::Chord { opens_on })
}

/// A digit typed into a number row's cell, within the row's bounds.
pub(super) fn number_typed(row: &str, pressed: &RowKey<'_>) -> RowEdit {
    let (lowest, highest) = number_range(row);
    let digits = typed_number(pressed.typed, pressed.key, lowest, highest);
    typed_into(digits, |number| {
        RowEdit::write(row, Some(Data::whole(number)))
    })
}

/// A row's lowest and highest number, as its description says.
fn number_range(row: &str) -> (i64, i64) {
    let described = described(row);
    (
        described.lowest.unwrap_or(0),
        described.highest.unwrap_or(MAX_MIDI_NUMBER),
    )
}

/// The number a blank step of a row plays as, where a nudge starts.
fn number_default(row: &str) -> i64 {
    match described(row).default.as_ref().map(plain_data) {
        Some(Data::Whole(whole)) => whole as i64,
        _ => 0,
    }
}

/// The options a chord row steps through, none first: the chord symbols, each tension alone, or each kind of scale.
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

/// What digits typed into a cell write: the edit the number they make writes, keeping the digits so far, or the cell
/// emptied where they make no number.
fn typed_into(digits: Typed, write: impl FnOnce(i64) -> RowEdit) -> RowEdit {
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

/// A digit typed into a cell: the number it makes with the digits typed before, or the digit alone where that would be out
/// of range, or none where neither fits; extending the number continues the same edit, so that typing 12 is one undo step.
struct Typed {
    number: Option<i64>,
    text: String,
    continues: bool,
}

fn typed_number(typed: &str, digit: &str, lowest: i64, highest: i64) -> Typed {
    for text in [format!("{typed}{digit}"), digit.to_string()] {
        if let Ok(number) = text.parse::<i64>() {
            if (lowest..=highest).contains(&number) {
                let continues = !typed.is_empty() && text != digit;
                return Typed {
                    number: Some(number),
                    text,
                    continues,
                };
            }
        }
    }
    Typed {
        number: None,
        text: String::new(),
        continues: false,
    }
}

impl<'a> Rows<'a> {
    /// Turn a keyswitch slot on a step on or off, the step's slots kept in order and none left out of the file.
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

    /// What a key on a row does at a step.
    pub fn edit(&self, row: &str, step: usize, pressed: &RowKey<'_>) -> RowEdit {
        let place = RowPlace { row, step };
        let offers = Self::kind_of(row).offers();
        match offers.iter().find(|offer| pressed.item.is(offer.binding)) {
            Some(offer) => (offer.act)(self, place, pressed),
            None => RowEdit::default(),
        }
    }

    /// A drum's note written by its letter.
    pub(super) fn drum_note(&self, step: usize, key: &str) -> RowEdit {
        let note = Data::text(&key.to_uppercase());
        self.with_note(step, RowEdit::write(Row::DEGREE, Some(note)))
    }

    /// A digit typed into the Degree row's cell, up to the scale's last degree.
    pub(super) fn degree_typed(&self, step: usize, pressed: &RowKey<'_>) -> RowEdit {
        let limit = self.degree_limit() as i64;
        let digits = typed_number(pressed.typed, pressed.key, MIN_DEGREE, limit);
        typed_into(digits, |number| {
            self.with_note(step, RowEdit::write(Row::DEGREE, Some(Data::whole(number))))
        })
    }

    /// A note switched on at the scale's first degree, or off where one is written.
    pub(super) fn note_switched(&self, step: usize) -> RowEdit {
        if self.is_note(step) {
            return RowEdit::sound_cleared();
        }
        let first = RowEdit::write(Row::DEGREE, Some(Data::whole(MIN_DEGREE)));
        self.with_note(step, first)
    }

    /// The Octave row's lowest and highest octave, as its description bounds it.
    pub(super) fn octave_range() -> (i64, i64) {
        let described = described(Row::OCTAVE);
        (
            described.lowest.unwrap_or(0),
            described.highest.unwrap_or(MAX_OCTAVE),
        )
    }

    /// A digit typed into the Octave row's cell, as the set's octave labels show it.
    pub(super) fn octave_typed(&self, pressed: &RowKey<'_>) -> RowEdit {
        let (lowest, highest) = Self::octave_range();
        let shown = |octave| shown_octave(self.setlist, octave);
        let digits = typed_number(pressed.typed, pressed.key, shown(lowest), shown(highest));
        typed_into(digits, |number| {
            let stored = number - shown(0);
            RowEdit::write(Row::OCTAVE, Some(Data::whole(stored)))
        })
    }

    /// A keyswitch slot switched over at the step.
    pub(super) fn slot_switched(&self, place: RowPlace<'_>) -> RowEdit {
        let Some(slot) = slot_of_row(place.row) else {
            return RowEdit::default();
        };
        self.set_slot(slot, place.step, !self.slot_is_on(slot, place.step))
    }

    /// A keyswitch slot switched off at the step.
    pub(super) fn slot_off(&self, place: RowPlace<'_>) -> RowEdit {
        let Some(slot) = slot_of_row(place.row) else {
            return RowEdit::default();
        };
        let switched_off = false;
        self.set_slot(slot, place.step, switched_off)
    }

    /// The prompt for the Gate row's length at the step, up to the row's most.
    pub(super) fn gate_asked(&self, place: RowPlace<'_>) -> RowEdit {
        let most = described(place.row)
            .most
            .map_or(Rational::whole(i128::from(MAX_GATE)), |most| {
                Rational::whole(most as i128)
            });
        let shown = value(self.pattern, place.row, place.step)
            .and_then(Data::as_str)
            .unwrap_or_default()
            .to_string();
        RowEdit::asking(RowAsking::Length {
            row: place.row.to_string(),
            title: llamatron_strings::messages::MSG_GATE_PROMPT.to_string(),
            value: shown,
            most,
        })
    }

    /// The prompt for a number row's number at the step, within the row's bounds.
    pub(super) fn number_asked(&self, place: RowPlace<'_>) -> RowEdit {
        let row = place.row;
        let (lowest, highest) = number_range(row);
        let label = named_in(labels::MSG_ROW_LABELS, row);
        let title = named(
            llamatron_strings::messages::MSG_NUMBER_PROMPT,
            &[
                (fill::ROW, label.as_str().into()),
                (fill::LOW, lowest.into()),
                (fill::HIGH, highest.into()),
            ],
        );
        let now = value(self.pattern, row, place.step)
            .and_then(Data::as_whole)
            .map_or(number_default(row), |whole| whole as i64);
        RowEdit::asking(RowAsking::Number {
            row: row.to_string(),
            title,
            value: now,
            lowest,
            highest,
        })
    }

    /// A new note made with what every note has: an octave, and no tie, since a tie only holds the note before it.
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

    /// Turn a row's value on or off: a grab on an empty step gives it a note first, and a keyswitch slot's row adds or takes
    /// its slot from the step's keyswitches.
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

    /// Make a row's value less or more by one, as each kind of row steps.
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
            // A row of a few fixed choices goes round them, its blank first.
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

    /// Move the degree a step along the scale, stopping at the top or bottom of a known scale and saying so, a degree past the
    /// scale written back within it with its octave moved to match.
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
                        llamatron_strings::errors::ERR_TOP_OF_SCALE,
                        &[(fill::SCALE, scale.as_str().into())],
                    ));
                    size
                } else if degree < MIN_DEGREE {
                    edit.refusal = Some(named(
                        llamatron_strings::errors::ERR_BOTTOM_OF_SCALE,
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
        let mut filled = self.with_note(step, RowEdit::default());
        // The octave just written stands, where filling in would give a blank one the default.
        filled
            .writes
            .retain(|(row, _)| !(row == Row::OCTAVE && shift != 0));
        edit.writes.extend(filled.writes);
        edit
    }

    /// The next plain length longer or shorter than a gate is now, the pattern's step being a blank gate's length.
    fn next_gate(&self, held: Option<&Data>, offset: i64) -> String {
        let step = self
            .pattern
            .get_written(file_format::SetlistSetting::STEP_SIZE)
            .or_else(|| {
                self.setlist
                    .get_written(file_format::SetlistSetting::STEP_SIZE)
            })
            .and_then(Data::as_str)
            .and_then(|text| Rational::parse(text).ok())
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
