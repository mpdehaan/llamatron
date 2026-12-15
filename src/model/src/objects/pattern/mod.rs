// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern as a set stores it: its count of steps, its settings, reached through their declarations
//! (`pattern.get(&DIRECTION)`, `pattern.set(&GROUP, value)`), and its rows, each a list of a value a step, kept as
//! each row's kind keeps them and written back leaving out the rows with nothing in them, so that files stay short; and
//! its operations but its munges: Size, Load over, and Reconfigure, which lists Load over and the settings it asks.

pub mod chord_tones;
pub mod gate_dots;
pub mod keyswitches;
pub mod kit_hits;
pub mod kit_rows;
pub mod munge_table;
mod munges;
pub mod notes;
pub mod rows;
pub(crate) mod settings;
pub(crate) mod step_checks;
pub mod voice_leading;
pub mod whole_pattern;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::typed::WholeRange;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_math::Rational;
use llamatron_strings::spoken::as_words;
use llamatron_strings::text::fill;
use llamatron_strings::text::marks::MSG_ANY_SCALE_LENGTH;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, legends, messages, named};

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::PatternRef;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::commands::prompt::{Answer, Check, Choice, ChoiceRow, Prompt, Question, TextBox};
use crate::constants::problem_keys;
use crate::fields::field_edits::FieldEdit;
use crate::file::constants::file_format;
use crate::file::constants::file_format::{
    PatternRowWords, PatternWords, StepStatement, TrackWords, CC_ROWS, CHORD_ROWS, PATTERN_ROWS,
    PITCH_ROWS, STATEMENT_OF_ROW, STATEMENT_ROWS,
};
use crate::objects::choices::step_direction::StepDirection;
use crate::objects::generators::constants::generators;
use crate::objects::instrument::previews::preview_instrument;
use crate::objects::pattern::kit_hits::{HitPlace, KitHit, KitHits};
use crate::objects::pattern::notes::{scales_of_pattern, shown_pattern_name};
use crate::objects::pattern::rows::{described, plain_data, Plain, RowStorage};
use crate::objects::pattern::settings::pattern_layout;
pub use crate::objects::pattern::settings::{
    DIRECTION, ENTRY_SIZE, GROUP, MAX_SCALE_LENGTH, MAX_STEP_SIZE, MIN_SCALE_LENGTH, SCALE_LENGTH,
    STEP_SIZE, TIME_SIGNATURE,
};
use crate::objects::pattern::step_checks::taken_step_at;
use crate::objects::pattern::whole_pattern::{
    change_pattern, choose_pattern, patterns_to_load_over, WholePattern,
};
use crate::objects::setlist::uses::counted;
use crate::objects::setlist::Setlist;
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::schema::validation::fraction_data;

/// The fewest steps a pattern has.
pub const MIN_STEPS: i64 = 1;
/// The most steps a pattern has.
pub const MAX_STEPS: i64 = 4096;

#[derive(Clone, Debug, PartialEq)]
pub struct Pattern {
    steps: i128,
    settings: Settings,
    rows: Vec<Option<Vec<Data>>>,
    /// The hits of a kit pattern, none in a pattern of any other kind.
    hits: KitHits,
}

fn kind_of(row: &str) -> RowStorage {
    match described(row) {
        Some(description) => description.kind,
        None => RowStorage::Plain,
    }
}

/// Whether a rest still holds a row's value: its CC values, its slide and the draws' rows.
pub(super) fn is_held_by_rest(row: &str) -> bool {
    described(row).is_some_and(|description| description.held_by_rest)
}

/// The rows of a statement that starts a pattern over.
fn restart_rows() -> &'static [&'static str] {
    lookup(STATEMENT_ROWS, &StepStatement::RESTART).copied().unwrap_or(&[])
}

/// Interleaving doubles a pattern's steps; and the half a smoothed value is rounded by.
const INTERLEAVED: i128 = 2;
const ROUNDING: f64 = 0.5;

/// A step's chosen set as a pattern keeps it: the chosen in the choices' order, or nothing where none is chosen.
fn in_order(chosen: &Data, choices: &[Plain]) -> Data {
    let items = chosen.as_list().unwrap_or(&[]);
    let ordered: Vec<Data> =
        choices.iter().map(plain_data).filter(|choice| items.contains(choice)).collect();
    if ordered.is_empty() {
        return Data::Null;
    }
    Data::List(ordered)
}

/// A row's values as the pattern keeps them.
fn read_row(row: &str, values: &[Data]) -> Vec<Data> {
    match kind_of(row) {
        RowStorage::ChosenSet(choices) => values
            .iter()
            .map(|value| if value.is_null() { Data::Null } else { in_order(value, choices) })
            .collect(),
        _ => values.to_vec(),
    }
}

/// What a step holds on a row when nothing is set, as the row's description says: off on an on or off row, 0 on a row
/// whose blank is 0, and nothing otherwise.
fn blank(row: &str) -> Data {
    match described(row) {
        Some(description) => plain_data(&description.blank),
        None => Data::Null,
    }
}

/// Whether a row has any step that isn't its blank, which is what makes it worth writing.
fn holds_something(row: &str, values: &[Data]) -> bool {
    let blank = blank(row);
    values.iter().any(|value| !value.is_null() && *value != blank)
}

/// A row as a file writes it: an on or off row as true and false.
fn written_row(row: &str, values: &[Data]) -> Vec<Data> {
    match kind_of(row) {
        RowStorage::Toggle => values.iter().map(|value| Data::Bool(value.is_truthy())).collect(),
        _ => values.to_vec(),
    }
}

