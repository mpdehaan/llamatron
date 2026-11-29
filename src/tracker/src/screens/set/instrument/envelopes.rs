// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Envelopes tab.

use super::{
    labels, named_in, spec, synths, Field, Ids, InstrumentEditor, Sound, Tab, TabColumn, Write,
    AMP_ENVELOPE, DISCONNECT_AMP, DISCONNECT_FILTER, ENVELOPE_PARTS, FILTER_ENVELOPE, NO_ENVELOPE,
};

impl InstrumentEditor {
    pub(super) fn envelopes_tab(sound: &Sound, ids: &mut Ids) -> Tab {
        let columns = ENVELOPE_PARTS
            .iter()
            .map(|part| {
                let mut fields = vec![Self::type_field(sound, part, ids)];
                fields.extend(Self::setting_fields(sound, part, ids));
                // Each envelope's connection stands at the foot of its column, so that its settings sit level with the
                // others': Env 1's To Amp, and Env 2's To Filter while Env 2 is on and the Filter tab holds a part with
                // an Env amount for it to reach.
                let connection = match *part {
                    AMP_ENVELOPE => Some((DISCONNECT_AMP, synths::MSG_TO_AMP_LABEL)),
                    FILTER_ENVELOPE
                        if sound.part_type(part) != NO_ENVELOPE
                            && !Self::filter_unhooks_env2(sound) =>
                    {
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
        Tab::new(synths::MSG_ENVELOPES_TAB, columns)
    }

    /// Whether the Filter tab's part takes Env 2's place itself, as a low-pass gate does, leaving To Filter nothing to
    /// reach.
    fn filter_unhooks_env2(sound: &Sound) -> bool {
        let filter_type = sound.part_type(spec::FILTER);
        crate::tables::sounds::described(&filter_type)
            .is_some_and(|described| described.unhooks.contains(&DISCONNECT_FILTER))
    }
}
