// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an object's layout says that is the same wherever the object is: how its data saves each setting, in the file's
//! order, and the tabs its page places them on; worked out once for each layout.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::data::Data;
use crate::editing::described::{HasSettings, ObjectLayout, SettingsTab};
use crate::editing::kind::ValueKind;
use crate::editing::setting::Setting;
use crate::editing::settings::Settings;
use crate::editing::value_error::NearestValueError;

type WriteSetting = Box<dyn Fn(&Settings) -> Option<Data>>;
type PlaySetting = Box<dyn Fn(&Settings) -> Data>;
type CheckData = Box<dyn Fn(&Data) -> Result<(), NearestValueError>>;

/// How an object's data saves one setting: its word there, how the value under it is checked, what is written, and what
/// the setting plays.
pub(crate) struct SavedSetting {
    name: &'static str,
    /// What follows the setting's word in each word the object's data saves its value under, its kind's.
    suffixes: &'static [&'static str],
    written: WriteSetting,
    played: PlaySetting,
    taken: CheckData,
}

impl SavedSetting {
    pub(crate) fn of<K: ValueKind>(setting: &'static Setting<K>) -> SavedSetting {
        SavedSetting {
            name: setting.name(),
            suffixes: setting.kind().saved_suffixes(),
            written: Box::new(move |settings| written_value(settings, setting)),
            played: Box::new(move |settings| played_value(settings, setting)),
            taken: Box::new(move |data| setting.taken(data).map(|_| ())),
        }
    }

    /// The setting's word in the file.
    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    /// Each word the object's data saves the setting's value under, in order.
    fn words(&self) -> impl Iterator<Item = String> + '_ {
        self.suffixes.iter().map(|suffix| format!("{}{suffix}", self.name))
    }

    /// The value as the store has it, from an object's data: the data under the setting's word, or, for a value saved
    /// under several words, the list of their data in order; None where the data leaves the setting out.
    fn gathered(&self, data: &Data) -> Option<Data> {
        let value = data.get(self.name).filter(|value| !value.is_null())?;
        if self.suffixes.len() == 1 {
            return Some(value.clone());
        }
        let part = |word: String| data.get(&word).cloned().unwrap_or(Data::Null);
        Some(Data::List(self.words().map(part).collect()))
    }

    /// The pairs of word and data an object's data saves a value of the store under: the value under the setting's word,
    /// or each of a list's items under its own word.
    fn saved(&self, stored: Data) -> Vec<(Data, Data)> {
        if self.suffixes.len() == 1 {
            return vec![(Data::text(self.name), stored)];
        }
        let words = self.words().map(Data::Text);
        words.zip(stored.items().iter().cloned()).collect()
    }
}

/// A setting's value as the data writes it, where the object has one the setting takes; left out where it is what plays
/// with the setting left out, unless the setting is optional and plays nothing of its own when left out.
fn written_value<K: ValueKind>(settings: &Settings, setting: &Setting<K>) -> Option<Data> {
    let held = settings.held(setting.name())?;
    let own = setting.taken(held).ok()?;
    (setting.is_optional() || own != settings.default_value(setting)).then(|| held.clone())
}

/// What a setting plays, as the data writes it: `false` for an optional one that is left out.
fn played_value<K: ValueKind>(settings: &Settings, setting: &Setting<K>) -> Data {
    match settings.own(setting) {
        None if setting.is_optional() => Data::Bool(false),
        own => setting.kind().written(&own.unwrap_or_else(|| settings.default_value(setting))),
    }
}

thread_local! {
    /// The settings layouts worked out on this thread, each by the address of the function that gives its layout.
    static WORKED_OUT: RefCell<HashMap<usize, Rc<SettingsLayout>>> = RefCell::default();
}

/// An object's settings as its data saves them, in its file's order, each word once, and the tabs its page places them
/// on.
pub struct SettingsLayout {
    saved: Vec<SavedSetting>,
    tabs: Vec<SettingsTab>,
}

