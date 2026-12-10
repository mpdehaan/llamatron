// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a field of the instrument page changes.

use llamatron_core::data::Data;
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_model::file::constants::file_format::{
    InstrumentKind, TrackSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_model::objects::instrument::{Instrument, InstrumentField};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::STARTING_GM_SOUND;
use llamatron_model::schema::tables::limits::MAX_GM_SOUND;
use llamatron_strings::errors;
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec::{EFFECTS, MATRIX, OFF, OSCILLATORS, RATE, SOURCE, VIA};
use llamatron_synthesis::synth::sound::described;
use llamatron_synthesis::{Control, Setting};

use super::effects::starting_point;
use super::matrix::sources::{control_number, CONTROL_PREFIX, DEFAULT_CC};
use super::values::{flag, part_list, text};
use super::voice_part_settings::{plays_a_kit, VoicePartRef, VoicePlace};
use super::wiring::Write;
use super::InstrumentEditor;
use crate::constants::{pages, spec};
use crate::fields::field::Edit;
use crate::fields::pickers::chosen_name;
use crate::fields::settings_target::SettingsTarget;
use crate::playback::instrument_sound::{ListItem, ListItemEntry, PartEntry, Sound};
use crate::prelude::*;
use crate::tables::sounds::KIT_ENGINE;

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
            let read = text(&sound.matrix_setting(number, name));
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

pub(super) fn value_to_write(edit: Edit, write: Write, gm_sound: i64) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::whole(number))),
        Edit::Toggle(on) => Some(Some(Data::Bool(on))),
        Edit::Choice(chosen) => Some(Some(Data::text(&chosen))),
        Edit::Text(text) if text.trim().is_empty() => Some(None),
        Edit::Text(text) => Some(Some(Data::text(text.trim()))),
        Edit::Clear => Some(None),
        Edit::Adjust(offset) if write == Write::GmSound => {
            let sound = gm_sound + offset;
            Some((sound > 0).then_some(Data::whole(sound.min(MAX_GM_SOUND))))
        }
        _ => None,
    }
}

pub(super) fn change_sound(sound: &Sound, write: Write, value: Option<Data>) -> Option<Data> {
    let sound_value = |value: Option<Data>| value.unwrap_or(Data::Null);
    match write {
        Write::Sound(name) => Some(sound.with_value(name, sound_value(value))),
        Write::PartType(part) => {
            let kind = value.as_ref().and_then(Data::as_str).unwrap_or("").to_string();
            let mut changed = sound.with_part_type(part, &kind);
            let unhooks = described(&kind).map_or(&[][..], |part| part.unhooks);
            // A connection that was turned on by hand is removed, so that the new type turns it off.
            for unhook in unhooks {
                if changed.get(unhook.connection) == Some(&Data::Bool(false)) {
                    changed.remove(unhook.connection);
                }
            }
            Some(changed)
        }
        Write::Connection(key) => {
            // The sound stores whether the connection is off.
            let on = value.as_ref().is_some_and(flag);
            Some(sound.with_value(key, Data::Bool(!on)))
        }
        Write::Part(part, name) => Some(sound.with_part_value(part, name, sound_value(value))),
        Write::ListItem(part, number, name) => {
            let list = part_list(sound, part)?;
            Some(sound.with_list_item(ListItem { list: &list, number }, name, sound_value(value)))
        }
        Write::ListItemEntry(entry) => {
            let list = part_list(sound, entry.part)?;
            let entry = ListItemEntry {
                item: ListItem { list: &list, number: entry.number },
                setting: entry.setting,
                place: entry.index,
            };
            Some(sound.with_list_item_entry(&entry, sound_value(value)))
        }
        Write::ListEntry(part, key, place) => {
            Some(sound.with_list_entry(PartEntry { part, key, place }, sound_value(value)))
        }
        Write::Item(EFFECTS, number, name)
            if starting_point(sound, number, name, value.as_ref()).is_some() =>
        {
            let sets = starting_point(sound, number, name, value.as_ref()).unwrap_or_default();
            Some(sound.with_item_values(EFFECTS, number, &sets))
        }
        Write::Item(list, number, name) => {
            let value = item_value(list, name, value);
            Some(sound.with_item_values(list, number, &[(name, sound_value(value))]))
        }
        Write::Setting(_) | Write::Engine | Write::GmSound => None,
    }
}

