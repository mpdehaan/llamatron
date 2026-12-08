// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The small things a set names: a scale, a groove, a chain of generators, and a generator's settings, kept as the file
//! writes them.

use llamatron_description::refusal::Refusal;
use llamatron_description::value::Value;
use llamatron_names::file_format::{
    ChainSetting, GrooveSetting, Restart, ScaleSetting, GENERATOR_ENABLED, GENERATOR_RESTART,
};
use llamatron_names::{characters, file_format, fill, generator_names, spec};
use llamatron_strings::{errors, named};

use crate::file::data::Data;
use crate::objects::holder::{in_table, passed_over};
use crate::objects::rename::Rename;
use crate::schema::tables::settings::{self as tables, Described, Setting, TEXT_DESCRIBED};
use crate::schema::validation::{check, InvalidValue};
use crate::values::note::{Expression, Note, Spelling};
use crate::values::scale::{Scale, ScaleType};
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
                &[(spec::DATA, data.into())],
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
    if let Some(setting) = tables::NAMED_SCALE
        .iter()
        .find(|setting| setting.name == name)
    {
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
    pub fn value(self) -> Value<NamedScale> {
        match self {
            ScaleField::Kind => Value::held(NamedScale::own_kind, NamedScale::set_kind),
            ScaleField::Root => Value::held(NamedScale::own_root, NamedScale::set_root),
        }
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = match self {
            ScaleField::Kind => ScaleSetting::TYPE,
            ScaleField::Root => ScaleSetting::ROOT,
        };
        let found = tables::NAMED_SCALE
            .iter()
            .find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }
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
        Groove {
            cells: Data::List(vec![Data::Whole(0); cells]),
            cell_length: None,
        }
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
                &[(spec::DATA, data.into())],
            )));
        }
        let data = passed_over(data, &|name| in_table(tables::GROOVE, name));
        let cells = data
            .get(GrooveSetting::CELLS)
            .cloned()
            .unwrap_or(Data::Null);
        for setting in tables::GROOVE {
            let value = data.get(setting.name);
            if setting.name == GrooveSetting::CELLS || value.is_some() {
                check(setting, value.unwrap_or(&Data::Null), None)?;
            }
        }
        Ok(Groove {
            cells,
            cell_length: data.get(GrooveSetting::CELL_LENGTH).cloned(),
        })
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
        self.steps
            .retain(|(each, held)| !(each == kind && held == name));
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

/// A generator's settings, kept as the file writes them, its unknown names passed over.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorSettings {
    table: &'static [Setting],
    data: Data,
}

/// A generator kind's table of settings by its name.
pub fn generator_setting_table(entry: &str) -> Option<&'static [Setting]> {
    Some(match entry {
        generator_names::ARP => tables::ARP_SETTINGS,
        generator_names::CHORDS => tables::CHORDS_SETTINGS,
        spec::DRIFT => tables::DRIFT_SETTINGS,
        generator_names::ACCOMPANIMENT => tables::ACCOMPANIMENT_SETTINGS,
        generator_names::HOCKET => tables::HOCKET_SETTINGS,
        generator_names::MUSICIAN => tables::MUSICIAN_SETTINGS,
        generator_names::PHRASING => tables::PHRASING_SETTINGS,
        generator_names::SHAPES => tables::SHAPES_SETTINGS,
        generator_names::TIMING => tables::TIMING_SETTINGS,
        _ => return None,
    })
}

/// The octaves the Chords generator voices its chords between unless its settings say: from 4 to 6.
pub const DEFAULT_VOICING_LOWEST_OCTAVE: i64 = 4;
pub const DEFAULT_VOICING_HIGHEST_OCTAVE: i64 = 6;

/// Refuse a Chords generator voicing from an octave above the one it voices up to, once each is checked on its own.
fn checked_voicing_range(data: &Data) -> Result<(), InvalidValue> {
    let octave =
        |name: &str, default: i64| data.get(name).and_then(Data::as_i64).unwrap_or(default);
    let lowest = octave(
        file_format::TrackSetting::LOWEST_OCTAVE,
        DEFAULT_VOICING_LOWEST_OCTAVE,
    );
    let highest = octave(
        file_format::TrackSetting::HIGHEST_OCTAVE,
        DEFAULT_VOICING_HIGHEST_OCTAVE,
    );
    if lowest > highest {
        return Err(InvalidValue::new(named(
            errors::ERR_VOICE_LEADING_RANGE,
            &[
                (spec::LOWEST, lowest.into()),
                (spec::HIGHEST, highest.into()),
            ],
        )));
    }
    Ok(())
}

impl GeneratorSettings {
    /// A generator of a kind, every setting at its default, or None where no generator has the kind.
    pub fn of_kind(kind: &str) -> Option<GeneratorSettings> {
        Some(GeneratorSettings {
            table: generator_setting_table(kind)?,
            data: Data::Map(Vec::new()),
        })
    }

