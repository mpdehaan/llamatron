// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Envelopes tab.

use super::*;

impl InstrumentEditor {
    pub(super) fn envelopes_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let columns = ENVELOPE_PARTS
            .iter()
            .map(|part| {
                let mut fields = vec![Self::type_field(sound, part, ids)];
                fields.extend(Self::setting_fields(sound, part, ids));
                // Each envelope's connection stands at the foot of its column, so that its settings sit level with the
                // others': Env 1's To Amp, and Env 2's To Filter while Env 2 is on.
                let connection = match *part {
                    AMP_ENVELOPE => Some((DISCONNECT_AMP, synths::MSG_TO_AMP_LABEL)),
                    FILTER_ENVELOPE if sound.part_type(part) != NO_ENVELOPE => {
                        Some((DISCONNECT_FILTER, synths::MSG_TO_FILTER_LABEL))
                    }
                    _ => None,
                };
                if let Some((key, label)) = connection {
                    fields.push(Field::toggle(
                        ids.at(Write::Connection(key)),
                        label,
                        !sound.connection_off(key),
                    ));
                }
                TabColumn::new(Some(&named_in(labels::MSG_PART_HEADINGS, part)), fields)
            })
            .collect();
        let mut tab = Tab::new(synths::MSG_ENVELOPES_TAB, columns);
        tab.not_ready = not_ready;
        tab
    }
}
