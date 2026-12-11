// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a field of the instrument page changes.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_synthesis::constants::spec::{KIT_VOICES, MATRIX, OSCILLATORS, SOURCE, VIA};
use llamatron_synthesis::synth::matrix;

use super::matrix::sources::{control_number, CONTROL_PREFIX, DEFAULT_CC};
use super::voice_part_settings::{kit_of, VoicePlace};
use super::wiring::Write;
use super::InstrumentEditor;
use crate::constants::{pages, spec};
use crate::fields::field::Edit;
use crate::fields::settings_target::SettingsTarget as _;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

struct FieldWrite {
    write: Write,
    value: Option<Data>,
}

struct CcChange {
    number: usize,
    name: &'static str,
    control: i64,
}

fn find_cc_change(write: Write, edit: &Edit, sound: &Sound) -> Option<CcChange> {
    let (number, name, control) = match (write, edit) {
        (Write::Item(MATRIX, number, name @ (SOURCE | VIA)), Edit::Choice(chosen))
            if chosen == pages::MIDI_CC =>
        {
            let end = if name == SOURCE { &matrix::SOURCE } else { &matrix::VIA };
            let read = sound.matrix_route(number).get(end);
            (number, name, control_number(&read).unwrap_or(DEFAULT_CC))
        }
        (Write::Item(MATRIX, number, spec::SOURCE_CC), Edit::Number(control)) => {
            (number, SOURCE, *control)
        }
        (Write::Item(MATRIX, number, spec::VIA_CC), Edit::Number(control)) => {
            (number, VIA, *control)
        }
        (Write::Item(MATRIX, number, spec::SOURCE_CC), Edit::Clear) => (number, SOURCE, DEFAULT_CC),
        (Write::Item(MATRIX, number, spec::VIA_CC), Edit::Clear) => (number, VIA, DEFAULT_CC),
        _ => return None,
    };
    Some(CcChange { number, name, control })
}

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
    let sound_value = |value: Option<Data>| value.unwrap_or(Data::Null);
    match write {
        Write::Sound(name) => sound.with_value(name, sound_value(value)),
        Write::PartType(part) => {
            let kind = value.as_ref().and_then(Data::as_str).unwrap_or("").to_string();
            sound.with_part_type(part, &kind)
        }
        Write::VoiceName(number) => {
            let mut kit = kit_of(sound);
            kit.rename_voice(number, value.as_ref().and_then(Data::as_str).map(str::to_string));
            sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data())
        }
        Write::Item(list, number, name) => {
            sound.with_item_values(list, number, &[(name, sound_value(value))])
        }
    }
}

impl InstrumentEditor {
    pub(super) fn edit_write(&self, app: &mut App, write: Write, edit: &Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let sound = Sound::of(instrument);
        if let Some(read) = find_cc_change(write, edit, &sound) {
            let control = read.control.clamp(0, MAX_CC_NUMBER);
            let value = Data::text(&format!("{CONTROL_PREFIX}{control}"));
            let changed = sound.with_item_values(MATRIX, read.number, &[(read.name, value)]);
            self.target().write_sound(app, &changed);
            return;
        }
        let Some(value) = value_to_write(edit.clone()) else {
            return;
        };
        self.write_value(app, &sound, FieldWrite { write, value });
    }

    fn write_value(&self, app: &mut App, sound: &Sound, written: FieldWrite) {
        let FieldWrite { write, value } = written;
        if let Write::Item(list, number, name) = write {
            // An item whose type's object shows the setting stores it through the object's setter, which refuses what it
            // does not take.
            let target = self.part_ref(VoicePlace::Item { list, number });
            if let Some(key) = target.row_key(&app.document, name) {
                target.write(app, key, value);
                return;
            }
        }
        self.target().write_sound(app, &change_sound(sound, write, value));
    }
}
