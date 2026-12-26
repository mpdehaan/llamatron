// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of an instrument's keyswitches: its name and its note, reached through their declarations
//! (`keyswitch.own(&NOTE)`), each slot of the instrument's map holding one, empty where it holds neither.

use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;

use crate::objects::instrument::named_keyswitch_settings::named_keyswitch_layout;
pub use crate::objects::instrument::named_keyswitch_settings::{NAME, NOTE};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedKeyswitch {
    settings: Settings,
}

impl NamedKeyswitch {
    /// A keyswitch of a name on a MIDI note, or why the note cannot be one.
    pub fn new(name: &str, note: i64) -> Result<NamedKeyswitch, ValueError> {
        let mut keyswitch = NamedKeyswitch::default();
        keyswitch.set(&NAME, Some(name.to_string()))?;
        keyswitch.set(&NOTE, Some(note))?;
        Ok(keyswitch)
    }

    /// Whether the slot holds neither a name nor a note.
    pub fn is_empty(&self) -> bool {
        *self == NamedKeyswitch::default()
    }
}

impl HasSettings for NamedKeyswitch {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for NamedKeyswitch {
    fn of(settings: Settings) -> NamedKeyswitch {
        NamedKeyswitch { settings }
    }

    fn layout() -> ObjectLayout<NamedKeyswitch> {
        named_keyswitch_layout()
    }
}
