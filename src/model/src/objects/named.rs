// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The small things a set names: a scale, a groove and a chain of generators.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::{AllowedValues, ShownChoice};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, named};

use crate::file::constants::file_format::{ChainSetting, GrooveSetting, ScaleSetting};
use crate::objects::holder::{in_table, passed_over};
use crate::objects::rename::Rename;
use crate::objects::row_choices::{choice_of, Names};
use crate::schema::tables::settings::{self as tables, Described, TEXT_DESCRIBED};
use crate::schema::validation::{check, taken, InvalidValue};
use crate::values::note::{Expression, Note, Spelling};
use crate::values::scale::{Scale, ScaleType};
use crate::values::tables::note::{FLAT_NAMES, SHARP_NAMES};
use crate::ValueError;

/// A scale the set names: a root and a kind.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedScale {
    root: Data,
    kind: Data,
}

/// The keys a scale written in place holds, its root and its type, and nothing else.
const SCALE_KEYS: [&str; 2] = [ScaleSetting::ROOT, ScaleSetting::TYPE];

impl NamedScale {
    pub fn from_data(data: &Data) -> Result<NamedScale, InvalidValue> {
        let pairs = data.as_map().unwrap_or(&[]);
        let names: Vec<&str> = pairs.iter().filter_map(|(key, _)| key.as_str()).collect();
        let exact =
            names.len() == SCALE_KEYS.len() && SCALE_KEYS.iter().all(|key| names.contains(key));
        if !exact {
            return Err(InvalidValue::new(named(
                errors::ERR_EXPECTED_ROOT_AND_TYPE,
                &[(fill::DATA, data.into())],
            )));
        }
        for setting in tables::NAMED_SCALE {
            if let Some(value) = data.get(setting.name) {
                check(setting, value, None)?;
            }
        }
        Ok(NamedScale {
            root: data.get(ScaleSetting::ROOT).cloned().unwrap_or(Data::Null),
            kind: data.get(ScaleSetting::TYPE).cloned().unwrap_or(Data::Null),
        })
    }

    /// A scale of a root note's name and a scale type's name, as the scale's settings check them.
    pub fn of(root: &str, kind: &str) -> Result<NamedScale, InvalidValue> {
        NamedScale::from_data(&Data::map_of(vec![
            (ScaleSetting::ROOT, Data::text(root)),
            (ScaleSetting::TYPE, Data::text(kind)),
        ]))
    }

    pub fn root(&self) -> &Data {
        &self.root
    }

    pub fn kind(&self) -> &Data {
        &self.kind
    }

    /// The root note's name, as the file writes it.
    pub fn own_root(&self) -> Option<String> {
        self.root.as_text()
    }

    /// Stores a root note's name after the setting's own check; a scale is never without its root, so None changes
    /// nothing.
    pub fn set_root(&mut self, root: Option<String>) -> Result<(), Refusal> {
        if let Some(root) = checked(ScaleSetting::ROOT, root)? {
            self.root = root;
        }
        Ok(())
    }

    /// The scale type's name, as the file writes it.
    pub fn own_kind(&self) -> Option<String> {
        self.kind.as_text()
    }

    /// Stores a scale type's name after the setting's own check; a scale is never without its type, so None changes
    /// nothing.
    pub fn set_kind(&mut self, kind: Option<String>) -> Result<(), Refusal> {
        if let Some(kind) = checked(ScaleSetting::TYPE, kind)? {
            self.kind = kind;
        }
        Ok(())
    }

    pub fn to_data(&self) -> Data {
        Data::Map(vec![
            (Data::text(ScaleSetting::ROOT), self.root.clone()),
            (Data::text(ScaleSetting::TYPE), self.kind.clone()),
        ])
    }
}

/// A scale's setting as stored, after the setting's own check; None for no value.
fn checked(name: &str, value: Option<String>) -> Result<Option<Data>, Refusal> {
    let Some(value) = value.map(Data::Text) else {
        return Ok(None);
    };
    if let Some(setting) = tables::NAMED_SCALE.iter().find(|setting| setting.name == name) {
        check(setting, &value, None)?;
    }
    Ok(Some(value))
}

/// A typed key for each of a scale's settings that the Scale page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleField {
    Kind,
    Root,
}

impl ScaleField {
    /// The setting's value through the scale's own getters and setter.
    pub fn value(self) -> ValueAccess<NamedScale> {
        match self {
            ScaleField::Kind => ValueAccess::held(NamedScale::own_kind, NamedScale::set_kind),
            ScaleField::Root => ValueAccess::held(NamedScale::own_root, NamedScale::set_root),
        }
    }

    /// How a page shows the field's value where it is a whole number.
    fn format(self) -> Format {
        Format::plain()
    }

    /// The field's row on the scale's page: its root among the note names, or its type among the scale types. A scale
    /// stands on its own, so its rows need nothing around it.
    pub fn row(self) -> SettingRow<NamedScale, ()> {
        let (label, allowed): (&'static str, AllowedValues<NamedScale, ()>) = match self {
            ScaleField::Root => (labels::MSG_ROOT_LABEL, AllowedValues::OneOf(root_names)),
            ScaleField::Kind => (labels::MSG_KIND_LABEL, AllowedValues::OneOf(scale_types)),
        };
        SettingRow {
            label,
            short_label: None,
            setting: None,
            line: None,
            number: None,
            value: self.value(),
            allowed,
            control: ControlKind::Chosen,
            format: self.format(),
            measured: None,
            prompt: None,
            shown: Visibility::Always,
            locked: None,
            above: None,
        }
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = match self {
            ScaleField::Kind => ScaleSetting::TYPE,
            ScaleField::Root => ScaleSetting::ROOT,
        };
        let found = tables::NAMED_SCALE.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }
}