/// Fill the steps between two given values of a row from a straight line between them, each step the test passes.
fn fill_line(values: &mut [Data], (start, end): (usize, usize), filled: impl Fn(usize) -> bool) {
    let (from, to) = (number(&values[start]), number(&values[end]));
    for step in start + 1..end {
        if !filled(step) {
            continue;
        }
        let along = from + (to - from) * (step - start) as f64 / (end - start) as f64;
        values[step] = Data::Whole((along + ROUNDING).floor() as i128);
    }
}

impl Pattern {
    /// A pattern from a file's data, its steps checked and its settings, and each row a list of a value a step.
    pub fn from_data(data: &Data) -> Result<Pattern, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(errors::ERR_PATTERN_EXPECTED_SETTINGS.to_string()));
        }
        let steps = data
            .get(PatternWords::STEPS)
            .and_then(Data::as_whole)
            .filter(|steps| *steps >= MIN_STEPS as i128);
        let Some(steps) = steps else {
            let found = data.get(PatternWords::STEPS).cloned().unwrap_or(Data::Null);
            return Err(NearestValueError::new(named(
                errors::ERR_BAD_STEPS,
                &[
                    (fill::LOWEST, MIN_STEPS.into()),
                    (file_format::StatementPart::VALUE, (&found).into()),
                ],
            )));
        };
        let settings = pattern_layout().settings_of(data);
        let kind = settings.get(&TRACK_TYPE);
        let drum = kind.is_drum();
        let hits = if kind == TrackType::Kit {
            KitHits::from_data(data.get(PatternWords::VOICES), steps as usize)?
        } else {
            KitHits::default()
        };
        let mut rows = Vec::with_capacity(PATTERN_ROWS.len());
        for row in PATTERN_ROWS {
            let values = match data.get(row) {
                None | Some(Data::Null) => None,
                Some(Data::List(values)) => {
                    let taken: Vec<Data> = (0..steps as usize)
                        .map(|step| taken_step_at(row, values, step, drum))
                        .collect();
                    Some(read_row(row, &taken))
                }
                Some(found) => {
                    return Err(NearestValueError::new(named(
                        errors::ERR_ROW_WRONG_LENGTH,
                        &[
                            (problem_keys::ROW, (*row).into()),
                            (PatternWords::STEPS, (steps as i64).into()),
                            (file_format::StatementPart::VALUE, found.into()),
                        ],
                    )));
                }
            };
            rows.push(values);
        }
        let mut pattern = Pattern { steps, settings, rows, hits };
        pattern.empty_tied_notes()?;
        Ok(pattern)
    }

    /// Empty each step that both ties the note before it on and has a note or grabs one of its own, since a tied step
    /// plays nothing of its own: the tie and the note both go, the step a rest.
    fn empty_tied_notes(&mut self) -> Result<(), NearestValueError> {
        let Some(ties) = self.row(PatternRowWords::TIE) else { return Ok(()) };
        let tied: Vec<usize> = (0..ties.len()).filter(|step| ties[*step].is_truthy()).collect();
        let tied_notes: Vec<usize> =
            tied.into_iter().filter(|step| self.has_sound(*step)).collect();
        for step in tied_notes {
            if let Some(Some(ties)) =
                Self::place_of(PatternRowWords::TIE).map(|place| &mut self.rows[place])
            {
                ties[step] = blank(PatternRowWords::TIE);
            }
            self.clear_sound(step)?;
        }
        Ok(())
    }

    pub fn step_count(&self) -> i128 {
        self.steps
    }

    /// Whether it plays drums: one drum, or a kit.
    pub fn is_drum(&self) -> bool {
        self.get(&TRACK_TYPE).is_drum()
    }

    pub fn hits(&self) -> &KitHits {
        &self.hits
    }

    /// Put a hit of a kit's sound on a step, or take it out with None.
    pub fn set_hit(
        &mut self,
        sound: i64,
        step: usize,
        hit: Option<KitHit>,
    ) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        let step_count = self.steps as usize;
        let place = HitPlace { sound, step, step_count };
        self.hits.set(place, hit);
        Ok(())
    }

    /// Whether a step plays something: a degree, a grab, or a kit's hit.
    pub fn has_sound(&self, step: usize) -> bool {
        if self.get(&TRACK_TYPE) == TrackType::Kit {
            return !self.hits.on_step(step).is_empty();
        }
        let at = |row: &str| {
            self.row(row).and_then(|values| values.get(step)).filter(|value| !value.is_null())
        };
        at(PatternRowWords::DEGREE).is_some()
            || at(PatternRowWords::GRAB).is_some_and(Data::is_true)
    }

    /// Whether a step plays a note, holds one with a tie or sends a CC value.
    pub fn holds_anything(&self, step: usize) -> bool {
        let at = |row: &str| {
            self.row(row).and_then(|values| values.get(step)).filter(|value| !value.is_null())
        };
        self.has_sound(step)
            || at(PatternRowWords::TIE).is_some_and(Data::is_true)
            || CC_ROWS.iter().any(|row| at(row).is_some())
    }

    /// How many steps from a place onward hold anything, which shortening the pattern there would lose.
    pub fn steps_with_anything_from(&self, start: usize) -> usize {
        (start..self.step_count().max(0) as usize).filter(|step| self.holds_anything(*step)).count()
    }

    /// Whether any step plays something.
    pub fn has_note_steps(&self) -> bool {
        (0..self.step_count().max(0) as usize).any(|step| self.has_sound(step))
    }

    /// A row's values, or None for a row the pattern doesn't have.
    pub fn row(&self, row: &str) -> Option<&[Data]> {
        let place = PATTERN_ROWS.iter().position(|name| *name == row)?;
        self.rows[place].as_deref()
    }

    /// Its steps, its settings and its rows, leaving out rows with nothing in them.
    pub fn to_data(&self) -> Data {
        let mut pairs = vec![(PatternWords::STEPS, Data::Whole(self.steps))];
        pairs.extend(pattern_layout().written(&self.settings));
        for (row, values) in PATTERN_ROWS.iter().zip(&self.rows) {
            if let Some(values) = values.as_ref().filter(|values| holds_something(row, values)) {
                pairs.push((row, Data::List(written_row(row, values))));
            }
        }
        if let Some(voices) = self.hits.to_data() {
            pairs.push((PatternWords::VOICES, voices));
        }
        Data::map_of(pairs)
    }
}