/// The label of one gauge of a setting of several, such as a drum voice's knob by its place; None for another setting.
fn knob_label(setting: &Setting, index: usize) -> Option<&'static str> {
    let Control::Gauges { labels, .. } = setting.control else {
        return None;
    };
    labels.get(index).copied()
}

/// A value written to an item's setting as the item holds it: an effect's Rate picked from its list comes as text, and
/// is held as its number.
fn item_value(list: &str, name: &str, value: Option<Data>) -> Option<Data> {
    match (name, value) {
        (RATE, Some(Data::Text(text))) if list == EFFECTS => {
            text.parse::<i128>().ok().map(Data::Whole)
        }
        (_, value) => value,
    }
}

impl InstrumentEditor {
    pub(super) fn edit_write(&self, app: &mut App, write: Write, edit: &Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let sound = Sound::of(instrument);
        let gm_sound_chosen = match edit {
            Edit::Choice(chosen) if write == Write::GmSound => Some(chosen),
            _ => None,
        };
        if let Some(chosen) = gm_sound_chosen {
            self.choose_gm_sound(app, chosen);
            return;
        }
        if write == Write::Setting(InstrumentField::Device) {
            self.choose_device(app, edit.clone());
            return;
        }
        if let Some(read) = find_cc_change(write, edit, &sound) {
            let control = read.control.clamp(0, MAX_CC_NUMBER);
            let value = Data::text(&format!("{CONTROL_PREFIX}{control}"));
            let changed = sound.with_item_values(MATRIX, read.number, &[(read.name, value)]);
            self.target().write_sound(app, Some(changed));
            return;
        }
        let gm_sound = instrument.gm_sound().unwrap_or(0);
        let Some(value) = value_to_write(edit.clone(), write, gm_sound) else {
            return;
        };
        self.write_value(app, &sound, FieldWrite { write, value });
    }

    fn write_setting(&self, app: &mut App, setting: InstrumentField, value: Option<Data>) {
        self.target().write(app, setting, value);
    }

    fn write_value(&self, app: &mut App, sound: &Sound, written: FieldWrite) {
        let FieldWrite { write, value } = written;
        match write {
            Write::Setting(InstrumentField::KeyswitchLead) => {
                let value = value.filter(|value| value.as_whole() != Some(0));
                self.write_setting(app, InstrumentField::KeyswitchLead, value);
            }
            Write::Setting(setting) => self.write_setting(app, setting, value),
            Write::GmSound => self.write_setting(app, InstrumentField::GmSound, value),
            Write::Engine => {
                let engine = value
                    .as_ref()
                    .and_then(Data::as_str)
                    .unwrap_or(InstrumentKind::MIDI)
                    .to_string();
                let device = self.instrument(app).and_then(Instrument::device);
                self.choose_engine(app, device, &engine);
            }
            // A choice that moves an effect to a starting point of its own sets several settings at once.
            Write::Item(EFFECTS, number, name)
                if starting_point(sound, number, name, value.as_ref()).is_some() =>
            {
                self.write_changed(app, change_sound(sound, write, value));
            }
            Write::Item(list, number, name) => {
                // An item whose type's object shows the setting stores it through the object's setter, which refuses
                // what it does not take.
                let place = VoicePlace::Item { list, number };
                let target = VoicePartRef { instrument: self.name.clone(), place };
                match target.row_key(&app.document, name) {
                    Some(key) => target.write(app, key, item_value(list, name, value)),
                    None => self.write_changed(app, change_sound(sound, write, value)),
                }
            }
            // A kit's voice stores its settings, and each of its knobs, through its object's setters.
            Write::ListItem(OSCILLATORS, number, name) if plays_a_kit(sound) => {
                let target = self.kit_voice(number);
                match target.row_key(&app.document, name) {
                    Some(key) => target.write(app, key, value),
                    None => self.write_changed(app, change_sound(sound, write, value)),
                }
            }
            Write::ListItemEntry(entry) if entry.part == OSCILLATORS && plays_a_kit(sound) => {
                let target = self.kit_voice(entry.number);
                let label = knob_label(entry.setting, entry.index);
                match label.and_then(|label| target.row_key_labeled(&app.document, label)) {
                    Some(key) => target.write(app, key, value),
                    None => self.write_changed(app, change_sound(sound, write, value)),
                }
            }
            _ => self.write_changed(app, change_sound(sound, write, value)),
        }
    }

