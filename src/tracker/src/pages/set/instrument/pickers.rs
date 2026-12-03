// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions that ask for an instrument's General MIDI sound, device and arpeggio.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::limits::MAX_ARPEGGIO_STEPS;
use llamatron_names::file_format::{InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_names::{fill, spec};
use llamatron_strings::{marks, messages, named, synths};

use super::gm_sounds::sound_families;
use super::wiring::Write;
use crate::document::settings::sorted_names;
use crate::fields::pickers::name_or_above_question;
use crate::fields::question::Question;
use crate::playback::instrument_sound::Sound;
use crate::playback::realtime::backend::device_port_names;

pub(super) fn has_question(write: Write) -> bool {
    matches!(
        write,
        Write::GmSound | Write::Setting(InstrumentSetting::DEVICE) | Write::Part(_, spec::ARPEGGIO)
    )
}

pub(super) fn question_for(instrument: Option<&Instrument>, write: Write) -> Question {
    match write {
        Write::GmSound => gm_sound_question(instrument),
        Write::Part(part, _) => arpeggio_question(instrument, part),
        _ => device_question(instrument),
    }
}

fn gm_sound_question(instrument: Option<&Instrument>) -> Question {
    let written =
        instrument.and_then(|instrument| instrument.stored_value(InstrumentSetting::GM_SOUND));
    let current = written
        .and_then(Data::as_whole)
        .map_or(0, |whole| whole as usize);
    let top = vec![(marks::MSG_NONE_SHOWN.to_string(), 0)];
    Question::Sound {
        title: messages::MSG_GM_SOUND_TITLE.to_string(),
        top,
        groups: sound_families(),
        current,
    }
}

fn arpeggio_question(instrument: Option<&Instrument>, part: &'static str) -> Question {
    let typed = instrument.map_or(Vec::new(), |instrument| {
        arpeggio_steps(&Sound::of(instrument), part)
    });
    Question::Text {
        title: named(
            messages::MSG_ARPEGGIO_PROMPT,
            &[(fill::MOST, MAX_ARPEGGIO_STEPS.into())],
        ),
        value: typed.join(synths::MSG_ARPEGGIO_SEPARATOR),
    }
}

fn arpeggio_steps(sound: &Sound, part: &'static str) -> Vec<String> {
    let steps = sound.part_value(part, spec::ARPEGGIO);
    let Some(steps) = steps.as_list() else {
        return Vec::new();
    };
    steps
        .iter()
        .map(|step| step.as_i64().unwrap_or(0).to_string())
        .collect()
}

fn device_question(instrument: Option<&Instrument>) -> Question {
    let written =
        instrument.and_then(|instrument| instrument.stored_value(InstrumentSetting::DEVICE));
    let device = written.and_then(Data::as_str);
    let devices = sorted_names(&device_ports(device));
    name_or_above_question(
        messages::MSG_DEVICE_TITLE,
        marks::MSG_NONE_SHOWN,
        devices,
        device,
    )
}

/// Includes the instrument's own device even if it is not connected.
fn device_ports(device: Option<&str>) -> Vec<String> {
    let mut ports = device_port_names();
    if let Some(device) = device {
        if !ports.iter().any(|port| port == device) {
            ports.push(device.to_string());
        }
    }
    ports.retain(|port| port != FLUIDSYNTH_DEVICE);
    ports
}
