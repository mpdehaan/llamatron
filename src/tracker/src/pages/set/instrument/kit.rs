// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The columns of a kit: its voices' names, and the settings of the voice that is chosen, drawn from the voice's object.

use llamatron_core::editing::listing::NamedObject;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::messages;
use llamatron_synthesis::constants::spec::{KIT_VOICES, OSCILLATORS};
use llamatron_synthesis::synth::oscillators::kit::KitVoiceSettings;

use super::voice_part_settings::{kit_of, plays_a_kit, VoicePlace};
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::field::{ChosenName, Clearing, Edit, Field};
use crate::fields::tab_box::TabColumn;
use crate::prelude::*;

/// What a kit's voice is called, by its number from 1: its own name, else its slot's; none where the sound plays no kit.
pub(super) fn voice_name(sound: &Sound, number: usize) -> Option<String> {
    let voices = plays_a_kit(sound).then(|| kit_of(sound).voices())?;
    voices.item(number).map(|voice| voice.name.clone())
}

/// A voice's name in the column of names: ENTER renames it, `Bksp` gives back its slot's name, and choosing it shows
/// its settings beside.
fn name_field(
    voice: &NamedObject<KitVoiceSettings>,
    number: usize,
    chosen: usize,
    wiring: &mut Wiring,
) -> Field {
    let words = [(fill::NAME, voice.name.as_str().into())];
    let title = named(messages::MSG_RENAME_VOICE_PROMPT, &words);
    let is_chosen = if number == chosen { ChosenName::Yes } else { ChosenName::No };
    let field = Field::list_item(&voice.name, &title, is_chosen)
        .with_clear(Clearing::Reset)
        .on_focus(move |app| app.session.kit_voice = number - 1);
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
        self.target().write_sound(app, &changed);
    }

    /// The columns of a sound whose oscillators are a kit: its voices' names, then the chosen voice's settings, the first
    /// of their columns under the voice's name; none for any other sound.
    pub(super) fn kit_columns(
        &self,
        app: &App,
        sound: &Sound,
        wiring: &mut Wiring,
    ) -> Vec<TabColumn> {
        if !plays_a_kit(sound) {
            return Vec::new();
        }
        let voices = kit_of(sound).voices();
        let chosen = (app.session.kit_voice + 1).min(voices.items.len());
        let mut names = Vec::new();
        for (slot, voice) in voices.items.iter().enumerate() {
            names.push(name_field(voice, slot + 1, chosen, wiring));
        }
        let mut columns = vec![TabColumn::new(voices.heading, names)];
        let mut settings =
            self.edited_columns(app, wiring, VoicePlace::KitVoice { number: chosen });
        if let (Some(first), Some(voice)) = (settings.first_mut(), voices.item(chosen)) {
            first.heading.get_or_insert_with(|| voice.name.to_uppercase());
        }
        columns.extend(settings);
        columns
    }
}
