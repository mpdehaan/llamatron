// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings: the one checked form the Generators page, the song wizard, the set file and the engine all
//! use. Each kind is a file of its own: a kind whose settings are declared lists its declarations and its layout there,
//! and a kind its table still describes its getters and setters on the settings as the file writes them.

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
use llamatron_core::editing::described::{HasSettings, ObjectLayout};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::{Refusal, RefusalWithNearest};
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::generator_texts::chords as chords_texts;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, named};

use crate::file::constants::file_format::{GeneratorRestart, GENERATOR_ENABLED, GENERATOR_RESTART};
use crate::kinds::checked::CheckedKind;
use crate::kinds::written_length::WrittenLengthKind;
use crate::objects::choices::restart::GENERATOR_RESTART_NAMES;
use crate::objects::generators::constants::generators;
use crate::objects::generators::field::EVERY_FIELD;
use crate::objects::rename::Rename;
use crate::schema::tables::generator_registry::{GeneratorEntry, GENERATOR_REGISTRY};
use crate::schema::tables::settings::{self as tables, Check, Setting};
use crate::schema::validation::{check, taken, BarsOrLength};

/// Whether the generator plays: every generator of the set unless it is written off, a built-in one only where it is
/// written on; left out of the file unless set.
pub static ENABLED: SettingDeclaration<FlagKind> =
    SettingDeclaration::optional(GENERATOR_ENABLED, labels::MSG_ENABLED_LABEL, FlagKind);
/// When the generator starts its run over; every clip where left out.
pub static RESTART: SettingDeclaration<ChoiceKind<GeneratorRestart>> = SettingDeclaration::new(
    GENERATOR_RESTART,
    labels::MSG_RESTART_LABEL,
    ChoiceKind::named(GENERATOR_RESTART_NAMES),
);
/// How long one step of the generator lasts, a Drift's trigger or a chord of a Chords' progression: a whole count of
/// bars as a number, any other length as written; left out, a bar.
pub static EVERY: SettingDeclaration<CheckedKind<WrittenLengthKind>> = SettingDeclaration::optional(
    generators::EVERY,
    labels::MSG_EVERY_LABEL,
    CheckedKind::by(Check::TimeLength),
);
/// The track whose chords the generator follows; left out, none.
pub static CHORDS_FROM: SettingDeclaration<TypedTextKind> = SettingDeclaration::optional(
    generators::CHORDS_FROM,
    chords_texts::MSG_CHORDS_FROM_LABEL,
    TypedTextKind,
);

/// How long one step of the generator lasts; None where it takes a bar.
pub fn every(generator: &GeneratorSettings) -> Option<BarsOrLength> {
    generator.own(&EVERY)?.length()
}

/// A generator's settings: a kind whose settings are declared holds them in its store, and a kind its table still
/// describes keeps them as the file writes them, its unknown names passed over.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorSettings {
    kind: &'static str,
    settings: Settings,
    table: &'static [Setting],
    data: Data,
}

/// A generator kind's table of settings by its name; None for a kind whose settings are declared.
pub fn generator_setting_table(entry: &str) -> Option<&'static [Setting]> {
    Some(match entry {
        generators::ACCOMPANIMENT => tables::ACCOMPANIMENT_SETTINGS,
        _ => return None,
    })
}

fn registry_entry(kind: &str) -> Option<&'static GeneratorEntry> {
    GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind)
}

/// A generator's settings as a file writes them, every name its kind lacks passed over; None for no kind of generator.
pub(crate) fn known_settings(kind: &str, data: &Data) -> Option<Data> {
    let names = match registry_entry(kind)?.layout {
        Some(layout) => layout().names(),
        None => generator_setting_table(kind)?.iter().map(|setting| setting.name).collect(),
    };
    let is_known = |name: &Data| names.iter().any(|known| name.as_str() == Some(*known));
    Some(match data {
        Data::Map(pairs) => {
            Data::Map(pairs.iter().filter(|(name, _)| is_known(name)).cloned().collect())
        }
        other => other.clone(),
    })
}

impl GeneratorSettings {
    /// A generator of a kind, every setting at its default, or None where no generator has the kind.
    pub fn of_kind(kind: &str) -> Option<GeneratorSettings> {
        Some(GeneratorSettings::of_checked(registry_entry(kind)?.name, &Data::Map(Vec::new())))
    }

