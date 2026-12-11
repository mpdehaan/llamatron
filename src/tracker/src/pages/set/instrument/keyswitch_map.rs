// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens the Keyswitch Map dialog, and stores its slots.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::KEYSWITCHES;
use llamatron_model::objects::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_strings::messages;

use super::InstrumentEditor;
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::fields::settings_target::LayoutObjectTarget as _;
use crate::music::keyswitches::{instrument_keyswitches, Keyswitch};
use crate::prelude::*;

/// A slot of the map as the instrument's keyswitch.
fn named_keyswitch(slot: &Keyswitch) -> NamedKeyswitch {
    let mut keyswitch = NamedKeyswitch::default();
    // The map's slots hold names and notes a keyswitch takes.
    let _ = keyswitch.set(&NAME, slot.name.clone());
    let _ = keyswitch.set(&NOTE, slot.note);
    keyswitch
}

/// The map's slots as the instrument's keyswitches; none where no slot holds a name or a note.
fn keyswitches_of(slots: &[Keyswitch]) -> Option<Vec<NamedKeyswitch>> {
    let keyswitches: Vec<NamedKeyswitch> = slots.iter().map(named_keyswitch).collect();
    keyswitches.iter().any(|keyswitch| !keyswitch.is_empty()).then_some(keyswitches)
}

impl InstrumentEditor {
    pub(super) fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = instrument_keyswitches(app, Some(&self.name));
        let title =
            named(messages::MSG_KEYSWITCH_MAP_TITLE, &[(fill::INSTRUMENT, self.label().into())]);
        let target = self.target();
        let then = Box::new(move |app: &mut App, slots: Vec<Keyswitch>| {
            // The map holds a keyswitch for each slot.
            target.change(app, |instrument| instrument.set(&KEYSWITCHES, keyswitches_of(&slots)));
        });
        app.show_dialog(Box::new(KeyswitchMapDialog::new(&title, keyswitches, then)));
    }
}
