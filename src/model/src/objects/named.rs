// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The small things a set names: a scale and a groove, each reaching its settings through their declarations
//! (`scale.get(&ROOT)`, `groove.set(&CELL_LENGTH, value)`), and a chain of generators.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::listing::move_in_list;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::{ChainWords, GrooveWords, ScaleWords};
use crate::objects::named_settings::{groove_layout, scale_layout};
pub use crate::objects::named_settings::{
    CELLS, CELL_LENGTH, KIND, MAX_GROOVE_AMOUNT, MAX_GROOVE_CELLS, MIN_GROOVE_CELLS, ROOT,
};
use crate::objects::rename::Rename;
use crate::values::note::{Expression, Note, Spelling};
use crate::values::scale::{Scale, ScaleType};

/// A scale the set names: a root and a type.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedScale {
    settings: Settings,
}

/// The keys a scale written in place holds, its root and its type, and nothing else.
const SCALE_KEYS: [&str; 2] = [ScaleWords::ROOT, ScaleWords::TYPE];

impl NamedScale {
    /// The settings a scale's page shows under its name.
    pub fn shown_settings() -> Vec<SettingId> {
        vec![ROOT.id(), KIND.id()]
    }

    /// A scale read from its data: its root and its type and nothing else, each refused in its check's words where
    /// the check refuses it, since a scale never stands without either.
    pub(crate) fn from_data(data: &Data) -> Result<NamedScale, NearestValueError> {
        let pairs = data.as_map().unwrap_or(&[]);
        let names: Vec<&str> = pairs.iter().filter_map(|(key, _)| key.as_str()).collect();
        let exact =
            names.len() == SCALE_KEYS.len() && SCALE_KEYS.iter().all(|key| names.contains(key));
        if !exact {
            return Err(NearestValueError::new(named(
                errors::ERR_EXPECTED_ROOT_AND_TYPE,
                &[(fill::DATA, data.into())],
            )));
        }
        let written = |name| data.get(name).unwrap_or(&Data::Null);
        let refused = ROOT.taken(written(ScaleWords::ROOT)).err();
        if let Some(refused) = refused.or_else(|| KIND.taken(written(ScaleWords::TYPE)).err()) {
            return Err(NearestValueError::without_nearest(refused.error));
        }
        Ok(NamedScale { settings: scale_layout().settings_of(data) })
    }

    /// A scale of a root note's name and a scale type's name, as the scale's settings check them.
    pub fn of(root: &str, kind: &str) -> Result<NamedScale, NearestValueError> {
        NamedScale::from_data(&Data::map_of(vec![
            (ScaleWords::ROOT, Data::text(root)),
            (ScaleWords::TYPE, Data::text(kind)),
        ]))
    }

    pub fn to_data(&self) -> Data {
        Data::map_of(scale_layout().written(&self.settings))
    }

    pub(crate) fn scale_type(&self) -> Option<ScaleType> {
        ScaleType::named(&self.get(&KIND).trim().to_uppercase().replace(' ', "_"))
    }

    /// The scale with its root in an octave.
    pub fn scale_at(&self, octave: i64) -> Result<Scale, ValueError> {
        let written = self.get(&ROOT);
        let spelling = Spelling { name: &written, octave };
        let root = Note::new(spelling, Expression::default())?;
        let kind = self.scale_type().ok_or_else(|| {
            ValueError::new(named(
                errors::ERR_NO_SUCH_SCALE_TYPE,
                &[(fill::KIND, self.get(&KIND).as_str().into())],
            ))
        })?;
        Ok(Scale::new(root, kind))
    }
}

impl HasSettings for NamedScale {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for NamedScale {
    fn of(settings: Settings) -> NamedScale {
        NamedScale { settings }
    }

    fn layout() -> ObjectLayout<NamedScale> {
        scale_layout()
    }
}

/// A groove: its cells, and how long each is.
#[derive(Clone, Debug, PartialEq)]
pub struct Groove {
    settings: Settings,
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
        Ok(Groove { settings })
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
        Ok(Groove { settings: groove_layout().settings_of(data) })
    }

    pub(crate) fn to_data(&self) -> Data {
        Data::map_of(groove_layout().written(&self.settings))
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
        Groove { settings }
    }

    fn layout() -> ObjectLayout<Groove> {
        groove_layout()
    }
}

/// A chain: its steps, each a generator's kind and name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain {
    steps: Vec<(String, String)>,
}

impl Chain {
    pub(crate) fn from_data(data: &Data) -> Result<Chain, NearestValueError> {
        // A chain written as a mapping holds its steps under steps; an older file's other settings there are passed over.
        let steps_data = match data {
            Data::Map(_) => data.get(ChainWords::STEPS).unwrap_or(&Data::Null),
            _ => data,
        };
        let Some(listed) = steps_data.as_list() else {
            return Err(NearestValueError::new(errors::ERR_EXPECTED_LIST.to_string()));
        };
        let mut steps = Vec::new();
        for step in listed {
            match step.as_map() {
                Some([(Data::Text(kind), Data::Text(name))]) => {
                    steps.push((kind.clone(), name.clone()));
                }
                _ => {
                    return Err(NearestValueError::new(named(
                        errors::ERR_ONE_GENERATOR_PER_STEP,
                        &[(fill::STEP, step.into())],
                    )))
                }
            }
        }
        Ok(Chain { steps })
    }

    /// Takes a generator or a chain, named by a kind, out of the chain's steps.
    pub(crate) fn forget_step(&mut self, kind: &str, name: &str) {
        self.steps.retain(|(each, held)| !(each == kind && held == name));
    }

    /// Follows a rename of a generator or a chain, named by a kind, through the chain's steps.
    pub(crate) fn follow_rename(&mut self, kind: &str, rename: &Rename<'_>) {
        for (each, name) in &mut self.steps {
            if each == kind && name == rename.old {
                *name = rename.new.to_string();
            }
        }
    }

    pub fn steps(&self) -> &[(String, String)] {
        &self.steps
    }

    /// Add a step at the end: a generator of a kind, by its name.
    pub fn add_step(&mut self, kind: &str, name: &str) {
        self.steps.push((kind.to_string(), name.to_string()));
    }

    /// Make the step at a place another generator, where there is a step there.
    pub fn set_step(&mut self, place: usize, kind: &str, name: &str) {
        if let Some(step) = self.steps.get_mut(place) {
            *step = (kind.to_string(), name.to_string());
        }
    }

    /// Put the same generator again right after the step at a place.
    pub fn copy_step(&mut self, place: usize) {
        if let Some(step) = self.steps.get(place).cloned() {
            self.steps.insert(place + 1, step);
        }
    }

    /// Take out the step at a place.
    pub fn remove_step(&mut self, place: usize) {
        if place < self.steps.len() {
            self.steps.remove(place);
        }
    }

    /// Move the step at a place up or down the chain, and say whether it moved: it stops at either end.
    pub fn move_step(&mut self, place: usize, offset: i64) -> bool {
        move_in_list(&mut self.steps, place, offset)
    }

    pub(crate) fn to_data(&self) -> Data {
        Data::List(
            self.steps
                .iter()
                .map(|(kind, name)| Data::Map(vec![(Data::text(kind), Data::text(name))]))
                .collect(),
        )
    }
}
