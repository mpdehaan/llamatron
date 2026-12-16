// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step's values, and how a pattern's rows become them: the rows a step plays from, each draw's three rows and
//! the statements' rows.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::{
    PatternRowWords, ACCIDENTALS, BASS_NOTES, CC_ROWS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS,
    DRAW_VELOCITY_ROWS, OMITTED_ROLES, STATEMENT_ROWS,
};
use llamatron_model::objects::choices::note_doubling::NoteDoubling;
use llamatron_model::objects::pattern::gate_dots::GateDot;
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track::settings::CC_LANES;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::errors;
use llamatron_strings::text::fill;

use crate::error::{refused, Rendered};
use crate::statements::Statement;
use crate::units::{DRAW_COUNT, STATEMENT_KINDS};

/// What a step holds on a row of words: nothing, a word that names none of the row's choices, or what its word
/// names. A word that names nothing changes no note, and the step is still played as one with the row written.
#[derive(Clone, Debug, Default)]
pub(crate) enum RowWord<Named> {
    #[default]
    Blank,
    Unknown,
    Known(Named),
}

impl<Named> RowWord<Named> {
    /// What a step's word on a row names: the choice the row's table gives the word, where it gives one.
    fn of(value: &Data, named: impl Fn(&str) -> Option<Named>) -> RowWord<Named> {
        let Some(word) = text(value).filter(|word| !word.is_empty()) else {
            return RowWord::Blank;
        };
        match named(&word) {
            Some(found) => RowWord::Known(found),
            None => RowWord::Unknown,
        }
    }

    /// Whether the step holds a word on the row, known or not.
    fn is_written(&self) -> bool {
        !matches!(self, RowWord::Blank)
    }

    /// What the step's word names, where it names one of the row's choices.
    pub(super) fn known(&self) -> Option<&Named> {
        match self {
            RowWord::Known(named) => Some(named),
            RowWord::Blank | RowWord::Unknown => None,
        }
    }
}

/// A step's sharp or flat: as its row writes it, and the half steps it moves a scale's note by, none for a word
/// that is neither.
#[derive(Clone, Debug)]
pub(crate) struct StepAccidental {
    pub(super) written: String,
    pub(super) half_steps: i64,
}

impl StepAccidental {
    fn of(value: &Data) -> Option<StepAccidental> {
        let written = text(value)?;
        let found = ACCIDENTALS.iter().find(|(word, _)| *word == written);
        let half_steps = found.map(|(_, half_steps)| *half_steps).unwrap_or(0);
        Some(StepAccidental { written, half_steps })
    }
}

/// Where a step's Bass sits: the scale notes above the chord's root, and the half steps its sharp or flat moves it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BassAbove {
    pub(super) steps: i64,
    pub(super) half_steps: i64,
}

impl BassAbove {
    /// The bass a Bass row's word names.
    fn named(word: &str) -> Option<BassAbove> {
        let (_, parts) = BASS_NOTES.iter().find(|(name, _)| *name == word)?;
        let (steps, half_steps) = (parts[0], parts[1]);
        Some(BassAbove { steps, half_steps })
    }
}

/// The roles a step's Omit row leaves out of its chord, by the row's word.
fn omitted_roles(word: &str) -> Option<&'static [&'static str]> {
    let (_, roles) = OMITTED_ROLES.iter().find(|(name, _)| *name == word)?;
    Some(*roles)
}

/// The scale type a step borrows on its clip's root: as its Chord Scale row writes it, and the type the word names,
/// None for a word that names no scale type, which is refused where the step is played.
#[derive(Clone, Debug)]
pub(crate) struct BorrowedScale {
    written: String,
    kind: Option<ScaleType>,
}

impl BorrowedScale {
    fn of(value: &Data) -> Option<BorrowedScale> {
        let written = text(value).filter(|kind| !kind.is_empty())?;
        let kind = scale_type_written(&written).ok();
        Some(BorrowedScale { written, kind })
    }

    /// The scale type the step borrows, or the refusal of a word that names none.
    pub(super) fn scale_type(&self) -> Rendered<ScaleType> {
        match self.kind {
            Some(kind) => Ok(kind),
            None => scale_type_written(&self.written),
        }
    }
}