/// A step's value as a step of its own may hold it: a list is a copy, so that two steps never share one.
fn own_step_value(value: &Data) -> Data {
    value.clone()
}

impl Pattern {
    /// A row's place among the rows, which every row has.
    fn place_of(row: &str) -> Option<usize> {
        PATTERN_ROWS.iter().position(|name| *name == row)
    }

    /// A row's values as held, made blank first where no step used it.
    fn row_mut(&mut self, row: &str) -> Option<&mut Vec<Data>> {
        let place = Self::place_of(row)?;
        let steps = self.steps as usize;
        Some(self.rows[place].get_or_insert_with(|| vec![blank(row); steps]))
    }

    /// Refuse a step the pattern does not have.
    fn check_step(&self, step: i128) -> Result<(), NearestValueError> {
        if step < 0 || step >= self.steps {
            return Err(NearestValueError::new(named(
                errors::ERR_PATTERN_NO_SUCH_STEP,
                &[
                    (generators::STEP, (step as i64).into()),
                    (PatternWords::STEPS, (self.steps as i64).into()),
                ],
            )));
        }
        Ok(())
    }

    /// Set one step's value on a row, where None makes the step blank there.
    pub fn set_value(
        &mut self,
        row: &str,
        step: usize,
        value: Option<Data>,
    ) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        let kept = match value {
            None => blank(row),
            Some(value) => match kind_of(row) {
                RowStorage::ChosenSet(choices) => in_order(&value, choices),
                _ => value,
            },
        };
        if let Some(values) = self.row_mut(row) {
            values[step] = kept;
        }
        Ok(())
    }

    /// Empty a step of its note, keeping only what a rest can hold, and the ties on the steps right after it, which held
    /// that note.
    pub fn clear_sound(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        self.hits.clear_step(step);
        for (row, values) in PATTERN_ROWS.iter().zip(self.rows.iter_mut()) {
            if let Some(values) = values.as_mut().filter(|_| !is_held_by_rest(row)) {
                values[step] = blank(row);
            }
        }
        if let Some(Some(ties)) =
            Self::place_of(PatternRowWords::TIE).map(|place| &mut self.rows[place])
        {
            let mut later = step + 1;
            while later < ties.len() && ties[later].is_truthy() {
                ties[later] = blank(PatternRowWords::TIE);
                later += 1;
            }
        }
        Ok(())
    }

    /// Change how many steps it has, cutting steps off the end or adding empty ones.
    pub fn set_steps(&mut self, steps: i128) -> Result<(), NearestValueError> {
        if steps < MIN_STEPS as i128 {
            return Err(NearestValueError::new(named(
                errors::ERR_BAD_STEPS,
                &[
                    (fill::LOWEST, MIN_STEPS.into()),
                    (file_format::StatementPart::VALUE, (steps as i64).into()),
                ],
            )));
        }
        for (row, values) in PATTERN_ROWS.iter().zip(self.rows.iter_mut()) {
            if let Some(values) = values.as_mut() {
                values.resize(steps as usize, blank(row));
            }
        }
        self.hits.set_steps(steps as usize);
        self.steps = steps;
        Ok(())
    }

    /// Put an empty step before a step, or at the end where step is the number of steps.
    pub fn insert_step(&mut self, step: usize) -> Result<(), NearestValueError> {
        if step as i128 > self.steps {
            return Err(NearestValueError::new(named(
                errors::ERR_PATTERN_NO_SUCH_STEP,
                &[
                    (generators::STEP, (step as i64).into()),
                    (PatternWords::STEPS, (self.steps as i64).into()),
                ],
            )));
        }
        for (row, values) in PATTERN_ROWS.iter().zip(self.rows.iter_mut()) {
            if let Some(values) = values.as_mut() {
                values.insert(step, blank(row));
            }
        }
        self.hits.insert_step(step);
        self.steps += 1;
        Ok(())
    }

    /// Take a step out, which a pattern with only one step cannot do.
    pub fn remove_step(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        if self.steps <= MIN_STEPS as i128 {
            return Err(NearestValueError::new(named(
                errors::ERR_BAD_STEPS,
                &[
                    (fill::LOWEST, MIN_STEPS.into()),
                    (file_format::StatementPart::VALUE, ((self.steps - 1) as i64).into()),
                ],
            )));
        }
        for values in self.rows.iter_mut().flatten() {
            values.remove(step);
        }
        self.hits.remove_step(step);
        self.steps -= 1;
        Ok(())
    }

    /// Put the steps in a new order, given as the old place of each new step, every value of a step moving together.
    pub(crate) fn rearrange(&mut self, order: &[usize]) -> Result<(), NearestValueError> {
        let mut sorted = order.to_vec();
        sorted.sort_unstable();
        if sorted != (0..self.steps as usize).collect::<Vec<_>>() {
            return Err(NearestValueError::new(named(
                errors::ERR_PATTERN_NOT_AN_ORDER,
                &[(generators::ORDER, format!("{order:?}").as_str().into())],
            )));
        }
        self.take_steps(order)
    }

    /// Make the pattern of its own steps in a new order, a step coming more than once where it is given more than once: the
    /// pattern is then as long as the order. The first step never starts the pattern over, since it would never get past it.
    pub fn take_steps(&mut self, order: &[usize]) -> Result<(), NearestValueError> {
        if order.is_empty()
            || order.len() > MAX_STEPS as usize
            || order.iter().any(|step| *step as i128 >= self.steps)
        {
            return Err(NearestValueError::new(named(
                errors::ERR_PATTERN_NOT_AN_ORDER,
                &[(generators::ORDER, format!("{order:?}").as_str().into())],
            )));
        }
        for values in self.rows.iter_mut().flatten() {
            *values = order.iter().map(|step| own_step_value(&values[*step])).collect();
        }
        self.hits.take_steps(order);
        self.steps = order.len() as i128;
        for row in restart_rows() {
            if let Some(Some(values)) = Self::place_of(row).map(|place| &mut self.rows[place]) {
                values[0] = blank(row);
            }
        }
        Ok(())
    }

    /// Blank every step of some rows.
    pub fn clear_rows(&mut self, rows: &[&str]) {
        let steps = self.steps as usize;
        for row in rows {
            if let Some(Some(values)) = Self::place_of(row).map(|place| &mut self.rows[place]) {
                *values = vec![blank(row); steps];
            }
        }
    }

    /// Whether another pattern's steps can be put among its own: both are of one kind, and neither is a kit's.
    fn mixes_with(&self, other: &Pattern) -> bool {
        self.get(&TRACK_TYPE) == other.get(&TRACK_TYPE) && self.get(&TRACK_TYPE) != TrackType::Kit
    }

    /// Put a step of another pattern after each of its own, so that it is twice as long, the other's steps read round and
    /// round; the other is not changed.
    pub fn interleave(&mut self, other: &Pattern) -> Result<(), NearestValueError> {
        if self.steps * INTERLEAVED > MAX_STEPS as i128 || !self.mixes_with(other) {
            return Err(NearestValueError::new(errors::ERR_PATTERN_CANNOT_INTERLEAVE.to_string()));
        }
        let steps = self.steps as usize;
        for (place, row) in PATTERN_ROWS.iter().enumerate() {
            if self.rows[place].is_none() && other.rows[place].is_none() {
                continue;
            }
            let own = self.rows[place].clone().unwrap_or_else(|| vec![blank(row); steps]);
            let others =
                other.rows[place].clone().unwrap_or_else(|| vec![blank(row); other.steps as usize]);
            let mut woven = Vec::with_capacity(steps * INTERLEAVED as usize);
            for (step, value) in own.iter().enumerate() {
                woven.push(value.clone());
                woven.push(own_step_value(&others[step % others.len()]));
            }
            self.rows[place] = Some(woven);
        }
        self.steps *= INTERLEAVED;
        Ok(())
    }

    /// Add another pattern's steps after its own last, or before the step at a place, 0 for before its first; the other is
    /// not changed.
    pub fn splice(&mut self, other: &Pattern, at: Option<usize>) -> Result<(), NearestValueError> {
        let at = at.unwrap_or(self.steps as usize);
        if at as i128 > self.steps {
            return Err(NearestValueError::new(named(
                errors::ERR_PATTERN_NO_SUCH_STEP,
                &[
                    (generators::STEP, (at as i64).into()),
                    (PatternWords::STEPS, (self.steps as i64).into()),
                ],
            )));
        }
        if self.steps + other.steps > MAX_STEPS as i128 || !self.mixes_with(other) {
            return Err(NearestValueError::new(errors::ERR_PATTERN_CANNOT_INTERLEAVE.to_string()));
        }
        let steps = self.steps as usize;
        for (place, row) in PATTERN_ROWS.iter().enumerate() {
            if self.rows[place].is_none() && other.rows[place].is_none() {
                continue;
            }
            let own = self.rows[place].clone().unwrap_or_else(|| vec![blank(row); steps]);
            let others =
                other.rows[place].clone().unwrap_or_else(|| vec![blank(row); other.steps as usize]);
            let mut spliced = own[..at].to_vec();
            spliced.extend(others.iter().map(own_step_value));
            spliced.extend(own[at..].iter().cloned());
            self.rows[place] = Some(spliced);
        }
        self.steps += other.steps;
        Ok(())
    }

    /// Fill the blank steps between two values of each of some rows from a straight line between the two; with notes_only,
    /// a step that plays nothing is left blank, though it still counts along the line.
    pub(crate) fn smooth_rows(&mut self, rows: &[&str], notes_only: bool) {
        let sounding: Vec<bool> =
            (0..self.steps as usize).map(|step| self.has_sound(step)).collect();
        for row in rows {
            let Some(Some(values)) = Self::place_of(row).map(|place| &mut self.rows[place]) else {
                continue;
            };
            let given: Vec<usize> = values
                .iter()
                .enumerate()
                .filter(|(_, value)| !value.is_null())
                .map(|(step, _)| step)
                .collect();
            for pair in given.windows(PAIR) {
                let filled = |step: usize| !notes_only || sounding[step];
                fill_line(values, (pair[0], pair[1]), filled);
            }
        }
    }

    /// Fill the blank steps between two values of each CC row.
    pub fn smooth_ccs(&mut self) {
        self.smooth_rows(CC_ROWS, false);
    }

    /// Fill the blank velocities between two typed ones, on the steps that play a note.
    pub fn smooth_velocity(&mut self) {
        let notes_only = true;
        self.smooth_rows(&[PatternRowWords::VELOCITY], notes_only);
    }

    /// Blank everything a step holds but which notes it plays: its degree, octave, sharp or flat and chord stay.
    pub fn clear_all_but_pitch(&mut self) {
        let rows: Vec<&str> =
            PATTERN_ROWS.iter().copied().filter(|row| !PITCH_ROWS.contains(row)).collect();
        self.clear_rows(&rows);
    }

    /// Blank every step's chord, with its tensions, borrowed scale and inversion, leaving the note each chord was built on.
    pub fn clear_chords(&mut self) {
        self.clear_rows(CHORD_ROWS);
    }

    /// Blank every step's statements about the draws.
    pub fn clear_statements(&mut self) {
        let rows: Vec<&str> = STATEMENT_OF_ROW.iter().map(|(row, _)| *row).collect();
        self.clear_rows(&rows);
    }

    /// The order of its steps, for the rearranging munges.
    fn every_step(&self) -> Vec<usize> {
        (0..self.steps as usize).collect()
    }

    /// Add its steps again after the last, backwards, so that it plays forward and then back and is twice as long.
    pub fn mirror(&mut self) -> Result<(), NearestValueError> {
        let mut order = self.every_step();
        order.extend(self.every_step().into_iter().rev());
        self.take_steps(&order)
    }

    /// Add a copy of the steps from first through last after the last step.
    pub fn repeat_at_end(&mut self, first: usize, last: usize) -> Result<(), NearestValueError> {
        self.check_step(first as i128)?;
        self.check_step(last as i128)?;
        let mut order = self.every_step();
        order.extend(first..=last);
        self.take_steps(&order)
    }

    /// Put a copy of the steps from first through last before the first step.
    pub fn repeat_at_start(&mut self, first: usize, last: usize) -> Result<(), NearestValueError> {
        self.check_step(first as i128)?;
        self.check_step(last as i128)?;
        let mut order: Vec<usize> = (first..=last).collect();
        order.extend(self.every_step());
        self.take_steps(&order)
    }

    /// Turn the pattern so many steps to the left, or to the right when negative.
    pub fn roll(&mut self, steps: i64) -> Result<(), NearestValueError> {
        let count = self.steps as i64;
        let order: Vec<usize> =
            (0..count).map(|step| (step + steps).rem_euclid(count) as usize).collect();
        self.take_steps(&order)
    }

    /// Turn a step and every step before it one step to the left among themselves.
    pub fn roll_through(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        let order = self.every_step();
        let mut turned: Vec<usize> = order[1..=step].to_vec();
        turned.push(0);
        turned.extend(order[step + 1..].iter().copied());
        self.take_steps(&turned)
    }

    /// Turn a step and every step after it one step to the right among themselves.
    pub fn roll_from(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        let order = self.every_step();
        let last = order.len() - 1;
        let mut turned: Vec<usize> = order[..step].to_vec();
        turned.push(last);
        turned.extend(order[step..last].iter().copied());
        self.take_steps(&turned)
    }

    /// Reverse every step after a step.
    pub fn reverse_after(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        let order = self.every_step();
        let mut turned: Vec<usize> = order[..=step].to_vec();
        turned.extend(order[step + 1..].iter().rev().copied());
        self.rearrange(&turned)
    }

    /// Reverse every step before a step.
    pub fn reverse_before(&mut self, step: usize) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        let order = self.every_step();
        let mut turned: Vec<usize> = order[..step].iter().rev().copied().collect();
        turned.extend(order[step..].iter().copied());
        self.rearrange(&turned)
    }

    /// Reverse the whole pattern, so that its last step plays first.
    pub fn reverse(&mut self) -> Result<(), NearestValueError> {
        let order: Vec<usize> = self.every_step().into_iter().rev().collect();
        self.rearrange(&order)
    }

    /// Swap what's before a step with what's after it, and return where the step ends up.
    pub fn pivot_around(&mut self, step: usize) -> Result<usize, NearestValueError> {
        self.check_step(step as i128)?;
        let order = self.every_step();
        let after = &order[step + 1..];
        let mut turned: Vec<usize> = after.to_vec();
        turned.push(step);
        turned.extend(order[..step].iter().copied());
        let place = after.len();
        self.rearrange(&turned)?;
        Ok(place)
    }
}

