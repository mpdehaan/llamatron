// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step's values, and how a pattern's rows become them: the rows a step plays from, each draw's three rows and
//! the statements' rows.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::file_format::{Row, CC_ROWS};
use llamatron_model::schema::tables::limits::CC_LANES;

use crate::error::Rendered;
use crate::statements::Statement;
use crate::units::{DRAW_COUNT, STATEMENT_KINDS};

/// The rows a pass plays; the draws' rows are read apart.
const PLAYED_ROWS: &[&str] = &[
    Row::DEGREE,
    Row::GATE,
    Row::DOT,
    Row::ACCIDENTAL,
    Row::OCTAVE,
    Row::CHORD,
    Row::VELOCITY,
    Row::ACCENT,
    Row::PROBABILITY,
    Row::GLIDE,
    Row::TIE,
    Row::RATCHET,
    Row::RATCHET_OFFSET,
    Row::TENSION,
    Row::OMIT,
    Row::INVERSION,
    Row::DOUBLE,
    Row::BASS,
    Row::KEYSWITCH,
    Row::BASS_OCTAVE,
    Row::CHORD_SCALE,
    Row::CC1,
    Row::CC2,
    Row::CC3,
    Row::CC4,
    Row::SLIDE,
    Row::GRAB,
];

/// A draw's rows, AD first: what a step adds of its value to its note and its velocity, and its Reset.
const NOTE_ROWS: [&str; 8] = [
    Row::AD_NOTE,
    Row::BD_NOTE,
    Row::CD_NOTE,
    Row::DD_NOTE,
    Row::ED_NOTE,
    Row::FD_NOTE,
    Row::GD_NOTE,
    Row::HD_NOTE,
];

const VELOCITY_ROWS: [&str; 8] = [
    Row::AD_VELOCITY,
    Row::BD_VELOCITY,
    Row::CD_VELOCITY,
    Row::DD_VELOCITY,
    Row::ED_VELOCITY,
    Row::FD_VELOCITY,
    Row::GD_VELOCITY,
    Row::HD_VELOCITY,
];

const RESET_ROWS: [&str; 8] = [
    Row::AD_RESET,
    Row::BD_RESET,
    Row::CD_RESET,
    Row::DD_RESET,
    Row::ED_RESET,
    Row::FD_RESET,
    Row::GD_RESET,
    Row::HD_RESET,
];

/// Each kind of statement's rows, its register first: Stop, Restart and Mute.
const STATEMENT_ROWS: [[&str; 5]; 3] = [
    [
        Row::STOP_C1,
        Row::STOP_C2,
        Row::STOP_C3,
        Row::STOP_C4,
        Row::STOP_C5,
    ],
    [
        Row::RESTART_C1,
        Row::RESTART_C2,
        Row::RESTART_C3,
        Row::RESTART_C4,
        Row::RESTART_C5,
    ],
    [
        Row::MUTE_C1,
        Row::MUTE_C2,
        Row::MUTE_C3,
        Row::MUTE_C4,
        Row::MUTE_C5,
    ],
];

/// What one step holds on the rows a pass plays.
#[derive(Clone, Debug, Default)]
pub(crate) struct StepValues {
    pub(super) degree: Option<Data>,
    pub(super) gate: Option<Data>,
    pub(super) dot: Option<String>,
    pub(super) accidental: Option<String>,
    pub(super) octave: Option<i64>,
    pub(super) chord: Option<String>,
    pub(super) velocity: Option<i64>,
    pub(super) accent: bool,
    pub(super) probability: Option<i64>,
    pub(super) glide: bool,
    pub(super) tie: bool,
    pub(super) ratchet: Option<i64>,
    pub(super) ratchet_offset: Option<i64>,
    pub(super) tension: Vec<String>,
    pub(super) omit: Option<String>,
    pub(super) inversion: Option<i64>,
    pub(super) double: Option<String>,
    pub(super) bass: Option<String>,
    pub(super) bass_octave: bool,
    pub(super) keyswitch: Vec<i64>,
    pub(super) chord_scale: Option<String>,
    pub(super) cc: [Option<i64>; CC_LANES],
    pub(super) slide: bool,
    pub(super) grab: bool,
    // What the step adds of each draw's value to its note and its velocity, which draws it resets, and its statements.
    pub(super) note_adds: [i64; DRAW_COUNT],
    pub(super) velocity_adds: [i64; DRAW_COUNT],
    pub(super) resets: [bool; DRAW_COUNT],
    pub(super) statements: [Option<Statement>; STATEMENT_KINDS],
}

/// The kinds of a draw's rows in a pattern: what a step adds of the draw to its note and its velocity, and whether it
/// resets it.
#[derive(Clone, Copy)]
enum DrawRow {
    Note,
    Velocity,
    Reset,
}

impl StepValues {
    /// The draws the step's rows use, each once, in the draws' order.
    pub(super) fn draws_used(&self) -> Vec<usize> {
        (0..DRAW_COUNT)
            .filter(|name| self.note_adds[*name] != 0 || self.velocity_adds[*name] != 0)
            .collect()
    }

    pub(super) fn draws_reset(&self) -> Vec<usize> {
        (0..DRAW_COUNT).filter(|name| self.resets[*name]).collect()
    }
}

impl StepValues {
    /// Whether the step's chord rows voice its note or chord: tensions, an omission, an inversion, a doubling or a bass.
    pub(super) fn is_voiced(&self) -> bool {
        !self.tension.is_empty()
            || self.omit.is_some()
            || self.inversion.is_some_and(|inversion| inversion != 0)
            || self.double.is_some()
            || self.bass.is_some()
    }
}

fn text(value: &Data) -> Option<String> {
    (!value.is_null()).then(|| value.as_written())
}

