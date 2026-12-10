// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object's settings: the one store of the values an object is set to, a private field of its object, read and
//! written only through each setting's key.

use crate::data::Data;
use crate::editing::key::Key;
use crate::editing::kind::Kind;
use crate::editing::refusal::Refusal;

/// The values an object is set to, each under its key's word in the file, as the set's data writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    values: Vec<(&'static str, Data)>,
}

impl Settings {
    /// The values some data gives the settings of the words named, each as the data writes it.
    pub fn read(data: &Data, names: impl Iterator<Item = &'static str>) -> Settings {
        let values = names.filter_map(|name| Some((name, data.get(name)?.clone()))).collect();
        Settings { values }
    }

    /// The value the object is set to; None where the setting is left out, or set to what its key does not take.
    pub fn own<K: Kind>(&self, key: &Key<K>) -> Option<K::Value> {
        let data =
            self.values.iter().find(|(name, _)| *name == key.name()).map(|(_, data)| data)?;
        let value = key.kind().read(data)?;
        key.checked(value).ok()
    }

    /// What plays: the value the object is set to, else the key's start.
    pub fn get<K: Kind>(&self, key: &Key<K>) -> K::Value {
        self.own(key).unwrap_or_else(|| key.start())
    }

    /// Sets a value the key takes; None takes the setting out.
    pub fn set<K: Kind>(&mut self, key: &Key<K>, value: Option<K::Value>) -> Result<(), Refusal> {
        let checked = value.map(|value| key.checked(value)).transpose()?;
        self.values.retain(|(name, _)| *name != key.name());
        if let Some(value) = checked {
            self.values.push((key.name(), key.kind().written(&value)));
        }
        Ok(())
    }
}