/// A blank pattern's data, as the file writes it: its steps, its group, what marks its kind, and the scale length it is
/// written for.
fn blank_data(steps: i64, group: Option<&str>, kind: TrackType, scale_length: Option<i64>) -> Data {
    let mut pairs = vec![(Data::text(PatternWords::STEPS), Data::whole(steps))];
    if let Some(group) = group {
        pairs.push((Data::text(PatternWords::GROUP), Data::text(group)));
    }
    if kind.is_drum() {
        pairs.push((Data::text(TrackWords::TRACK_TYPE), Data::text(kind.word())));
    }
    if let Some(length) = scale_length.filter(|_| !kind.is_drum()) {
        pairs.push((Data::text(PatternWords::SCALE_LENGTH), Data::whole(length)));
    }
    Data::Map(pairs)
}

/// A number, whole or not, as a float, 0 for anything else.
fn number(value: &Data) -> f64 {
    match value {
        Data::Whole(whole) => *whole as f64,
        Data::Float(float) => *float,
        _ => 0.0,
    }
}

impl Pattern {
    /// Give a step a statement of a kind about the draws, written across the kind's five rows, or None to take the step's
    /// away; the first step never starts the pattern over.
    pub fn set_statement(
        &mut self,
        kind: &str,
        step: usize,
        statement: Option<&Data>,
    ) -> Result<(), NearestValueError> {
        self.check_step(step as i128)?;
        if statement.is_some() && kind == StepStatement::RESTART && step == 0 {
            return Err(NearestValueError::new(errors::ERR_RESTART_ON_FIRST_STEP.to_string()));
        }
        let rows = lookup(STATEMENT_ROWS, &kind).copied().unwrap_or(&[]);
        let parts = file_format::STATEMENT_PARTS;
        for (row, part) in rows.iter().zip(parts) {
            let value = statement.and_then(|statement| statement.get(part)).cloned();
            let place = Self::place_of(row);
            if value.is_none() && place.is_none_or(|place| self.rows[place].is_none()) {
                continue;
            }
            if let Some(values) = self.row_mut(row) {
                values[step] = value.unwrap_or(Data::Null);
            }
        }
        Ok(())
    }
}

