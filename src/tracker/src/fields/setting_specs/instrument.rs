// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of an instrument: its MIDI device, picked from this computer's ports, and its General MIDI
//! sound, picked from the sounds' families.

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::{Instrument, DEVICE, GM_SOUND};
use llamatron_model::objects::instrument_settings::MAX_GM_SOUND;
use llamatron_session::document::settings::sorted_names;
use llamatron_session::playback::realtime::backend::device_port_names;
use llamatron_strings::{messages, synths};

use crate::fields::field::{Clearing, Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::fields::pickers::name_or_above_question;
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{InstrumentRef, SettingsTarget};
use crate::pages::set::instrument::gm_sounds::{gm_sound_text, sound_families};
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<InstrumentRef>] = &[
    SettingSpec { build_with: Some(device_field), ..SettingSpec::hints(DEVICE.id()) },
    SettingSpec { build_with: Some(gm_sound_field), ..SettingSpec::hints(GM_SOUND.id()) },
];

/// The MIDI device it plays through, picked from this computer's ports.
fn device_field(app: &App, target: &InstrumentRef) -> Field {
    let device = target.instrument(app).and_then(|instrument| instrument.own(&DEVICE));
    let shown = device.as_deref().unwrap_or(marks::MSG_NONE_SHOWN);
    let asker = target.clone();
    Field::picker(synths::MSG_DEVICE_LABEL, shown)
        .with_clear(Clearing::Clear)
        .with_question(move |app| device_question(asker.instrument(app)))
}

/// The General MIDI sound FluidSynth plays it with, picked from the sounds' families or stepped through them.
fn gm_sound_field(app: &App, target: &InstrumentRef) -> Field {
    let sound = target.instrument(app).and_then(|instrument| instrument.own(&GM_SOUND));
    let shown = sound.map_or(marks::MSG_NONE_SHOWN.to_string(), gm_sound_text);
    let field =
        Field::stepped_picker(synths::MSG_GM_SOUND_LABEL, &shown).with_clear(Clearing::Clear);
    let writer = target.clone();
    let asker = target.clone();
    with_edit_handlers(
        field,
        Rc::new(move |app: &mut App, edit: &Edit| write_gm_sound(app, &writer, edit)),
    )
    .with_question(move |app| gm_sound_question(asker.instrument(app)))
}

/// Stores the sound an edit chooses: a sound picked, the one a step away, or none, which a pick of none or Bksp gives.
fn write_gm_sound(app: &mut App, target: &InstrumentRef, edit: &Edit) {
    let sound = target.instrument(app).and_then(|instrument| instrument.own(&GM_SOUND));
    let chosen = match edit {
        Edit::Choice(chosen) => chosen.parse::<i64>().unwrap_or_default(),
        Edit::Adjust(offset) => (sound.unwrap_or_default() + offset).min(MAX_GM_SOUND),
        Edit::Clear => 0,
        _ => return,
    };
    target.write(app, GM_SOUND.id(), (chosen > 0).then(|| Data::whole(chosen)));
}

fn gm_sound_question(instrument: Option<&Instrument>) -> Question {
    let written = instrument.and_then(|instrument| instrument.own(&GM_SOUND));
    let current = written.map_or(0, |whole| whole as usize);
    let top = vec![(marks::MSG_NONE_SHOWN.to_string(), 0)];
    Question::Sound {
        title: messages::MSG_GM_SOUND_TITLE.to_string(),
        top,
        groups: sound_families(),
        current,
    }
}

fn device_question(instrument: Option<&Instrument>) -> Question {
    let written = instrument.and_then(|instrument| instrument.own(&DEVICE));
    let device = written.as_deref();
    let devices = sorted_names(&device_ports(device));
    name_or_above_question(messages::MSG_DEVICE_TITLE, marks::MSG_NONE_SHOWN, devices, device)
}

/// Includes the instrument's own device even if it is not connected.
fn device_ports(device: Option<&str>) -> Vec<String> {
    let mut ports = device_port_names();
    if let Some(device) = device {
        if !ports.iter().any(|port| port == device) {
            ports.push(device.to_string());
        }
    }
    ports
}
