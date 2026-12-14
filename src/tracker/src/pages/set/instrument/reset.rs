// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts the part of a sound under the cursor back as its Type starts.

use llamatron_core::data::Data;
use llamatron_core::editing::setting::SettingId;
use llamatron_session::document::settings::named_in;
use llamatron_session::document::sound_addresses::{kit_of, voice_name, VoicePlace};
use llamatron_session::document::sound_tabs::SoundRow;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::{messages, synths};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{
    EFFECT, EFFECTS, KIT_VOICES, LFOS, MATRIX, OSCILLATORS,
};
use llamatron_synthesis::effects::text::MSG_EFFECT_BLOCK_LABEL;
use llamatron_synthesis::synth::sound::{part_type_setting, settings, VOICE_PARTS};
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::InstrumentEditor;
use crate::dialogs::{ConfirmDialog, DefaultAnswer};
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

/// What a reset puts back. Voices and slots are counted from 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ResetTarget {
    Part(&'static str),
    Voice(usize),
    Slot(&'static str, usize),
}

impl ResetTarget {
    /// The part a field of one of the sound's settings belongs to, its tab showing the setting beside it: a part's
    /// type, Volume the Amp's, Voices the oscillators', and each envelope's connection.
    pub(super) fn of_sound(setting: SettingId) -> Option<ResetTarget> {
        let typed = VOICE_PARTS.into_iter().find(|part| part_type_setting(part) == Some(setting));
        let beside = settings_beside().into_iter().find(|(each, _)| *each == setting);
        beside.map(|(_, part)| part).or(typed).map(ResetTarget::Part)
    }

    /// What the reset key puts back on a row of a sound's page: the part it belongs to; nothing on the instrument's or
    /// a mixer's own settings.
    pub(super) fn of_row(row: SoundRow) -> Option<ResetTarget> {
        match row {
            SoundRow::Sound(setting) => ResetTarget::of_sound(setting),
            SoundRow::Block { number, .. } => Some(ResetTarget::Slot(EFFECTS, number)),
            SoundRow::Modulator { number, .. } => Some(ResetTarget::Slot(LFOS, number)),
            SoundRow::Route { number, .. } => Some(ResetTarget::Slot(MATRIX, number)),
            SoundRow::Part { place, .. } => Some(ResetTarget::of_place(place)),
            SoundRow::KitVoice(number) => Some(ResetTarget::Voice(number)),
            SoundRow::Instrument(_) | SoundRow::Mixer(_) | SoundRow::Plays(_) => None,
        }
    }

    /// The part in a place, as its type starts.
    fn of_place(place: VoicePlace) -> ResetTarget {
        match place {
            VoicePlace::Part(part) => ResetTarget::Part(part),
            VoicePlace::Item { list, number } => ResetTarget::Slot(list, number),
            VoicePlace::KitVoice { number } => ResetTarget::Voice(number),
        }
    }

    fn shown_name(self, sound: &Sound) -> String {
        match self {
            ResetTarget::Part(part) => named_in(MSG_PART_HEADINGS, part),
            ResetTarget::Voice(number) => voice_name(sound, number).unwrap_or_default(),
            ResetTarget::Slot(list, number) => {
                let template = match list {
                    EFFECTS => MSG_EFFECT_BLOCK_LABEL,
                    LFOS => synths::MSG_LFO_LABEL,
                    _ => synths::MSG_SLOT_HEADING,
                };
                named(template, &[(fill::NUMBER, number.into())])
            }
        }
    }

    fn reset(self, sound: &Sound) -> Option<Data> {
        match self {
            ResetTarget::Part(part) => {
                let mut changed = sound.with_part_reset(part);
                if let Some(setting) = setting_beside(part) {
                    changed.remove(setting);
                }
                Some(changed)
            }
            ResetTarget::Voice(number) => {
                let mut kit = kit_of(sound);
                kit.reset_voice(number);
                Some(sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data()))
            }
            ResetTarget::Slot(list, number) => {
                let type_key = match list {
                    EFFECTS => EFFECT,
                    _ => spec::TYPE,
                };
                Some(sound.with_item_reset(list, number, type_key))
            }
        }
    }
}

/// The settings that a part's tab shows and the sound stores beside the part, each with its part.
fn settings_beside() -> Vec<(SettingId, &'static str)> {
    vec![
        (settings::VOLUME.id(), spec::AMP),
        (settings::VOICES.id(), OSCILLATORS),
        (settings::DISCONNECT_AMP.id(), spec::ENV1),
        (settings::DISCONNECT_FILTER.id(), spec::ENV2),
    ]
}

/// The setting that a part's tab shows and the sound stores beside the part, by its word.
fn setting_beside(part: &str) -> Option<&'static str> {
    let beside = settings_beside().into_iter().find(|(_, each)| *each == part);
    beside.map(|(setting, _)| setting.name())
}

impl InstrumentEditor {
    pub(super) fn ask_reset(&self, app: &mut App, target: ResetTarget) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let what = target.shown_name(&Sound::of(instrument));
        let words = [(fill::WHAT, what.as_str().into())];
        let question = named(messages::MSG_RESET_QUESTION, &words);
        let editor = self.clone();
        let no_lines = Vec::new();
        let dialog =
            ConfirmDialog::new(&question, no_lines, DefaultAnswer::Yes, TitleKind::Confirm)
                .then(move |app: &mut App| editor.reset(app, target));
        app.show_dialog(Box::new(dialog));
    }

    fn reset(&self, app: &mut App, target: ResetTarget) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        if let Some(changed) = target.reset(&Sound::of(instrument)) {
            self.write_sound(app, &changed);
        }
    }
}