impl Pattern {
    /// A blank pattern of a number of steps, in a group or none, for a kind of track, written for a scale of a number of
    /// notes where one is given and the pattern is not for drums.
    pub fn blank_for_scale(
        steps: i64,
        group: Option<&str>,
        kind: TrackType,
        scale_length: Option<i64>,
    ) -> Result<Pattern, NearestValueError> {
        Pattern::from_data(&blank_data(steps, group, kind, scale_length))
    }

    /// A blank pattern of a number of steps, in a group or none, for a kind of track, each step a length long.
    pub fn blank(
        steps: i64,
        group: Option<&str>,
        kind: TrackType,
        step_size: Rational,
    ) -> Result<Pattern, NearestValueError> {
        let mut data = blank_data(steps, group, kind, None);
        data.set(PatternWords::STEP_SIZE, fraction_data(step_size));
        Pattern::from_data(&data)
    }

    /// Sets the type of track the pattern is for; a drum or kit pattern plays no scale, so it loses its scale length.
    pub fn set_track_type(&mut self, kind: Option<TrackType>) -> Result<(), ValueError> {
        self.set(&TRACK_TYPE, kind)?;
        if self.is_drum() {
            self.set(&SCALE_LENGTH, None)?;
        }
        Ok(())
    }

    /// The octave of the pattern's first step with one, or None.
    pub fn first_octave(&self) -> Option<i64> {
        self.row(PatternRowWords::OCTAVE)?
            .iter()
            .find_map(|octave| octave.as_whole())
            .map(|octave| octave as i64)
    }
}

