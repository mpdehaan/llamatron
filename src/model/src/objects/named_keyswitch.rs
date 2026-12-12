// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of an instrument's keyswitches: its name and its note, reached through their declarations
//! (`keyswitch.own(&NOTE)`), each slot of the instrument's map holding one, empty where it holds neither.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::settings::Settings;

use crate::objects::named_keyswitch_settings::named_keyswitch_layout;
pub use crate::objects::named_keyswitch_settings::{NAME, NOTE};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedKeyswitch {
    settings: Settings,
}

impl NamedKeyswitch {
    /// The slot as the file writes it: its settings, or nothing where it holds none.
    pub(crate) fn slot_data(&self) -> Data {
        let written = named_keyswitch_layout().written(&self.settings);
        if written.is_empty() {
            return Data::Null;
        }
        Data::map_of(written)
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
