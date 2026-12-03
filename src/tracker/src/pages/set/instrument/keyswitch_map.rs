// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Instrument page's Keyswitch Map dialog, and the code that stores its slots.

use llamatron_model::file::data::Data;
use llamatron_names::spec;
use llamatron_strings::{messages, named};

use super::InstrumentEditor;
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::fields::settings_target::SettingsTarget;
use crate::music::keyswitches::{instrument_keyswitches, Keyswitch};
use crate::page_core::app::App;

/// A slot as the file holds it. An empty slot is null.
fn slot_to_store(slot: &Keyswitch) -> Data {
    let mut pairs = Vec::new();
    if let Some(name) = &slot.name {
        pairs.push((Data::text(spec::NAME), Data::text(name)));
    }
    if let Some(note) = slot.note {
        pairs.push((Data::text(spec::NOTE), Data::whole(note)));
    }
    if pairs.is_empty() {
        Data::Null
    } else {
        Data::Map(pairs)
    }
}

/// The slots as the file holds them, or None if all of them are empty.
fn slots_to_store(slots: &[Keyswitch]) -> Option<Data> {
    let stored: Vec<Data> = slots.iter().map(slot_to_store).collect();
    let is_any_filled = stored.iter().any(|slot| !slot.is_null());
    is_any_filled.then_some(Data::List(stored))
}

impl InstrumentEditor {
    /// Open the Keyswitch Map. OK stores all ten slots as one undo step.
    pub(super) fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = instrument_keyswitches(app, Some(&self.name));
        let title = named(
            messages::MSG_KEYSWITCH_MAP_TITLE,
            &[(spec::INSTRUMENT, self.name.as_str().into())],
        );
        let target = self.target();
        let then = Box::new(move |app: &mut App, slots: Vec<Keyswitch>| {
            target.write(app, spec::KEYSWITCHES, slots_to_store(&slots));
        });
        app.show_dialog(Box::new(KeyswitchMapDialog::new(&title, keyswitches, then)));
    }
}
