// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every stored object shares: its settings, each a name of its
//! class's description table with the value the file writes for it, or nothing where the file leaves it out, checked as they
//! are read and written back in the table's order.

use llamatron_core::data::Data;

use crate::constants::problem_keys;
use crate::objects::rename::Rename;
use crate::schema::tables::settings::Setting;
use crate::schema::validation::{check, taken, InvalidValue, KnownNames};

/// A refusal of a file's data, with where in the file it was.
#[derive(Clone, Debug, PartialEq)]
pub struct SongFileError {
    pub message: String,
}

impl SongFileError {
    /// A value refused at a place in the file.
    pub fn at(place: &str, problem: InvalidValue) -> SongFileError {
        let place = match &problem.within {
            Some(within) => llamatron_strings::named(
                llamatron_strings::errors::ERR_WHERE_IN_ROW,
                &[(problem_keys::WHERE, place.into()), (problem_keys::ROW, within.as_str().into())],
            ),
            None => place.to_string(),
        };
        SongFileError {
            message: llamatron_strings::named(
                llamatron_strings::errors::ERR_AT,
                &[
                    (problem_keys::WHERE, place.into()),
                    (problem_keys::PROBLEM, problem.message.into()),
                ],
            ),
        }
    }

    pub fn plain(message: String) -> SongFileError {
        SongFileError { message }
    }
}

/// A class's settings, in its table's order.
#[derive(Clone, Debug, PartialEq)]
pub struct Holder {
    table: &'static [Setting],
    values: Vec<Option<Data>>,
}

impl Holder {
    /// No setting written.
    pub fn empty(table: &'static [Setting]) -> Holder {
        Holder { table, values: vec![None; table.len()] }
    }

    /// Settings read from a file's data: every name the table has, the rest passed over without a word, as a file from
    /// another version may hold them; a value its check refuses takes the nearest value the check allows, such as a number
    /// past its range its range's end, or is left out to play its default. leaving_out names the settings the class
    /// checks or reads itself.
    pub fn read(
        table: &'static [Setting],
        data: &Data,
        context: Option<&dyn KnownNames>,
        leaving_out: &[&str],
    ) -> Holder {
        let mut holder = Holder::empty(table);
        for (key, value) in data.as_map().unwrap_or(&[]) {
            let Some(name) = key.as_str() else { continue };
            let Some(place) = table.iter().position(|setting| setting.name == name) else {
                continue;
            };
            let used = if leaving_out.contains(&name) {
                Some(value.clone())
            } else {
                taken(&table[place], value, context).ok()
            };
            // A setting written as nothing is left out, as Python keeps None, so it is never written back.
            holder.values[place] = used.filter(|value| !value.is_null());
        }
        holder
    }

    pub fn get(&self, name: &str) -> Option<&Data> {
        let place = self.table.iter().position(|setting| setting.name == name)?;
        self.values[place].as_ref()
    }

    /// A setting's whole number, or a default where the file leaves the setting out.
    pub fn whole_or(&self, name: &str, default: i64) -> i64 {
        self.get(name).and_then(Data::as_i64).unwrap_or(default)
    }

    /// A setting's text, or a default where the file leaves the setting out.
    pub fn text_or<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.get(name).and_then(Data::as_str).unwrap_or(default)
    }

    /// Whether a setting is written as true.
    pub fn is_true(&self, name: &str) -> bool {
        self.get(name).is_some_and(Data::is_true)
    }

    /// Store a value after the setting's own check, or nothing to leave the setting out; refused, and nothing stored,
    /// where the check refuses the value.
    pub fn put_checked(&mut self, name: &str, value: Option<Data>) -> Result<(), InvalidValue> {
        let Some(place) = self.table.iter().position(|setting| setting.name == name) else {
            return Ok(());
        };
        if let Some(value) = &value {
            check(&self.table[place], value, None)?;
        }
        self.values[place] = value;
        Ok(())
    }

    /// Follows a rename through one setting's value: where it is the old name, or each of a list's items that is.
    pub(crate) fn follow_rename(&mut self, name: &str, rename: &Rename<'_>) {
        if let Some(value) = self.value_mut(name) {
            rename.follow_in(value);
        }
    }

    /// Takes a name out of a setting's list of names, the setting left out where the list is then empty, as an object
    /// with no names writes none.
    pub(crate) fn forget_listed(&mut self, name: &str, item: &str) {
        let Some(place) = self.table.iter().position(|setting| setting.name == name) else {
            return;
        };
        let Some(Data::List(items)) = self.values[place].as_mut() else {
            return;
        };
        items.retain(|each| each.as_str() != Some(item));
        if items.is_empty() {
            self.values[place] = None;
        }
    }

    /// Takes a setting out where it holds a name.
    pub(crate) fn forget_name(&mut self, name: &str, held: &str) {
        if self.get(name).and_then(Data::as_str) == Some(held) {
            self.put(name, None);
        }
    }

    /// A setting's value, to change in place, where the setting holds one.
    pub(crate) fn value_mut(&mut self, name: &str) -> Option<&mut Data> {
        let place = self.table.iter().position(|setting| setting.name == name)?;
        self.values[place].as_mut()
    }

    /// Store a value, or nothing to leave the setting out, without checking: the caller has.
    pub fn put(&mut self, name: &str, value: Option<Data>) {
        if let Some(place) = self.table.iter().position(|setting| setting.name == name) {
            self.values[place] = value;
        }
    }

    /// The settings a file writes: those holding a value, in the table's order.
    pub fn written(&self) -> Vec<(Data, Data)> {
        self.table
            .iter()
            .zip(&self.values)
            .filter_map(|(setting, value)| {
                value.as_ref().map(|value| (Data::text(setting.name), value.clone()))
            })
            .collect()
    }

    /// The settings a file writes but those named, each left out at its default.
    pub(crate) fn written_without(&self, left_out: &[&str]) -> Vec<(Data, Data)> {
        let mut pairs = self.written();
        pairs.retain(|(name, _)| name.as_str().is_none_or(|name| !left_out.contains(&name)));
        pairs
    }

    /// The settings a file writes, as a mapping.
    pub fn to_data(&self) -> Data {
        Data::Map(self.written())
    }
}

/// A file's data with every name not allowed taken out.
pub fn passed_over(data: &Data, allowed: &dyn Fn(&str) -> bool) -> Data {
    match data {
        Data::Map(pairs) => Data::Map(
            pairs.iter().filter(|(key, _)| key.as_str().is_some_and(allowed)).cloned().collect(),
        ),
        other => other.clone(),
    }
}

/// Whether a name is one of a table's settings.
pub fn in_table(table: &[Setting], name: &str) -> bool {
    table.iter().any(|setting| setting.name == name)
}