    pub fn from_data(
        table: &'static [Setting],
        data: &Data,
    ) -> Result<GeneratorSettings, InvalidValue> {
        let data = if data.is_null() {
            Data::Map(Vec::new())
        } else {
            data.clone()
        };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_NOT_SETTINGS,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let data = passed_over(&data, &|name| in_table(table, name));
        for (key, value) in data.as_map().unwrap_or(&[]) {
            if let Some(setting) = table
                .iter()
                .find(|setting| Some(setting.name) == key.as_str())
            {
                check(setting, value, None)?;
            }
        }
        if std::ptr::eq(table, tables::CHORDS_SETTINGS) {
            checked_voicing_range(&data)?;
        }
        Ok(GeneratorSettings { table, data })
    }

    /// A generator's settings from data its holder has read and checked already, such as a built-in generator's.
    pub(crate) fn of_checked(table: &'static [Setting], data: &Data) -> GeneratorSettings {
        GeneratorSettings {
            table,
            data: data.clone(),
        }
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.data.get(name)
    }

    /// Follows a rename of a track through the settings that name a track, by the generator's kind.
    pub(crate) fn follow_track_rename(&mut self, kind: &str, rename: &Rename<'_>) {
        rename.follow_in_generator(kind, &mut self.data);
    }

    pub fn table(&self) -> &'static [Setting] {
        self.table
    }

    /// When the generator starts its run over; None where it says nothing or names no Restart.
    pub fn restart(&self) -> Option<Restart> {
        Restart::named(&self.written_text(GENERATOR_RESTART)?)
    }

    /// The track whose chords a Chords, an Accompaniment or a Musician follows; None where it names none.
    pub fn chords_from(&self) -> Option<String> {
        self.written_text(generator_names::CHORDS_FROM)
    }

    /// Stores the track whose chords the generator follows, or none.
    pub fn set_chords_from(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::CHORDS_FROM, Data::optional_text(track))
    }

    /// Whether the generator is switched off: written off, where every generator is on unless it says so.
    pub fn is_switched_off(&self) -> bool {
        self.data.get(GENERATOR_ENABLED) == Some(&Data::Bool(false))
    }

    /// Whether the generator is written on or off; None where it says nothing.
    pub fn own_switched_on(&self) -> Option<bool> {
        self.data.get(GENERATOR_ENABLED).map(Data::is_true)
    }

    /// The settings with each setting that differs from an earlier copy's moved to the end, in the order they are
    /// written, as a page's edit of a holder's built-in generator writes them.
    pub fn with_changes_last(&self, before: &GeneratorSettings) -> GeneratorSettings {
        let pairs = self.data.as_map().unwrap_or(&[]);
        let is_unchanged = |(name, value): &&(Data, Data)| {
            let name = name.as_str().unwrap_or_default();
            before.data.get(name) == Some(value)
        };
        let unchanged = pairs.iter().filter(is_unchanged);
        let changed = pairs.iter().filter(|pair| !is_unchanged(pair));
        let reordered = unchanged.chain(changed).cloned().collect();
        GeneratorSettings {
            table: self.table,
            data: Data::Map(reordered),
        }
    }

    /// When the generator starts its run over, as written; None where it says nothing.
    pub fn own_restart_word(&self) -> Option<String> {
        self.written_text(GENERATOR_RESTART)
    }

    /// Stores when the generator starts its run over, by the word of a Restart.
    pub fn set_restart_word(&mut self, restart: Option<String>) -> Result<(), Refusal> {
        self.put(GENERATOR_RESTART, Data::optional_text(restart))
    }

    /// Whether the generator is switched on: written on, as a built-in generator plays only when it says so.
    pub fn is_switched_on(&self) -> bool {
        self.data.get(GENERATOR_ENABLED).is_some_and(Data::is_true)
    }

    pub fn set_switched_on(&mut self, on: Option<bool>) -> Result<(), Refusal> {
        self.put(GENERATOR_ENABLED, on.map(Data::Bool))
    }

    /// A setting's value as text, where the generator writes one.
    pub(crate) fn written_text(&self, name: &str) -> Option<String> {
        self.data
            .get(name)
            .filter(|value| !value.is_null())
            .map(Data::as_written)
    }

    /// Stores a setting's value after the setting's own check, at its place where the generator writes it and at the
    /// end where it does not, or takes it out with None.
    pub(crate) fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        if let (Some(value), Some(setting)) = (
            &value,
            self.table.iter().find(|setting| setting.name == name),
        ) {
            check(setting, value, None)?;
        }
        self.set_written(name, value);
        Ok(())
    }

    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        match value {
            Some(value) => self.data.set(name, value),
            None => {
                if let Data::Map(pairs) = &mut self.data {
                    pairs.retain(|(key, _)| key.as_str() != Some(name));
                }
            }
        }
    }

    pub fn to_data(&self) -> Data {
        self.data.clone()
    }
}

impl NamedScale {
    pub fn scale_type(&self) -> Option<ScaleType> {
        ScaleType::named(
            &self
                .kind()
                .as_written()
                .trim()
                .to_uppercase()
                .replace(characters::SPACE, "_"),
        )
    }

    /// The scale with its root in an octave.
    pub fn scale_at(&self, octave: i64) -> Result<Scale, ValueError> {
        let written = self.root().as_written();
        let spelling = Spelling {
            name: &written,
            octave,
        };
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
