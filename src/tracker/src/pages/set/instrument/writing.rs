// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a field of the instrument page changes.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_ARPEGGIO_STEPS, MAX_GM_SOUND, MAX_INTERVAL};
use llamatron_names::file_format::{
    InstrumentKind, InstrumentRole, InstrumentSetting, Section, TrackSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::{fill, page_names, spec};
use llamatron_strings::{errors, messages, named};

use super::effects::starting_point;
use super::matrix::sources::{control_number, CONTROL_PREFIX, DEFAULT_CC};
use super::values::{flag, part_list, text};
use super::wiring::Write;
use super::InstrumentEditor;
use crate::dialogs::{Answer, ConfirmDialog, OpensOn};
use crate::document::uses::tracks_naming;
use crate::fields::field::Edit;
use crate::fields::pickers::chosen_name;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::playback::instrument_sound::Sound;
use crate::tables::sounds::{described, ENGINES_OF_ROLE};
use crate::widgets::panels::dialog::TitleKind;

struct FieldWrite {
    write: Write,
    value: Option<Data>,
}

struct PartEdit {
    part: &'static str,
    edit: Edit,
}

struct CcChange {
    number: usize,
    name: &'static str,
    control: i64,
}

fn find_cc_change(write: Write, edit: &Edit, sound: &Sound) -> Option<CcChange> {
    let (number, name, control) = match (write, edit) {
        (
            Write::Item(spec::MATRIX, number, name @ (spec::SOURCE | spec::VIA)),
            Edit::Choice(chosen),
        ) if chosen == page_names::MIDI_CC => {
            let read = text(&sound.matrix_setting(number, name));
            (number, name, control_number(&read).unwrap_or(DEFAULT_CC))
        }
        (Write::Item(spec::MATRIX, number, spec::SOURCE_CC), Edit::Number(control)) => {
            (number, spec::SOURCE, *control)
        }
        (Write::Item(spec::MATRIX, number, spec::VIA_CC), Edit::Number(control)) => {
            (number, spec::VIA, *control)
        }
        (Write::Item(spec::MATRIX, number, spec::SOURCE_CC), Edit::Clear) => {
            (number, spec::SOURCE, DEFAULT_CC)
        }
        (Write::Item(spec::MATRIX, number, spec::VIA_CC), Edit::Clear) => {
            (number, spec::VIA, DEFAULT_CC)
        }
        _ => return None,
    };
    Some(CcChange {
        number,
        name,
        control,
    })
}

fn value_to_write(edit: Edit, write: Write, gm_sound: i64) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::whole(number))),
        Edit::Toggle(on) => Some(Some(Data::Bool(on))),
        Edit::Choice(chosen) => Some(Some(Data::text(&chosen))),
        Edit::Clear => Some(None),
        Edit::Adjust(offset) if write == Write::GmSound => {
            let sound = gm_sound + offset;
            Some((sound > 0).then_some(Data::whole(sound.min(MAX_GM_SOUND))))
        }
        _ => None,
    }
}

