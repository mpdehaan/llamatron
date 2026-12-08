// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens the Keyswitch Map dialog, and stores its slots.

use llamatron_model::file::data::Data;
use llamatron_names::spec;
use llamatron_strings::{messages, named};

use super::InstrumentEditor;
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::music::keyswitches::{instrument_keyswitches, Keyswitch};
use crate::page_core::app::App;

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

fn slots_to_store(slots: &[Keyswitch]) -> Option<Data> {
    let stored: Vec<Data> = slots.iter().map(slot_to_store).collect();
    let is_any_filled = stored.iter().any(|slot| !slot.is_null());
    is_any_filled.then_some(Data::List(stored))
}

impl InstrumentEditor {
    pub(super) fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = instrument_keyswitches(app, Some(&self.name));
        let title = named(
            messages::MSG_KEYSWITCH_MAP_TITLE,
            &[(spec::INSTRUMENT, self.label().into())],
        );
        let target = self.target();
        let then = Box::new(move |app: &mut App, slots: Vec<Keyswitch>| {
            target.change(app, |instrument| {
                // The map's slots hold notes the keyswitches take.
                let _ = instrument.set_keyswitches(slots_to_store(&slots));
            });
        });
        app.show_dialog(Box::new(KeyswitchMapDialog::new(&title, keyswitches, then)));
    }
}