impl SettingsLayout {
    /// The settings layout of the layout a function gives, which is the same at each call.
    pub fn of<O: HasSettings, C>(layout: fn() -> ObjectLayout<O, C>) -> Rc<SettingsLayout> {
        let address = layout as usize;
        let worked_out = WORKED_OUT.with_borrow(|layouts| layouts.get(&address).cloned());
        worked_out.unwrap_or_else(|| {
            let made = Rc::new(layout().into_settings_layout());
            WORKED_OUT.with_borrow_mut(|layouts| layouts.insert(address, Rc::clone(&made)));
            made
        })
    }

    /// The settings layout of settings in the file's order, the first of those that share a word reading and writing it,
    /// such as the places of one list, and of tabs.
    pub(crate) fn new(
        settings: impl Iterator<Item = SavedSetting>,
        tabs: Vec<SettingsTab>,
    ) -> SettingsLayout {
        let mut saved: Vec<SavedSetting> = Vec::new();
        for setting in settings {
            if saved.iter().all(|earlier| earlier.name != setting.name) {
                saved.push(setting);
            }
        }
        SettingsLayout { saved, tabs }
    }

    /// The object's settings read from its data, each as its words in the data save it; a value its setting does not
    /// take takes the setting's nearest value, such as a number past its range its range's end, or is left out to play
    /// its start.
    pub fn settings_of(&self, data: &Data) -> Settings {
        let mut taken = Vec::new();
        for setting in &self.saved {
            let Some(value) = setting.gathered(data) else {
                continue;
            };
            let used = match (setting.taken)(&value) {
                Ok(()) => Some(value),
                Err(refused) => refused.nearest,
            };
            taken.extend(used.map(|used| (setting.name, used)));
        }
        Settings::read(&Data::map_of(taken), self.saved.iter().map(SavedSetting::name))
    }

    /// Whether the object's data saves one of its settings under a word, such as a time setting's unit under its word
    /// with the unit's suffix.
    pub fn saves_under(&self, word: &str) -> bool {
        self.saved.iter().any(|setting| setting.words().any(|saved| saved == word))
    }

    /// The object's settings as its data saves them, each under its words, in the file's order: each set to other than
    /// its start, an optional one whenever set.
    pub fn written(&self, settings: &Settings) -> Vec<(Data, Data)> {
        let written = |setting: &SavedSetting| Some(setting.saved((setting.written)(settings)?));
        self.saved.iter().filter_map(written).flatten().collect()
    }

    /// What one store plays where another plays something else, each setting's value under its words, `false` where the
    /// one leaves an optional setting out.
    pub fn changes(&self, from: &Settings, to: &Settings) -> Vec<(Data, Data)> {
        let changed = |setting: &SavedSetting| {
            let played = (setting.played)(to);
            (played != (setting.played)(from)).then(|| match played {
                Data::Bool(false) => vec![(Data::text(setting.name), played)],
                _ => setting.saved(played),
            })
        };
        self.saved.iter().filter_map(changed).flatten().collect()
    }

    /// A store with changes made to it, as `changes` gives them; a change that its setting does not take is read as
    /// the object's data is.
    pub fn with_changes(&self, settings: &Settings, changes: &[(Data, Data)]) -> Settings {
        let is_changed = |word: &Data| changes.iter().any(|(changed, _)| changed == word);
        let rest = self.written(settings).into_iter().filter(|(word, _)| !is_changed(word));
        self.settings_of(&Data::Map(changes.iter().cloned().chain(rest).collect()))
    }

    /// Its settings' words in the file, in its file's order.
    pub fn names(&self) -> Vec<&'static str> {
        self.saved.iter().map(SavedSetting::name).collect()
    }

    /// Each tab's name, and its columns of the settings it shows.
    pub fn tab_placements(&self) -> Vec<SettingsTab> {
        self.tabs.clone()
    }
}
