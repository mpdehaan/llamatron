// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings, kept as the file writes them, and each kind's getters and setters on them: the one checked
//! form the Generators page, the song wizard, the set file and the engine all use. Each kind is a file of its own, and
//! only these files read or write a setting by its name.

pub mod accompaniment;
pub mod arp;
pub mod chords;
pub mod drift;
pub mod field;
pub mod hocket;
pub mod musician;
pub mod phrasing;
pub mod shapes;
pub mod timing;

use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{Restart, GENERATOR_ENABLED, GENERATOR_RESTART};
use llamatron_names::{file_format, fill, generator_names, spec};
use llamatron_strings::{errors, named};

use crate::file::data::Data;
use crate::objects::holder::{in_table, passed_over};
use crate::objects::rename::Rename;
use crate::schema::tables::settings::{self as tables, Setting};
use crate::schema::validation::{check, InvalidValue};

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

    fn stored_value(&self, name: &str) -> Option<&Data> {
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
    fn written_text(&self, name: &str) -> Option<String> {
        self.data
            .get(name)
            .filter(|value| !value.is_null())
            .map(Data::as_written)
    }

    /// Stores a setting's value after the setting's own check, at its place where the generator writes it and at the
    /// end where it does not, or takes it out with None.
    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        if let (Some(value), Some(setting)) = (
            &value,
            self.table.iter().find(|setting| setting.name == name),
        ) {
            check(setting, value, None)?;
        }
        self.set_written(name, value);
        Ok(())
    }

    fn set_written(&mut self, name: &str, value: Option<Data>) {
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
