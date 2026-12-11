// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Envelopes tab.

use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::sound::ENVELOPE_PARTS;
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::voice_part_settings::VoicePlace;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

impl InstrumentEditor {
    /// The Envelopes tab: a column for each of Env 1 to Env 3, its type, its type's settings, and where it is wired.
    pub(super) fn envelopes_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let mut columns = Vec::new();
        for part in ENVELOPE_PARTS {
            let mut fields = vec![Self::type_field(sound, part, wiring)];
            if Self::is_edited(sound, VoicePlace::Part(part)) {
                fields.extend(self.edited_part_fields(app, wiring, VoicePlace::Part(part)));
            }
            if let Some((key, label)) = Self::envelope_connection(sound, part) {
                fields.push(wiring.connected(
                    Write::Connection(key),
                    Field::toggle(label, !sound.synth().connection_off(key)),
                ));
            }
            columns.push(TabColumn::new(Some(&named_in(MSG_PART_HEADINGS, part)), fields));
        }
        FieldTab::new(synths::MSG_ENVELOPES_TAB, columns)
    }

    /// The fixed connection an envelope's column shows with its switch, as its key and label: Env 1 to the Amp, and
    /// Env 2 to the filter where it is on and the filter does not take it apart.
    fn envelope_connection(sound: &Sound, part: &str) -> Option<(&'static str, &'static str)> {
        match part {
            spec::ENV1 => Some((spec::DISCONNECT_AMP, synths::MSG_TO_AMP_LABEL)),
            spec::ENV2
                if sound.part_type(part) != spec::NONE && !Self::filter_unhooks_env2(sound) =>
            {
                Some((spec::DISCONNECT_FILTER, synths::MSG_TO_FILTER_LABEL))
            }
            _ => None,
        }
    }

    fn filter_unhooks_env2(sound: &Sound) -> bool {
        sound.synth().part_unhooks(SoundWords::FILTER, spec::DISCONNECT_FILTER)
    }
}
