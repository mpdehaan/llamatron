// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Envelopes tab.

use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::{Sound, ENVELOPE_PARTS};

impl InstrumentEditor {
    pub(super) fn envelopes_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let columns = ENVELOPE_PARTS
            .iter()
            .map(|part| {
                let mut fields = vec![Self::type_field(sound, part, wiring)];
                fields.extend(Self::setting_fields(sound, part, wiring));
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
                    fields.push(wiring.connected(
                        Write::Connection(key),
                        Field::toggle(label, !sound.connection_off(key)),
                    ));
                }
                TabColumn::new(Some(&named_in(MSG_PART_HEADINGS, part)), fields)
            })
            .collect();
        Tab::new(synths::MSG_ENVELOPES_TAB, columns)
    }

    fn filter_unhooks_env2(sound: &Sound) -> bool {
        sound.part_unhooks(SoundSetting::FILTER, spec::DISCONNECT_FILTER)
    }
}
