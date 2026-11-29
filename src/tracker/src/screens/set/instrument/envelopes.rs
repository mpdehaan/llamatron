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
                // Env 2's switch stands at the foot of its column, so that its settings sit level with the others'.
                if *part == FILTER_ENVELOPE && sound.part_type(part) != NO_ENVELOPE {
                    fields.push(Field::toggle(
                        ids.at(Write::Sound(DISCONNECT_FILTER)),
                        synths::MSG_DISCONNECT_FILTER_LABEL,
                        flag(&sound.value(DISCONNECT_FILTER)),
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
