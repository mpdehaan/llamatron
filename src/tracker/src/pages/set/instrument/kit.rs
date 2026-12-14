// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's voices' names: choosing one shows its settings beside, ENTER renames it, and `Bksp` gives back its slot's name.

use llamatron_core::editing::listing::NamedObject;
use llamatron_session::document::sound_addresses::kit_of;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::messages;
use llamatron_synthesis::constants::spec::{KIT_VOICES, OSCILLATORS};
use llamatron_synthesis::synth::oscillators::kit::KitVoiceSettings;

use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::field::{ChosenName, Clearing, Edit, Field};
use crate::prelude::*;

/// A voice's name in the column of names, by its number from 1, the chosen voice's marked: ENTER renames it, `Bksp`
/// gives back its slot's name, and choosing it shows its settings beside.
pub(super) fn name_field(
    voice: &NamedObject<KitVoiceSettings>,
    number: usize,
    chosen: usize,
    wiring: &Wiring,
) -> Field {
    let words = [(fill::NAME, voice.name.as_str().into())];
    let title = named(messages::MSG_RENAME_VOICE_PROMPT, &words);
    let is_chosen = if number == chosen { ChosenName::Yes } else { ChosenName::No };
    let field = Field::list_item(&voice.name, &title, is_chosen)
        .with_clear(Clearing::Reset)
        .on_focus(move |app| app.view.kit_voice = number - 1);
    wiring.voice_name(number, field)
}

impl InstrumentEditor {
    /// Renames a kit's voice, by its number from 1, as typed, or gives it back its slot's name where nothing is typed or
    /// `Bksp` is pressed.
    pub(super) fn rename_voice(&self, app: &mut App, number: usize, edit: &Edit) {
        let name = match edit {
            Edit::Text(typed) if !typed.trim().is_empty() => Some(typed.trim().to_string()),
            Edit::Text(_) | Edit::Clear => None,
            _ => return,
        };
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let sound = Sound::of(instrument);
        let mut kit = kit_of(&sound);
        kit.rename_voice(number, name);
        let changed = sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data());
        self.write_sound(app, &changed);
    }
}
