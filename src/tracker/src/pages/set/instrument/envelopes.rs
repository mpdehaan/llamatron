// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Envelopes tab.

use llamatron_names::spec;
use llamatron_strings::{labels, synths};

use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::{Sound, ENVELOPE_PARTS};
use crate::tables::sounds::described;

impl InstrumentEditor {
    pub(super) fn envelopes_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let columns = ENVELOPE_PARTS
            .iter()
            .map(|part| {
                let mut fields = vec![Self::type_field(sound, part, wiring)];
                fields.extend(Self::setting_fields(sound, part, wiring));
                // Each envelope's connection stands at the foot of its column, so that its settings sit level with the
                // others': Env 1's To Amp, and Env 2's To Filter while Env 2 is on and the Filter tab holds a part with
                // an Env amount for it to reach.
                let connection = match *part {
                    spec::ENV1 => Some((spec::DISCONNECT_AMP, synths::MSG_TO_AMP_LABEL)),
                    spec::ENV2
                        if sound.part_type(part) != spec::NONE
                            && !Self::filter_unhooks_env2(sound) =>
                    {
                        Some((spec::DISCONNECT_FILTER, synths::MSG_TO_FILTER_LABEL))
                    }
                    _ => None,
                };
                if let Some((key, label)) = connection {
                    fields.push(wiring.wired(
                        Write::Connection(key),
                        Field::toggle(label, !sound.connection_off(key)),
                    ));
                }
                TabColumn::new(Some(&named_in(labels::MSG_PART_HEADINGS, part)), fields)
            })
            .collect();
        Tab::new(synths::MSG_ENVELOPES_TAB, columns)
    }

    /// Whether the Filter tab's part takes Env 2's place itself, as a low-pass gate does, leaving To Filter nothing to
    /// reach.
    fn filter_unhooks_env2(sound: &Sound) -> bool {
        let filter_type = sound.part_type(spec::FILTER);
        described(&filter_type)
            .is_some_and(|described| described.unhooks.contains(&spec::DISCONNECT_FILTER))
    }
}