impl StepValues {
    /// Take the step's value on one of the rows a pass plays.
    fn take_played(&mut self, row: &str, value: &Data) {
        match row {
            Row::DEGREE => self.degree = (!value.is_null()).then(|| value.clone()),
            Row::GATE => self.gate = (!value.is_null()).then(|| value.clone()),
            Row::DOT => self.dot = text(value),
            Row::ACCIDENTAL => self.accidental = text(value),
            Row::OCTAVE => self.octave = value.as_i64(),
            Row::CHORD => self.chord = text(value),
            Row::VELOCITY => self.velocity = value.as_i64(),
            Row::ACCENT => self.accent = value.is_truthy(),
            Row::PROBABILITY => self.probability = value.as_i64(),
            Row::GLIDE => self.glide = value.is_truthy(),
            Row::TIE => self.tie = value.is_truthy(),
            Row::RATCHET => self.ratchet = value.as_i64(),
            Row::RATCHET_OFFSET => self.ratchet_offset = value.as_i64(),
            Row::TENSION => {
                self.tension = value
                    .as_list()
                    .unwrap_or(&[])
                    .iter()
                    .map(Data::as_written)
                    .collect();
            }
            Row::OMIT => self.omit = text(value).filter(|omit| !omit.is_empty()),
            Row::INVERSION => self.inversion = value.as_i64(),
            Row::DOUBLE => self.double = text(value).filter(|double| !double.is_empty()),
            Row::BASS => self.bass = text(value).filter(|bass| !bass.is_empty()),
            Row::BASS_OCTAVE => self.bass_octave = value.is_truthy(),
            Row::KEYSWITCH => {
                self.keyswitch = value
                    .as_list()
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(Data::as_i64)
                    .collect();
            }
            Row::CHORD_SCALE => self.chord_scale = text(value).filter(|kind| !kind.is_empty()),
            Row::SLIDE => self.slide = value.is_truthy(),
            Row::GRAB => self.grab = value.is_truthy(),
            lane => {
                self.cc[CC_ROWS.iter().position(|row| *row == lane).unwrap_or(0)] = value.as_i64();
            }
        }
    }

    /// Take the step's value on one of a draw's rows: what it adds to its note or its velocity, or whether it resets.
    fn take_draw(&mut self, kind: DrawRow, name: usize, value: &Data) {
        match kind {
            DrawRow::Note => self.note_adds[name] = value.as_i64().unwrap_or(0),
            DrawRow::Velocity => self.velocity_adds[name] = value.as_i64().unwrap_or(0),
            DrawRow::Reset => self.resets[name] = value.is_truthy(),
        }
    }
}

/// A pattern's steps as a pass plays them: each step's values, and what a pass asks of all of them at once.
pub(crate) struct PatternSteps {
    pub(super) values: Vec<StepValues>,
    /// Whether any step uses or resets a draw.
    pub(super) uses_draws: bool,
    /// Whether any step holds a statement.
    pub(super) has_statements: bool,
}

impl PatternSteps {
    /// A pattern's steps, read from its rows.
    pub(super) fn of(pattern: &Pattern) -> Rendered<PatternSteps> {
        let values = every_step_values(pattern)?;
        let uses_draws = values
            .iter()
            .any(|step| !step.draws_used().is_empty() || !step.draws_reset().is_empty());
        let has_statements = values
            .iter()
            .any(|step| step.statements.iter().any(Option::is_some));
        Ok(PatternSteps {
            values,
            uses_draws,
            has_statements,
        })
    }
}

/// Every step's values on the rows a pass plays.
fn every_step_values(pattern: &Pattern) -> Rendered<Vec<StepValues>> {
    let mut steps = vec![StepValues::default(); pattern.get_steps() as usize];
    for row in PLAYED_ROWS {
        let Some(values) = pattern.row(row) else {
            continue;
        };
        for (step, value) in steps.iter_mut().zip(values) {
            step.take_played(row, value);
        }
    }
    for name in 0..DRAW_COUNT {
        take_draw_rows(pattern, name, &mut steps);
    }
    for (kind, rows) in STATEMENT_ROWS.iter().enumerate() {
        take_statements(pattern, kind, rows, &mut steps);
    }
    Ok(steps)
}

/// Give every step its values on one draw's three rows.
fn take_draw_rows(pattern: &Pattern, name: usize, steps: &mut [StepValues]) {
    for (rows, kind) in [
        (&NOTE_ROWS, DrawRow::Note),
        (&VELOCITY_ROWS, DrawRow::Velocity),
        (&RESET_ROWS, DrawRow::Reset),
    ] {
        let Some(values) = pattern.row(rows[name]) else {
            continue;
        };
        for (step, value) in steps.iter_mut().zip(values) {
            step.take_draw(kind, name, value);
        }
    }
}

/// Give every step its statement of one kind, where any step of the pattern names the kind's register.
fn take_statements(pattern: &Pattern, kind: usize, rows: &[&str], steps: &mut [StepValues]) {
    let held = pattern.row(rows[0]);
    if !held.is_some_and(|values| values.iter().any(Data::is_truthy)) {
        return;
    }
    let columns: Vec<Option<&[Data]>> = rows.iter().map(|row| pattern.row(row)).collect();
    for (place, step) in steps.iter_mut().enumerate() {
        let parts: Vec<Option<&Data>> = columns
            .iter()
            .map(|column| written_at(*column, place))
            .collect();
        step.statements[kind] = Statement::of(&parts);
    }
}

/// What a row holds at a step, or None where the pattern has no such row or the step is blank on it.
fn written_at(column: Option<&[Data]>, place: usize) -> Option<&Data> {
    let value = column?.get(place)?;
    (!value.is_null()).then_some(value)
}