impl HasSettings for Pattern {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Pattern {
    /// A pattern of one blank step set to the settings.
    fn of(settings: Settings) -> Pattern {
        let rows = vec![None; PATTERN_ROWS.len()];
        Pattern { steps: MIN_STEPS as i128, settings, rows, hits: KitHits::default() }
    }

    fn layout() -> ObjectLayout<Pattern> {
        pattern_layout()
    }
}

/// The steps a pattern may have, as Size asks for them.
pub const STEPS_RANGE: WholeRange =
    WholeRange { lowest: MIN_STEPS, highest: MAX_STEPS, refusal: errors::ERR_STEPS_OUT_OF_RANGE };

/// Size: the steps asked, the pattern's own in the box first, then whether to cut steps that hold anything.
pub static SIZE: Operation =
    Operation::asks_each(ActionTitle::SIZE, size_prompt, Change::Edit(apply_size));

/// Load over: the set's other patterns of the pattern's kind listed, then whether to replace the notes it has.
pub static LOAD_OVER: Operation =
    Operation::asks_each(ActionTitle::LOAD_OVER, load_over_prompt, Change::Edit(apply_load_over));

/// Reconfigure: what it changes listed, the one chosen asking its own prompts.
pub static RECONFIGURE: Operation = Operation::asks_each(
    ActionTitle::RECONFIGURE,
    reconfigure_prompt,
    Change::Edit(apply_reconfigure),
);

/// A choice of Reconfigure's list: its label, the operation it runs, and whether only a melodic pattern offers it.
pub struct Reconfiguration {
    pub label: &'static str,
    operation: &'static Operation,
    is_melodic_only: bool,
}

/// What Reconfigure lists, in its order.
pub static RECONFIGURATIONS: [Reconfiguration; 5] = [
    Reconfiguration::new(legends::MSG_LOAD_OVER_WHAT, &LOAD_OVER, false),
    Reconfiguration::new(legends::MSG_STEP_SIZE_WHAT, &STEP_SIZE_ASKED, false),
    Reconfiguration::new(legends::MSG_TIME_SIGNATURE_WHAT, &TIME_SIGNATURE_ASKED, false),
    Reconfiguration::new(legends::MSG_DIRECTION_WHAT, &DIRECTION_ASKED, false),
    Reconfiguration::new(legends::MSG_SCALE_LENGTH_WHAT, &SCALE_LENGTH_ASKED, true),
];

static STEP_SIZE_ASKED: Operation = Operation::types_once(
    ActionTitle::RECONFIGURE,
    step_size_box,
    Change::Edit(|scope, request, _| edit_setting(scope, request, STEP_SIZE.id(), typed_edit)),
);
static TIME_SIGNATURE_ASKED: Operation = Operation::types_once(
    ActionTitle::RECONFIGURE,
    time_signature_box,
    Change::Edit(|scope, request, _| edit_setting(scope, request, TIME_SIGNATURE.id(), typed_edit)),
);
static DIRECTION_ASKED: Operation = Operation::chooses_once(
    ActionTitle::RECONFIGURE,
    direction_choice,
    Change::Edit(|scope, request, _| {
        edit_setting(scope, request, DIRECTION.id(), |answer| match answer {
            Answer::Word(word) => FieldEdit::Choose(Some(word)),
            _ => FieldEdit::Choose(None),
        })
    }),
);
static SCALE_LENGTH_ASKED: Operation = Operation::chooses_once(
    ActionTitle::RECONFIGURE,
    scale_length_choice,
    Change::Edit(|scope, request, _| edit_setting(scope, request, SCALE_LENGTH.id(), typed_edit)),
);

impl Reconfiguration {
    const fn new(
        label: &'static str,
        operation: &'static Operation,
        is_melodic_only: bool,
    ) -> Reconfiguration {
        Reconfiguration { label, operation, is_melodic_only }
    }