/// The notes a scale may start on, spelled with sharps, then those spelled with flats.
fn root_names(_scale: &NamedScale, _around: &()) -> Vec<ShownChoice> {
    let flats = FLAT_NAMES.iter().filter(|name| !SHARP_NAMES.contains(name));
    let names = SHARP_NAMES.iter().chain(flats);
    names.map(|name| choice_of(name, Names::AsWritten)).collect()
}

/// The scale types, by their names in the file, each shown in words.
fn scale_types(_scale: &NamedScale, _around: &()) -> Vec<ShownChoice> {
    let kinds = ScaleType::file_names();
    kinds.iter().map(|kind| choice_of(kind, Names::Words)).collect()
}

/// A groove: its cells, and how long each is, or nothing for the default.
#[derive(Clone, Debug, PartialEq)]
pub struct Groove {
    cells: Data,
    cell_length: Option<Data>,
}

impl Groove {
    /// A straight groove of a number of cells, each moving its step by nothing, its cells as long as the default.
    pub fn straight(cells: usize) -> Groove {
        Groove { cells: Data::List(vec![Data::Whole(0); cells]), cell_length: None }
    }

    /// A groove of cells, each moving its step by a share of the cell in percent, its cells a length long as the
    /// file writes it, such as 1/8.
    pub fn of_cells(cells: &[i64], cell_length: &str) -> Groove {
        let mut groove = Groove {
            cells: Data::List(cells.iter().map(|cell| Data::whole(*cell)).collect()),
            cell_length: None,
        };
        groove.set_cell_length(cell_length);
        groove
    }

    pub fn from_data(data: &Data) -> Result<Groove, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_GROOVE_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let data = passed_over(data, &|name| in_table(tables::GROOVE, name));
        let setting = |name| tables::GROOVE.iter().find(|setting| setting.name == name);
        let written = |name| data.get(name).unwrap_or(&Data::Null);
        let cells = match setting(GrooveSetting::CELLS) {
            Some(cells) => taken(cells, written(GrooveSetting::CELLS), None)?,
            None => written(GrooveSetting::CELLS).clone(),
        };
        let cell_length = data.get(GrooveSetting::CELL_LENGTH).and_then(|length| {
            setting(GrooveSetting::CELL_LENGTH)
                .map_or(Some(length.clone()), |kept| taken(kept, length, None).ok())
        });
        Ok(Groove { cells, cell_length })
    }

    pub fn cells(&self) -> &Data {
        &self.cells
    }

    pub fn cell_length(&self) -> Option<&Data> {
        self.cell_length.as_ref()
    }

    /// Set how long a cell is, as the file writes it, such as 1/8; the default length is left out of the file.
    pub fn set_cell_length(&mut self, length: &str) {
        self.cell_length = (length != crate::schema::tables::defaults::DEFAULT_GROOVE_CELL_LENGTH)
            .then(|| Data::text(length));
    }

    pub fn to_data(&self) -> Data {
        let mut pairs = vec![(Data::text(GrooveSetting::CELLS), self.cells.clone())];
        if let Some(length) = &self.cell_length {
            pairs.push((Data::text(GrooveSetting::CELL_LENGTH), length.clone()));
        }
        Data::Map(pairs)
    }
}

/// A chain: its steps, each a generator's kind and name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain {
    steps: Vec<(String, String)>,
}

impl Chain {
    pub fn from_data(data: &Data) -> Result<Chain, InvalidValue> {
        // A chain written as a mapping holds its steps under steps; an older file's other settings there are passed over.
        let steps_data = match data {
            Data::Map(_) => data.get(ChainSetting::STEPS).unwrap_or(&Data::Null),
            _ => data,
        };
        let Some(listed) = steps_data.as_list() else {
            return Err(InvalidValue::new(errors::ERR_EXPECTED_LIST.to_string()));
        };
        let mut steps = Vec::new();
        for step in listed {
            match step.as_map() {
                Some([(Data::Text(kind), Data::Text(name))]) => {
                    steps.push((kind.clone(), name.clone()));
                }
                _ => {
                    return Err(InvalidValue::new(named(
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
        let target = place as i64 + offset;
        if place >= self.steps.len() || !(0..self.steps.len() as i64).contains(&target) {
            return false;
        }
        let step = self.steps.remove(place);
        self.steps.insert(target as usize, step);
        true
    }

    pub fn to_data(&self) -> Data {
        Data::List(
            self.steps
                .iter()
                .map(|(kind, name)| Data::Map(vec![(Data::text(kind), Data::text(name))]))
                .collect(),
        )
    }
}

impl NamedScale {
    pub fn scale_type(&self) -> Option<ScaleType> {
        ScaleType::named(&self.kind().as_written().trim().to_uppercase().replace(' ', "_"))
    }

    /// The scale with its root in an octave.
    pub fn scale_at(&self, octave: i64) -> Result<Scale, ValueError> {
        let written = self.root().as_written();
        let spelling = Spelling { name: &written, octave };
        let root = Note::new(spelling, Expression::default())?;
        let kind = self.scale_type().ok_or_else(|| {
            ValueError(named(
                errors::ERR_NO_SUCH_SCALE_TYPE,
                &[(fill::KIND, (self.kind().as_written()).into())],
            ))
        })?;
        Ok(Scale::new(root, kind))
    }
}
