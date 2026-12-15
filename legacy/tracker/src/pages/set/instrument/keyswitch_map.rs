// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens the Keyswitch Map dialog, and stores its slots.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::KEYSWITCHES;
use llamatron_model::objects::named_keyswitch::NamedKeyswitch;
use llamatron_session::music::keyswitches::instrument_keyswitches;
use llamatron_strings::messages;

use super::InstrumentEditor;
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::fields::settings_target::LayoutObjectTarget as _;
use crate::prelude::*;

/// The map's slots as the instrument's keyswitches; none where no slot holds a name or a note.
fn keyswitches_of(slots: Vec<NamedKeyswitch>) -> Option<Vec<Option<NamedKeyswitch>>> {
    let slots = slots.into_iter().map(|keyswitch| (!keyswitch.is_empty()).then_some(keyswitch));
    let slots: Vec<Option<NamedKeyswitch>> = slots.collect();
    slots.iter().any(Option::is_some).then_some(slots)
}

impl InstrumentEditor {
    pub(super) fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = instrument_keyswitches(&app.session.document, Some(&self.name));
        let title =
            named(messages::MSG_KEYSWITCH_MAP_TITLE, &[(fill::INSTRUMENT, self.label().into())]);
        let target = self.target();
        let then = Box::new(move |app: &mut App, slots: Vec<NamedKeyswitch>| {
            // The map holds a keyswitch for each slot.
            target.change(app, |instrument| instrument.set(&KEYSWITCHES, keyswitches_of(slots)));
        });
        app.show_dialog(Box::new(KeyswitchMapDialog::new(&title, keyswitches, then)));
    }
}