    /// The choices Reconfigure offers a pattern.
    pub fn offered(target: &WholePattern) -> impl Iterator<Item = &'static Reconfiguration> {
        let is_drum = target.kind.is_drum();
        RECONFIGURATIONS.iter().filter(move |choice| !choice.is_melodic_only || !is_drum)
    }

    /// The choice an answer chose, by its label.
    fn chosen(answer: &Answer) -> Option<&'static Reconfiguration> {
        RECONFIGURATIONS.iter().find(|choice| *answer == Answer::Word(choice.label))
    }
}

/// The pattern a target is, as the set holds it.
fn pattern_in<'a>(setlist: &'a Setlist, target: &Target) -> Option<&'a Pattern> {
    let Target::Pattern(pattern) = target else { return None };
    setlist.pattern(&pattern.name)
}

/// The pattern's steps asked, then, where cutting to them loses steps that hold anything, whether to.
fn size_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let Some(target) = request.pattern() else { return Ok(None) };
    Ok(match request.answers.as_slice() {
        [] => Some(Prompt::Type(TextBox {
            title: messages::MSG_STEPS_PROMPT.to_string(),
            first_text: target.steps.to_string(),
            check: Check::Whole(STEPS_RANGE),
        })),
        [Answer::Number(steps)] => {
            let pattern = setlist.pattern(&target.name);
            let lost =
                pattern.map_or(0, |pattern| pattern.steps_with_anything_from(*steps as usize));
            let question = || Question::new(counted(lost, messages::MSG_SHORTEN_QUESTION));
            (lost > 0).then(|| Prompt::Confirm(question()))
        }
        _ => None,
    })
}

fn apply_size(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    if let (Some(Answer::Number(steps)), Some(target)) =
        (request.answers.first(), request.pattern())
    {
        change_pattern(scope.setlist, target, |pattern| pattern.set_steps(i128::from(*steps)))?;
    }
    Ok(Outcome::default())
}

/// The patterns that may be loaded over the pattern listed, refused where there are none; then, where it has notes they
/// would replace, whether to.
fn load_over_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let Some(WholePattern { name, .. }) = request.pattern() else { return Ok(None) };
    let shown = shown_pattern_name(setlist, name);
    match request.answers.as_slice() {
        [] => {
            let title =
                named(messages::MSG_LOAD_OVER_CHOICE_TITLE, &[(fill::NAME, shown.as_str().into())]);
            choose_pattern(&title, patterns_to_load_over(setlist, name)).map(Some)
        }
        [Answer::Name(other)] => {
            let has_notes = setlist.pattern(name).is_some_and(Pattern::has_note_steps);
            let words = [(fill::NAME, shown.as_str().into()), (fill::OTHER, other.as_str().into())];
            let question = || Question::new(named(messages::MSG_LOAD_OVER_QUESTION, &words));
            Ok(has_notes.then(|| Prompt::Confirm(question())))
        }
        _ => Ok(None),
    }
}

/// The pattern chosen loaded over the pattern, a preview taking the scale the other plays in; the cursor on the
/// rows' top.
fn apply_load_over(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(Answer::Name(other)), Some(target)) = (request.answers.first(), request.pattern())
    else {
        return Ok(Outcome::default());
    };
    let scale = scope.read_scope().and_then(|read| {
        let is_drum = read.setlist().pattern(other).is_some_and(Pattern::is_drum);
        let scales = scales_of_pattern(read.setlist(), read.song(), other);
        scales.into_iter().next().filter(|_| !is_drum)
    });
    load_pattern_over(scope.setlist, &target.name, other, scale.as_deref())?;
    Ok(Outcome::at(FocusAfter::Top))
}

/// Replaces a pattern with a copy of another. A preview also takes the scale that the other plays in.
pub fn load_pattern_over(
    setlist: &mut Setlist,
    name: &str,
    other: &str,
    scale: Option<&str>,
) -> Result<(), Refused> {
    let Some(mut copy) = setlist.pattern(other).cloned() else {
        let words = [(fill::NAME, other.into())];
        return Err(Refused::said(named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &words)));
    };
    if let Some(instrument) = preview_instrument(name) {
        let scale = scale.and_then(|scale| setlist.named_scale(scale).cloned());
        // A preview pattern is in no group.
        copy.unset(&GROUP);
        // A preview pattern is no setting the instrument refuses.
        let _ = setlist.change_instrument(instrument, |held| {
            held.set_preview(copy, scale);
            Ok(())
        });
        return Ok(());
    }
    if let Some(pattern) = setlist.pattern_mut(name) {
        *pattern = copy;
    }
    Ok(())
}

