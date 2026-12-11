// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings, kept as the file writes them, and each kind's getters and setters on them: the one checked
//! form the Generators page, the song wizard, the set file and the engine all use. Each kind is a file of its own, and
//! only these files read or write a setting by its name.

pub mod accompaniment;
pub mod arp;
pub mod chords;
pub mod constants;
pub mod drift;
pub mod field;
pub mod field_choices;
pub mod hocket;
pub mod musician;
pub mod phrasing;
pub mod shapes;
pub mod timing;

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format;
use crate::file::constants::file_format::{GeneratorRestart, GENERATOR_ENABLED, GENERATOR_RESTART};
use crate::objects::generators::constants::generators;
use crate::objects::generators::field::EVERY_FIELD;
use crate::objects::rename::Rename;
use crate::schema::tables::settings::{self as tables, Setting};
use crate::schema::validation::{check, taken};

/// A generator's settings, kept as the file writes them, its unknown names passed over.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorSettings {
    table: &'static [Setting],
    data: Data,
}

/// A generator kind's table of settings by its name.
pub fn generator_setting_table(entry: &str) -> Option<&'static [Setting]> {
    Some(match entry {
        generators::ARP => tables::ARP_SETTINGS,
        generators::CHORDS => tables::CHORDS_SETTINGS,
        generators::DRIFT => tables::DRIFT_SETTINGS,
        generators::ACCOMPANIMENT => tables::ACCOMPANIMENT_SETTINGS,
        generators::HOCKET => tables::HOCKET_SETTINGS,
        generators::MUSICIAN => tables::MUSICIAN_SETTINGS,
        generators::PHRASING => tables::PHRASING_SETTINGS,
        generators::SHAPES => tables::SHAPES_SETTINGS,
        generators::TIMING => tables::TIMING_SETTINGS,
        _ => return None,
    })
}

/// A generator's settings as a file writes them, every name its kind's table lacks passed over.
pub(crate) fn known_settings(table: &[Setting], data: &Data) -> Data {
    let is_known = |name: &Data| table.iter().any(|setting| name.as_str() == Some(setting.name));
    match data {
        Data::Map(pairs) => {
            Data::Map(pairs.iter().filter(|(name, _)| is_known(name)).cloned().collect())
        }
        other => other.clone(),
    }
}

/// The octaves the Chords generator voices its chords between unless its settings say: from 4 to 6.
pub const DEFAULT_VOICING_LOWEST_OCTAVE: i64 = 4;
pub const DEFAULT_VOICING_HIGHEST_OCTAVE: i64 = 6;

/// A Chords generator's settings with its lowest and highest octave both left out, to play their defaults, where it
/// voices from an octave above the one it voices up to.
fn leave_out_crossed_voicing(data: &mut Data) {
    let octave = |data: &Data, name: &str, default: i64| {
        data.get(name).and_then(Data::as_i64).unwrap_or(default)
    };
    let (lowest, highest) =
        (file_format::TrackWords::LOWEST_OCTAVE, file_format::TrackWords::HIGHEST_OCTAVE);
    if octave(data, lowest, DEFAULT_VOICING_LOWEST_OCTAVE)
        > octave(data, highest, DEFAULT_VOICING_HIGHEST_OCTAVE)
    {
        data.remove(lowest);
        data.remove(highest);
    }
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
    ) -> Result<GeneratorSettings, RefusalWithNearest> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(RefusalWithNearest::new(named(
                errors::ERR_NOT_SETTINGS,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let mut data = known_settings(table, &data);
        if let Data::Map(pairs) = &mut data {
            let setting_of =
                |key: &Data| table.iter().find(|setting| Some(setting.name) == key.as_str());
            pairs.retain_mut(|(key, value)| match setting_of(key) {
                Some(setting) => taken(setting, value).map(|used| *value = used).is_ok(),
                None => true,
            });
        }
        if std::ptr::eq(table, tables::CHORDS_SETTINGS) {
            leave_out_crossed_voicing(&mut data);
        }
        Ok(GeneratorSettings { table, data })
    }

    /// A generator's settings from data its holder has read and checked already, such as a built-in generator's.
    pub(crate) fn of_checked(table: &'static [Setting], data: &Data) -> GeneratorSettings {
        GeneratorSettings { table, data: data.clone() }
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
    pub fn restart(&self) -> Option<GeneratorRestart> {
        GeneratorRestart::named(&self.written_text(GENERATOR_RESTART)?)
    }

    /// The track whose chords a Chords, an Accompaniment or a Musician follows; None where it names none.
    pub fn chords_from(&self) -> Option<String> {
        self.written_text(generators::CHORDS_FROM)
    }

    /// Stores the track whose chords the generator follows, or none.
    pub fn set_chords_from(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(generators::CHORDS_FROM, Data::optional_text(track))
    }

    /// Whether the generator is switched off: written off, where every generator is on unless it says so.
    pub fn is_switched_off(&self) -> bool {
        self.data.get(GENERATOR_ENABLED) == Some(&Data::Bool(false))
    }

    /// Whether the generator is written on or off; None where it says nothing.
    pub fn own_switched_on(&self) -> Option<bool> {
        self.data.get(GENERATOR_ENABLED).map(Data::is_true)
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
        self.data.get(name).filter(|value| !value.is_null()).map(Data::as_written)
    }

    /// Stores a setting's value after the setting's own check, at its place where the generator writes it and at the
    /// end where it does not, or takes it out with None.
    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        if let (Some(value), Some(setting)) =
            (&value, self.table.iter().find(|setting| setting.name == name))
        {
            check(setting, value).map_err(|refused| refused.refusal)?;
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

    /// The settings as the file writes them, each field written at the value it plays with nothing written left out.
    pub fn to_data(&self) -> Data {
        let left_out: Vec<String> = EVERY_FIELD
            .iter()
            .filter(|field| field.is_at_default(self))
            .map(|field| field.file_name())
            .collect();
        let pairs = self.data.as_map().unwrap_or(&[]);
        let is_written = |(name, _): &&(Data, Data)| {
            name.as_str().is_none_or(|name| !left_out.iter().any(|out| out == name))
        };
        Data::Map(pairs.iter().filter(is_written).cloned().collect())
    }
}