/// The scale type a set writes by a name, capitals and spaces aside, or the refusal of a name that is none.
pub(super) fn scale_type_written(written: &str) -> Rendered<ScaleType> {
    let name = written.trim().to_uppercase().replace(' ', "_");
    ScaleType::named(&name)
        .ok_or_else(|| refused(errors::ERR_NO_SUCH_SCALE_TYPE, &[(fill::KIND, &written)]))
}

/// The kinds of statement a step holds, in the order of the statements' rows.
#[derive(Clone, Copy)]
pub(super) enum StatementKind {
    Stop,
    Restart,
    Mute,
}

/// The rows a pass plays; the draws' rows are read apart.
const PLAYED_ROWS: &[&str] = &[
    PatternRowWords::DEGREE,
    PatternRowWords::GATE,
    PatternRowWords::DOT,
    PatternRowWords::ACCIDENTAL,
    PatternRowWords::OCTAVE,
    PatternRowWords::CHORD,
    PatternRowWords::VELOCITY,
    PatternRowWords::ACCENT,
    PatternRowWords::PROBABILITY,
    PatternRowWords::GLIDE,
    PatternRowWords::TIE,
    PatternRowWords::RATCHET,
    PatternRowWords::RATCHET_OFFSET,
    PatternRowWords::TENSION,
    PatternRowWords::OMIT,
    PatternRowWords::INVERSION,
    PatternRowWords::DOUBLE,
    PatternRowWords::BASS,
    PatternRowWords::KEYSWITCH,
    PatternRowWords::BASS_OCTAVE,
    PatternRowWords::CHORD_SCALE,
    PatternRowWords::CC1,
    PatternRowWords::CC2,
    PatternRowWords::CC3,
    PatternRowWords::CC4,
    PatternRowWords::SLIDE,
    PatternRowWords::GRAB,
];

/// What one step holds on the rows a pass plays.
#[derive(Clone, Debug, Default)]
pub(crate) struct StepValues {
    pub(super) degree: Option<Data>,
    pub(super) gate: Option<Data>,
    pub(super) dot: Option<GateDot>,
    pub(super) accidental: Option<StepAccidental>,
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
    pub(super) omit: RowWord<&'static [&'static str]>,
    pub(super) inversion: Option<i64>,
    pub(super) double: RowWord<NoteDoubling>,
    pub(super) bass: RowWord<BassAbove>,
    pub(super) bass_octave: bool,
    pub(super) keyswitch: Vec<i64>,
    pub(super) chord_scale: Option<BorrowedScale>,
    pub(super) cc: [Option<i64>; CC_LANES],
    pub(super) slide: bool,
    pub(super) grab: bool,
    // What the step adds of each draw's value to its note and its velocity, which draws it resets, and its statements.
    pub(super) note_adds: [i64; DRAW_COUNT],
    pub(super) velocity_adds: [i64; DRAW_COUNT],
    pub(super) resets: [bool; DRAW_COUNT],
    pub(super) statements: [Option<Statement>; STATEMENT_KINDS],
    /// The step's hits in a kit pattern, each with its sound.
    pub(super) hits: Vec<(i64, KitHit)>,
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
            || self.omit.is_written()
            || self.inversion.is_some_and(|inversion| inversion != 0)
            || self.double.is_written()
            || self.bass.is_written()
    }

    /// The step's sharp or flat as its row writes it, or nothing.
    pub(super) fn accidental_written(&self) -> &str {
        match &self.accidental {
            Some(accidental) => &accidental.written,
            None => "",
        }
    }

    /// The half steps the step's sharp or flat moves its note by.
    pub(super) fn accidental_half_steps(&self) -> i64 {
        match &self.accidental {
            Some(accidental) => accidental.half_steps,
            None => 0,
        }
    }

    /// The step's statement of a kind, where it holds one.
    pub(super) fn statement(&self, kind: StatementKind) -> Option<&Statement> {
        self.statements[kind as usize].as_ref()
    }
}

