// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object's settings: the one store of the values an object is set to, a private field of its object, read and
//! written only through each setting's key.

use crate::data::Data;
use crate::editing::kind::ValueKind;
use crate::editing::refusal::Refusal;
use crate::editing::setting_declaration::SettingDeclaration;

/// The values an object is set to, each under its key's word in the file, as the set's data writes it.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    values: Vec<(&'static str, Data)>,
}

/// Two stores are equal where they hold the same values, whatever order the values were set in.
impl PartialEq for Settings {
    fn eq(&self, other: &Settings) -> bool {
        let holds_all = |one: &Settings, two: &Settings| {
            one.values.iter().all(|(name, data)| two.held(name) == Some(data))
        };
        self.values.len() == other.values.len() && holds_all(self, other)
    }
}

impl Settings {
    /// The values some data gives the settings of the words named, each as the data writes it; a value written as
    /// nothing is left out.
    pub fn read(data: &Data, names: impl Iterator<Item = &'static str>) -> Settings {
        let given = |name| Some((name, data.get(name).filter(|value| !value.is_null())?.clone()));
        Settings { values: names.filter_map(given).collect() }
    }

    /// The value as the data writes it, under a setting's word; None where the setting is left out.
    pub fn held(&self, name: &str) -> Option<&Data> {
        self.values.iter().find(|(held, _)| *held == name).map(|(_, data)| data)
    }

    /// The value the object is set to; None where the setting is left out, or set to what its key does not take.
    pub fn own<K: ValueKind>(&self, setting: &SettingDeclaration<K>) -> Option<K::Value> {
        setting.taken(self.held(setting.name())?).ok()
    }

    /// What plays: the value the object is set to, else the key's start.
    pub fn get<K: ValueKind>(&self, setting: &SettingDeclaration<K>) -> K::Value {
        self.own(setting).unwrap_or_else(|| setting.default_value())
    }

    /// Sets a value the key takes; None takes the setting out.
    pub fn set<K: ValueKind>(
        &mut self,
        setting: &SettingDeclaration<K>,
        value: Option<K::Value>,
    ) -> Result<(), Refusal> {
        let checked = value.map(|value| setting.checked(&value)).transpose()?;
        self.values.retain(|(name, _)| *name != setting.name());
        if let Some(value) = checked {
            self.values.push((setting.name(), setting.kind().written(&value)));
        }
        Ok(())
    }

    /// Changes a setting's value as the data writes it, in place, where the object holds one, such as a name renamed
    /// wherever it stands in the value.
    pub fn change<K: ValueKind>(
        &mut self,
        setting: &SettingDeclaration<K>,
        change: impl FnOnce(&mut Data),
    ) {
        if let Some((_, data)) = self.values.iter_mut().find(|(held, _)| *held == setting.name()) {
            change(data);
        }
    }
}