    /// The voice of a number, from 1, of the kit this instrument plays.
    fn kit_voice(&self, number: usize) -> VoicePartRef {
        VoicePartRef { instrument: self.name.clone(), place: VoicePlace::KitVoice { number } }
    }

    /// Stores a changed sound, where a write changed it.
    fn write_changed(&self, app: &mut App, changed: Option<Data>) {
        if let Some(changed) = changed {
            self.target().write_sound(app, Some(changed));
        }
    }

    fn choose_gm_sound(&self, app: &mut App, chosen: &str) {
        let number = chosen.parse::<i128>().ok();
        let sound = number.filter(|sound| *sound > 0).map(Data::Whole);
        self.write_setting(app, InstrumentField::GmSound, sound);
    }

    /// Use the instrument of the first other track that has one of its own, unless a track uses this one.
    fn choose_other_track(&self, app: &mut App) {
        if let Some(user) = self.using_track(app) {
            app.refuse(&named(
                errors::ERR_INSTRUMENT_USED_BY_TRACK,
                &[(spec::NAME, user.as_str().into())],
            ));
            return;
        }
        let tracks = self.tracks_to_use(app);
        let Some(first) = tracks.first() else {
            app.refuse(errors::ERR_NO_OTHER_INSTRUMENT);
            return;
        };
        let first = first.clone();
        self.target().change(app, |instrument| {
            // The kind is one an instrument takes, and the track one of the song's.
            let _ = instrument.set_kind(Some(InstrumentKind::OTHER_TRACK.to_string()));
            let _ = instrument.set_track(Some(first));
        });
    }

    fn choose_engine(&self, app: &mut App, device: Option<String>, engine: &str) {
        if engine == InstrumentKind::OTHER_TRACK {
            self.choose_other_track(app);
            return;
        }
        let kind = match engine {
            OFF => Some(OFF.to_string()),
            llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH => {
                Some(TrackSetting::BUILT_IN.to_string())
            }
            _ => None,
        };
        let device = match engine {
            llamatron_model::objects::choices::constants::pages::FLUIDSYNTH => {
                Some(FLUIDSYNTH_DEVICE.to_string())
            }
            InstrumentKind::MIDI if device.as_deref() == Some(FLUIDSYNTH_DEVICE) => None,
            _ => device,
        };
        let kit = (engine == llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH
            && self.lacks_kit(app))
        .then(|| Data::map_of(vec![(SoundSetting::ENGINE, Data::text(KIT_ENGINE))]));
        let piano = (engine == llamatron_model::objects::choices::constants::pages::FLUIDSYNTH
            && self.lacks_gm_sound(app))
        .then_some(STARTING_GM_SOUND);
        self.target().change(app, |instrument| {
            // Each value is one the instrument's settings take: a kind, a device chosen, a kit, a General MIDI sound.
            let _ = instrument.set_kind(kind);
            let _ = instrument.set_device(device);
            if kit.is_some() {
                let _ = instrument.set_sound(kit);
            }
            if piano.is_some() {
                let _ = instrument.set_gm_sound(piano);
            }
        });
    }

    /// Whether the instrument is melodic and has no General MIDI sound, so that FluidSynth would play nothing for it.
    /// A drum instrument plays the drum channel and takes no sound.
    fn lacks_gm_sound(&self, app: &App) -> bool {
        self.instrument(app).is_some_and(|instrument| {
            let has_sound = instrument.gm_sound().is_some();
            !has_sound && self.role(app, instrument) != spec::PERCUSSION
        })
    }

    /// Whether the instrument is a kit track's and has no sound, so that the built-in engine would not be a kit.
    fn lacks_kit(&self, app: &App) -> bool {
        self.instrument(app).is_some_and(|instrument| {
            let has_sound = instrument.sound().is_some();
            !has_sound && self.track_kind(app, instrument) == TrackKind::Kit
        })
    }

    fn choose_device(&self, app: &mut App, edit: Edit) {
        let value = match edit {
            Edit::Choice(chosen) => chosen_name(&chosen),
            Edit::Clear => None,
            _ => return,
        };
        self.write_setting(app, InstrumentField::Device, value);
    }
}