fn text(value: &Data) -> Option<String> {
    (!value.is_null()).then(|| value.as_written())
}

impl StepValues {
    /// Take the step's value on one of the rows a pass plays.
    fn take_played(&mut self, row: &str, value: &Data) {
        match row {
            PatternRowWords::DEGREE => self.degree = (!value.is_null()).then(|| value.clone()),
            PatternRowWords::GATE => self.gate = (!value.is_null()).then(|| value.clone()),
            PatternRowWords::DOT => self.dot = text(value).as_deref().and_then(GateDot::named),
            PatternRowWords::ACCIDENTAL => self.accidental = StepAccidental::of(value),
            PatternRowWords::OCTAVE => self.octave = value.as_i64(),
            PatternRowWords::CHORD => self.chord = text(value),
            PatternRowWords::VELOCITY => self.velocity = value.as_i64(),
            PatternRowWords::ACCENT => self.accent = value.is_truthy(),
            PatternRowWords::PROBABILITY => self.probability = value.as_i64(),
            PatternRowWords::GLIDE => self.glide = value.is_truthy(),
            PatternRowWords::TIE => self.tie = value.is_truthy(),
            PatternRowWords::RATCHET => self.ratchet = value.as_i64(),
            PatternRowWords::RATCHET_OFFSET => self.ratchet_offset = value.as_i64(),
            PatternRowWords::TENSION => {
                self.tension =
                    value.as_list().unwrap_or(&[]).iter().map(Data::as_written).collect();
            }
            PatternRowWords::OMIT => self.omit = RowWord::of(value, omitted_roles),
            PatternRowWords::INVERSION => self.inversion = value.as_i64(),
            PatternRowWords::DOUBLE => {
                self.double = RowWord::of(value, NoteDoubling::from_word);
            }
            PatternRowWords::BASS => self.bass = RowWord::of(value, BassAbove::named),
            PatternRowWords::BASS_OCTAVE => self.bass_octave = value.is_truthy(),
            PatternRowWords::KEYSWITCH => {
                self.keyswitch =
                    value.as_list().unwrap_or(&[]).iter().filter_map(Data::as_i64).collect();
            }
            PatternRowWords::CHORD_SCALE => self.chord_scale = BorrowedScale::of(value),
            PatternRowWords::SLIDE => self.slide = value.is_truthy(),
            PatternRowWords::GRAB => self.grab = value.is_truthy(),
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
        let has_statements = values.iter().any(|step| step.statements.iter().any(Option::is_some));
        Ok(PatternSteps { values, uses_draws, has_statements })
    }
}

/// Every step's values on the rows a pass plays.
fn every_step_values(pattern: &Pattern) -> Rendered<Vec<StepValues>> {
    let mut steps = vec![StepValues::default(); pattern.step_count() as usize];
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
    for (kind, (_, rows)) in STATEMENT_ROWS.iter().enumerate() {
        take_statements(pattern, kind, rows, &mut steps);
    }
    if pattern.get(&TRACK_TYPE) == TrackType::Kit {
        for (place, step) in steps.iter_mut().enumerate() {
            step.hits = pattern.hits().on_step(place);
        }
    }
    Ok(steps)
}

/// Give every step its values on one draw's three rows.
fn take_draw_rows(pattern: &Pattern, name: usize, steps: &mut [StepValues]) {
    for (rows, kind) in [
        (DRAW_NOTE_ROWS, DrawRow::Note),
        (DRAW_VELOCITY_ROWS, DrawRow::Velocity),
        (DRAW_RESET_ROWS, DrawRow::Reset),
    ] {
        let (_, row) = rows[name];
        let Some(values) = pattern.row(row) else {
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
        let parts: Vec<Option<&Data>> =
            columns.iter().map(|column| written_at(*column, place)).collect();
        step.statements[kind] = Statement::of(&parts);
    }
}

/// What a row holds at a step, or None where the pattern has no such row or the step is blank on it.
fn written_at(column: Option<&[Data]>, place: usize) -> Option<&Data> {
    let value = column?.get(place)?;
    (!value.is_null()).then_some(value)
}