fn change_sound(sound: &Sound, write: Write, value: Option<Data>) -> Option<Data> {
    let sound_value = |value: Option<Data>| value.unwrap_or(Data::Null);
    match write {
        Write::Sound(name) => Some(sound.with_value(name, sound_value(value))),
        Write::PartType(part) => {
            let kind = value
                .as_ref()
                .and_then(Data::as_str)
                .unwrap_or("")
                .to_string();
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
            Some(sound.with_list_item(&list, number, name, sound_value(value)))
        }
        Write::ListEntry(part, key, place) => {
            Some(sound.with_list_entry(part, key, place, sound_value(value)))
        }
        Write::Item(spec::EFFECTS, number, name)
            if starting_point(sound, number, name, value.as_ref()).is_some() =>
        {
            let sets = starting_point(sound, number, name, value.as_ref()).unwrap_or_default();
            Some(sound.with_item_values(spec::EFFECTS, number, &sets))
        }
        Write::Item(list, number, name) => {
            let value = match (name, value) {
                (spec::RATE, Some(Data::Text(text))) if list == spec::EFFECTS => {
                    text.parse::<i128>().ok().map(Data::Whole)
                }
                (_, value) => value,
            };
            Some(sound.with_item(list, number, name, sound_value(value)))
        }
        Write::Setting(_) | Write::Engine | Write::Percussion | Write::GmSound => None,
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
        if write == Write::Setting(InstrumentSetting::DEVICE) {
            self.choose_device(app, edit.clone());
            return;
        }
        if let Write::Part(part, spec::ARPEGGIO) = write {
            let part_edit = PartEdit {
                part,
                edit: edit.clone(),
            };
            self.edit_arpeggio(app, &sound, part_edit);
            return;
        }
        if let Some(read) = find_cc_change(write, edit, &sound) {
            let control = read.control.clamp(0, MAX_CC_NUMBER);
            let value = Data::text(&format!("{CONTROL_PREFIX}{control}"));
            let changed = sound.with_item(spec::MATRIX, read.number, read.name, value);
            self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
            return;
        }
        let gm_sound = instrument
            .stored_value(InstrumentSetting::GM_SOUND)
            .and_then(Data::as_i64)
            .unwrap_or(0);
        let Some(value) = value_to_write(edit.clone(), write, gm_sound) else {
            return;
        };
        self.write_value(app, &sound, FieldWrite { write, value });
    }

    fn write_setting(&self, app: &mut App, setting: &str, value: Option<Data>) {
        self.target().write(app, setting, value);
    }

    fn write_value(&self, app: &mut App, sound: &Sound, written: FieldWrite) {
        let FieldWrite { write, value } = written;
        match write {
            Write::Setting(setting) if setting == InstrumentSetting::KEYSWITCH_LEAD => {
                let value = value.filter(|value| value.as_whole() != Some(0));
                self.write_setting(app, setting, value);
            }
            Write::Setting(setting) => self.write_setting(app, setting, value),
            Write::GmSound => self.write_setting(app, InstrumentSetting::GM_SOUND, value),
            Write::Engine => {
                let engine = value
                    .as_ref()
                    .and_then(Data::as_str)
                    .unwrap_or(InstrumentKind::MIDI)
                    .to_string();
                let device = self
                    .instrument(app)
                    .and_then(|instrument| instrument.stored_value(InstrumentSetting::DEVICE))
                    .and_then(Data::as_str)
                    .map(str::to_string);
                self.choose_engine(app, device, &engine);
            }
            Write::Percussion => {
                let on = value.as_ref().is_some_and(|value| value.is_true());
                self.change_percussion(app, sound, on);
            }
            _ => {
                if let Some(changed) = change_sound(sound, write, value) {
                    self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
                }
            }
        }
    }

    fn choose_gm_sound(&self, app: &mut App, chosen: &str) {
        let number = chosen.parse::<i128>().ok();
        let sound = number.filter(|sound| *sound > 0).map(Data::Whole);
        self.write_setting(app, InstrumentSetting::GM_SOUND, sound);
    }

    fn edit_arpeggio(&self, app: &mut App, sound: &Sound, part_edit: PartEdit) {
        let PartEdit { part, edit } = part_edit;
        let steps = match edit {
            Edit::Clear => Vec::new(),
            Edit::Text(text) => {
                let Some(steps) = parse_arpeggio(&text) else {
                    app.refuse(&bad_arpeggio_text(&text));
                    return;
                };
                steps
            }
            _ => return,
        };
        let value = Data::List(steps.into_iter().map(Data::whole).collect());
        let changed = sound.with_part_value(part, spec::ARPEGGIO, value);
        self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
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
        let written = vec![
            (
                InstrumentSetting::KIND,
                Some(Data::text(InstrumentKind::OTHER_TRACK)),
            ),
            (InstrumentSetting::TRACK, Some(Data::text(first))),
        ];
        self.target().write_all(app, written);
    }

    fn choose_engine(&self, app: &mut App, device: Option<String>, engine: &str) {
        if engine == InstrumentKind::OTHER_TRACK {
            self.choose_other_track(app);
            return;
        }
        let kind = match engine {
            spec::OFF => Some(Data::text(spec::OFF)),
            page_names::BUILT_IN_SYNTH => Some(Data::text(TrackSetting::BUILT_IN)),
            _ => None,
        };
        let device = match engine {
            page_names::FLUIDSYNTH => Some(Data::text(FLUIDSYNTH_DEVICE)),
            InstrumentKind::MIDI if device.as_deref() == Some(FLUIDSYNTH_DEVICE) => None,
            _ => device.map(|device| Data::text(&device)),
        };
        let written = vec![
            (InstrumentSetting::KIND, kind),
            (InstrumentSetting::DEVICE, device),
        ];
        self.target().write_all(app, written);
    }

    /// Make the instrument percussion or not. It is refused while a track plays the instrument, because the track's
    /// drums or notes depend on it. Otherwise a dialog asks first, opening on NO, because the new role's first engine
    /// replaces the built-in synth's settings.
    fn change_percussion(&self, app: &mut App, sound: &Sound, on: bool) {
        let uses = tracks_naming(app.document.setlist(), Section::INSTRUMENTS, &self.name);
        if let Some((song, track)) = uses.first() {
            let words = [
                (spec::NAME, self.name.as_str().into()),
                (spec::TRACK, track.as_str().into()),
                (spec::SONG, song.as_str().into()),
            ];
            app.refuse(&named(errors::ERR_PERCUSSION_IN_USE, &words));
            return;
        }
        let role = if on {
            spec::PERCUSSION
        } else {
            InstrumentRole::NORMAL
        };
        let first_engine = ENGINES_OF_ROLE
            .iter()
            .find(|(found, _)| *found == role)
            .and_then(|(_, engines)| engines.first())
            .copied()
            .unwrap_or("");
        let replaced = sound.with_engine(first_engine);
        let target = self.target();
        let title = named(
            messages::MSG_CHANGE_PERCUSSION_TITLE,
            &[(fill::NAME, self.name.as_str().into())],
        );
        let lines = vec![messages::MSG_PERCUSSION_REPLACES_SYNTH.to_string()];
        let dialog = ConfirmDialog::new(&title, lines, OpensOn::No, TitleKind::Delete).then(
            Box::new(move |app: &mut App, _: &Answer| {
                let written = vec![
                    (InstrumentSetting::ROLE, Some(Data::text(role))),
                    (InstrumentSetting::SOUND, Some(replaced.clone())),
                ];
                target.write_all(app, written);
            }),
        );
        app.show_dialog(Box::new(dialog));
    }

    fn choose_device(&self, app: &mut App, edit: Edit) {
        let value = match edit {
            Edit::Choice(chosen) => chosen_name(&chosen),
            Edit::Clear => None,
            _ => return,
        };
        self.write_setting(app, InstrumentSetting::DEVICE, value);
    }
}

fn parse_arpeggio(text: &str) -> Option<Vec<i64>> {
    let words = text.split_whitespace();
    let steps: Vec<i64> = words.map(|word| word.parse().ok()).collect::<Option<_>>()?;
    let is_short_enough = steps.len() as i64 <= MAX_ARPEGGIO_STEPS;
    let are_in_range = steps.iter().all(|step| step.abs() <= MAX_INTERVAL);
    (is_short_enough && are_in_range).then_some(steps)
}

fn bad_arpeggio_text(text: &str) -> String {
    let words = [
        (spec::MOST, MAX_ARPEGGIO_STEPS.into()),
        (spec::HIGHEST, MAX_INTERVAL.into()),
        (spec::VALUE, text.into()),
    ];
    named(errors::ERR_BAD_ARPEGGIO, &words)
}