/// What Reconfigure changes listed; then the prompts of the operation chosen, given the answers after the choice.
fn reconfigure_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let Some(target) = request.pattern() else { return Ok(None) };
    let Some((chosen, rest)) = request.answers.split_first() else {
        let labels = Reconfiguration::offered(target).map(|choice| choice.label);
        let choice = Choice::of_words(messages::MSG_RECONFIGURE_TITLE, labels);
        return Ok(Some(Prompt::Choose(choice)));
    };
    match Reconfiguration::chosen(chosen) {
        Some(choice) => choice.operation.prompt(scope, &chosen_request(request, rest)),
        None => Ok(None),
    }
}

fn apply_reconfigure(
    scope: &mut EditScope<'_>,
    request: &Request,
    random: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((chosen, rest)) = request.answers.split_first() else {
        return Ok(Outcome::default());
    };
    match Reconfiguration::chosen(chosen) {
        Some(choice) => choice.operation.apply(scope, &chosen_request(request, rest), random),
        None => Ok(Outcome::default()),
    }
}

/// The request of the operation chosen: the same target, with the answers given after the choice.
fn chosen_request(request: &Request, rest: &[Answer]) -> Request {
    Request { target: request.target.clone(), answers: rest.to_vec() }
}

/// A text box under a title, holding the pattern's own value of a setting first.
fn text_box(
    target: &Target,
    title: &str,
    own: impl FnOnce(&Pattern) -> Option<String>,
    setlist: &Setlist,
) -> TextBox {
    let first_text = pattern_in(setlist, target).and_then(own).unwrap_or_default();
    TextBox { title: title.to_string(), first_text, check: Check::Text }
}

fn step_size_box(scope: ReadScope<'_>, target: &Target) -> Result<Option<TextBox>, Refused> {
    let setlist = scope.setlist();
    let own = |pattern: &Pattern| pattern.own(&STEP_SIZE).map(|size| size.to_string());
    Ok(Some(text_box(target, messages::MSG_STEP_SIZE_PROMPT, own, setlist)))
}

fn time_signature_box(scope: ReadScope<'_>, target: &Target) -> Result<Option<TextBox>, Refused> {
    let setlist = scope.setlist();
    let own = |pattern: &Pattern| pattern.own(&TIME_SIGNATURE).map(|signature| signature.to_text());
    Ok(Some(text_box(target, messages::MSG_TIME_SIGNATURE_PROMPT, own, setlist)))
}

/// The directions listed by their words and what each does, the cursor on the pattern's.
fn direction_choice(scope: ReadScope<'_>, target: &Target) -> Result<Option<Choice>, Refused> {
    let setlist = scope.setlist();
    let Some(pattern) = pattern_in(setlist, target) else { return Ok(None) };
    let rows = StepDirection::ALL.iter().map(|direction| ChoiceRow {
        cells: vec![as_words(direction.word()), direction.description().to_string()],
        answer: Answer::Word(direction.word()),
    });
    let current = pattern.get(&DIRECTION).index();
    let title = messages::MSG_PLAY_DIRECTION_TITLE.to_string();
    Ok(Some(Choice { title, rows: rows.collect(), current, chosen: None }))
}

/// Any length, then each length of scale a pattern may be written for, the cursor on the pattern's own.
fn scale_length_choice(scope: ReadScope<'_>, target: &Target) -> Result<Option<Choice>, Refused> {
    let setlist = scope.setlist();
    let Some(pattern) = pattern_in(setlist, target) else { return Ok(None) };
    let lengths = MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH;
    let own = pattern.own(&SCALE_LENGTH);
    let current =
        own.and_then(|own| lengths.clone().position(|length| length == own)).map_or(0, |at| at + 1);
    let any = ChoiceRow {
        cells: vec![MSG_ANY_SCALE_LENGTH.to_string()],
        answer: Answer::Word(MSG_ANY_SCALE_LENGTH),
    };
    let rows = std::iter::once(any).chain(lengths.map(|length| ChoiceRow {
        cells: vec![length.to_string()],
        answer: Answer::Text(length.to_string()),
    }));
    let title = messages::MSG_SCALE_LENGTH_TITLE.to_string();
    Ok(Some(Choice { title, rows: rows.collect(), current, chosen: None }))
}

/// A setting of the pattern changed as its field changes it, by the edit the answer gives; refused in the setting's
/// own words, nothing changed.
fn edit_setting(
    scope: &mut EditScope<'_>,
    request: &Request,
    setting: SettingId,
    edit: fn(&Answer) -> FieldEdit<'_>,
) -> Result<Outcome, Refused> {
    let (Some(answer), Some(target)) = (request.answers.first(), request.pattern()) else {
        return Ok(Outcome::default());
    };
    let rows = PatternRef { name: target.name.clone() };
    rows.edit(scope, setting, edit(answer))?;
    Ok(Outcome::default())
}

/// The edit a text gives, as typed in the setting's box; any other answer, such as a choice of any length, clears the
/// setting.
fn typed_edit(answer: &Answer) -> FieldEdit<'_> {
    match answer {
        Answer::Text(text) => FieldEdit::Type(text),
        _ => FieldEdit::Choose(None),
    }
}

#[cfg(test)]
mod tests;
