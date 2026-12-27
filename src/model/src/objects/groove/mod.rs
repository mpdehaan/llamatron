// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A groove the set names: its cells and how long each is, reached through their declarations
//! (`groove.set(&CELL_LENGTH, value)`).

pub mod choice;
pub mod factory;
pub mod new_groove;
pub(crate) mod settings;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::GrooveWords;
use crate::objects::groove::settings::groove_layout;
pub use crate::objects::groove::settings::{
    cell_lengths, CELLS, CELL_LENGTH, MAX_GROOVE_AMOUNT, MAX_GROOVE_CELLS, MIN_GROOVE_CELLS,
};

/// A groove: its cells, how long each is, and whether it is a factory groove, which cannot be changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Groove {
    settings: Settings,
    is_factory: bool,
}

impl Groove {
    /// A straight groove of a number of cells, each moving its step by nothing, its cells as long as the default.
    pub fn straight(cells: usize) -> Result<Groove, ValueError> {
        Groove::of_cells(&vec![0; cells], CELL_LENGTH.default_value())
    }

    /// A groove of cells, each moving its step by a share of the cell in percent, its cells a length long in whole
    /// notes, such as 1/8; a length a cell may not be leaves the cells as long as the default. Refused for more cells
    /// than a groove holds, or a cell past its limits.
    pub fn of_cells(cells: &[i64], cell_length: Rational) -> Result<Groove, ValueError> {
        let mut settings = Settings::default();
        settings.set(&CELLS, Some(cells.to_vec()))?;
        let length = CELL_LENGTH.taken(&CELL_LENGTH.kind().written(&cell_length)).ok();
        settings
            .set(&CELL_LENGTH, length.filter(|length| *length != CELL_LENGTH.default_value()))?;
        Ok(Groove { settings, is_factory: false })
    }

    /// A groove read from its data: its settings, a number past a cell's limits taking the limit; refused where its
    /// data holds no settings or no cells a groove may hold.
    pub(crate) fn from_data(data: &Data) -> Result<Groove, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_GROOVE_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let cells = data.get(GrooveWords::CELLS).unwrap_or(&Data::Null);
        if let Err(NearestValueError { error: refusal, nearest: None }) = CELLS.taken(cells) {
            return Err(NearestValueError::without_nearest(refusal));
        }
        Ok(Groove { settings: Groove::settings_layout().settings_of(data), is_factory: false })
    }

    pub(crate) fn to_data(&self) -> Data {
        Data::Map(Groove::settings_layout().written(&self.settings))
    }
}

impl HasSettings for Groove {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Groove {
    fn of(settings: Settings) -> Groove {
        Groove { settings, is_factory: false }
    }

    fn layout() -> ObjectLayout<Groove> {
        groove_layout()
    }
}
