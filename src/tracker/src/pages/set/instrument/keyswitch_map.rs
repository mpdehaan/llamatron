// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Instrument page's Keyswitch Map: the dialog of the instrument's slots, and how they are stored.

use llamatron_model::file::data::Data;
use llamatron_names::spec;
use llamatron_strings::{messages, named};

use super::{change_instrument, InstrumentEditor};
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::music::keyswitches::{keyswitches_of, Keyswitch};
use crate::page_core::app::App;

impl InstrumentEditor {
    /// Open the Keyswitch Map, whose ten slots go into the instrument together on OK, as one undo step; a slot with nothing
    /// in it is written as none, and a map with nothing in any slot leaves the setting out of the file.
    pub(super) fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = keyswitches_of(app, Some(&self.name));
        let title = named(
            messages::MSG_KEYSWITCH_MAP_TITLE,
            &[(spec::INSTRUMENT, self.name.as_str().into())],
        );
        let name = self.name.clone();
        let then = Box::new(move |app: &mut App, slots: Vec<Keyswitch>| {
            let written: Vec<Data> = slots
                .iter()
                .map(|slot| {
                    let mut pairs = Vec::new();
                    if let Some(named) = &slot.name {
                        pairs.push((Data::text(spec::NAME), Data::text(named)));
                    }
                    if let Some(note) = slot.note {
                        pairs.push((Data::text(spec::NOTE), Data::whole(note)));
                    }
                    if pairs.is_empty() {
                        Data::Null
                    } else {
                        Data::Map(pairs)
                    }
                })
                .collect();
            let value = written
                .iter()
                .any(|slot| !slot.is_null())
                .then_some(Data::List(written));
            change_instrument(app, &name, |held| {
                held.set_written(spec::KEYSWITCHES, value);
            });
        });
        app.show_dialog(Box::new(KeyswitchMapDialog::new(&title, keyswitches, then)));
    }
}