    /// A generator of a kind read from a file's data, each value its kind does not take passed over, or taken at its
    /// nearest where its kind's settings are declared; a kind no generator has passes over every setting.
    pub fn from_data(kind: &str, data: &Data) -> Result<GeneratorSettings, RefusalWithNearest> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(RefusalWithNearest::new(named(
                errors::ERR_NOT_SETTINGS,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let Some(mut read) = GeneratorSettings::of_kind(kind) else {
            return Ok(GeneratorSettings::of_checked("", &Data::Map(Vec::new())));
        };
        if let Some(layout) = read.layout() {
            read.settings = layout.settings_of(&data);
            if kind == generators::CHORDS {
                chords::leave_out_crossed_voicing(&mut read);
            }
            return Ok(read);
        }
        let table = read.table;
        let mut data = known_settings(kind, &data).unwrap_or(data);
        if let Data::Map(pairs) = &mut data {
            let setting_of =
                |key: &Data| table.iter().find(|setting| Some(setting.name) == key.as_str());
            pairs.retain_mut(|(key, value)| match setting_of(key) {
                Some(setting) => taken(setting, value).map(|used| *value = used).is_ok(),
                None => true,
            });
        }
        read.data = data;
        Ok(read)
    }

    /// A generator of a kind from data its holder has read already, such as a built-in generator's; a declared kind's
    /// read through its layout.
    pub(crate) fn of_checked(kind: &'static str, data: &Data) -> GeneratorSettings {
        let mut read = GeneratorSettings {
            kind,
            settings: Settings::default(),
            table: generator_setting_table(kind).unwrap_or(&[]),
            data: data.clone(),
        };
        if let Some(layout) = read.layout() {
            read.settings = layout.settings_of(data);
            read.data = Data::Map(Vec::new());
        }
        read
    }

    /// The layout of a kind whose settings are declared; None for a kind its table describes.
    pub fn layout(&self) -> Option<ObjectLayout<GeneratorSettings>> {
        registry_entry(self.kind)?.layout.map(|layout| layout())
    }

    /// Stores a plain value in a setting of a kind whose settings are declared, by the setting's id, nothing taking it
    /// out; refused for a setting the kind lacks and a value the setting does not take.
    pub fn store(&mut self, setting: SettingId, value: &PlainValue) -> Result<(), Refusal> {
        let row = self.layout().and_then(|layout| layout.row(setting));
        row.ok_or_else(Refusal::wrong_kind)?.value.store(self, value)
    }

    /// A setting as the file writes it, by its name, from whichever store the kind keeps.
    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.held(name).or_else(|| self.data.get(name))
    }

    /// Follows a rename of a track through the settings that name a track, by the generator's kind.
    pub(crate) fn follow_track_rename(&mut self, kind: &str, rename: &Rename<'_>) {
        if kind == generators::HOCKET {
            self.settings.change(&hocket::SOURCE, |source| rename.follow_in(source));
        }
        if kind == generators::MUSICIAN {
            self.settings.change(&musician::TUNE_FROM, |tune| rename.follow_in(tune));
        }
        self.settings.change(&CHORDS_FROM, |track| rename.follow_in(track));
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
        self.stored_value(GENERATOR_ENABLED) == Some(&Data::Bool(false))
    }

    /// Whether the generator is written on or off; None where it says nothing.
    pub fn own_switched_on(&self) -> Option<bool> {
        self.stored_value(GENERATOR_ENABLED).map(Data::is_true)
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
        self.stored_value(GENERATOR_ENABLED).is_some_and(Data::is_true)
    }

    pub fn set_switched_on(&mut self, on: Option<bool>) -> Result<(), Refusal> {
        self.put(GENERATOR_ENABLED, on.map(Data::Bool))
    }

    /// A setting's value as text, where the generator writes one.
    fn written_text(&self, name: &str) -> Option<String> {
        self.stored_value(name).filter(|value| !value.is_null()).map(Data::as_written)
    }

    /// Stores a setting's value after the setting's own check, or takes it out with None: a declared kind through its
    /// row, refusing a setting it lacks; a table kind at its place where the generator writes it and at the end where it
    /// does not.
    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        if let Some(layout) = self.layout() {
            let row = layout.rows().into_iter().find(|row| row.setting == Some(name));
            let row = row.ok_or_else(Refusal::wrong_kind)?;
            return row.value.store(self, &PlainValue::of(value.as_ref()));
        }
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

    /// The settings as the file writes them, each written at the value it plays with nothing written left out: a
    /// declared kind's in its file's order, a table kind's in the order it holds them.
    pub fn to_data(&self) -> Data {
        if let Some(layout) = self.layout() {
            return Data::map_of(layout.written(&self.settings));
        }
        let left_out: Vec<&str> = EVERY_FIELD
            .iter()
            .filter(|field| field.is_at_default(self))
            .map(|field| field.file_name())
            .collect();
        let pairs = self.data.as_map().unwrap_or(&[]);
        let is_written =
            |(name, _): &&(Data, Data)| name.as_str().is_none_or(|name| !left_out.contains(&name));
        Data::Map(pairs.iter().filter(is_written).cloned().collect())
    }
}

impl HasSettings for GeneratorSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}
