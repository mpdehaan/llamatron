// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Envelopes tab.

use llamatron_core::editing::setting::SettingId;
use llamatron_session::document::settings::named_in;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::sound::settings::{DISCONNECT_AMP, DISCONNECT_FILTER};
use llamatron_synthesis::synth::sound::ENVELOPE_PARTS;
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::voice_part_settings::VoicePlace;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

/// The fixed connection an envelope's column shows with its switch: Env 1's to the Amp, and Env 2's to the filter.
fn connection_of(part: &str) -> Vec<SettingId> {
    match part {
        spec::ENV1 => vec![DISCONNECT_AMP.id()],
        spec::ENV2 => vec![DISCONNECT_FILTER.id()],
        _ => Vec::new(),
    }
}

impl InstrumentEditor {
    /// The Envelopes tab: a column for each of Env 1 to Env 3, its type, its type's settings, and where it is wired.
    pub(super) fn envelopes_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let mut columns = Vec::new();
        for part in ENVELOPE_PARTS {
            let mut fields = self.type_fields(app, part, wiring);
            if Self::is_edited(sound, VoicePlace::Part(part)) {
                fields.extend(self.edited_part_fields(app, wiring, VoicePlace::Part(part)));
            }
            fields.extend(self.sound_fields(app, &connection_of(part), wiring));
            columns.push(TabColumn::new(Some(&named_in(MSG_PART_HEADINGS, part)), fields));
        }
        FieldTab::new(synths::MSG_ENVELOPES_TAB, columns)
    }
}
