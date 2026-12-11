// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a field of the instrument page changes.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{KIT_VOICES, OSCILLATORS};

use super::voice_part_settings::kit_of;
use super::wiring::Write;
use super::InstrumentEditor;
use crate::fields::field::Edit;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

pub(super) fn value_to_write(edit: Edit) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::whole(number))),
        Edit::Toggle(on) => Some(Some(Data::Bool(on))),
        Edit::Choice(chosen) => Some(Some(Data::text(&chosen))),
        Edit::Text(text) if text.trim().is_empty() => Some(None),
        Edit::Text(text) => Some(Some(Data::text(text.trim()))),
        Edit::Clear => Some(None),
        _ => None,
    }
}

pub(super) fn change_sound(sound: &Sound, write: Write, value: Option<Data>) -> Data {
    match write {
        Write::Sound(name) => sound.with_value(name, value.unwrap_or(Data::Null)),
        Write::PartType(part) => {
            let kind = value.as_ref().and_then(Data::as_str).unwrap_or("").to_string();
            sound.with_part_type(part, &kind)
        }
        Write::VoiceName(number) => {
            let mut kit = kit_of(sound);
            kit.rename_voice(number, value.as_ref().and_then(Data::as_str).map(str::to_string));
            sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data())
        }
    }
}

impl InstrumentEditor {
    pub(super) fn edit_write(&self, app: &mut App, write: Write, edit: &Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let Some(value) = value_to_write(edit.clone()) else {
            return;
        };
        let changed = change_sound(&Sound::of(instrument), write, value);
        self.target().write_sound(app, &changed);
    }
}
