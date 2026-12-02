// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What ENTER asks for on the Instrument page's fields that ask through a picker or a prompt of their own: the General
//! MIDI sound, the Device and a part's arpeggio. Each is described from the instrument as it stands when ENTER is
//! pressed, and the answer comes back to the field's change handler.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::file_format::{InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_model::schema::tables::limits::MAX_ARPEGGIO_STEPS;
use llamatron_names::{fill, spec};
use llamatron_strings::{marks, messages, named, synths};

use super::gm_sounds::sound_families;
use super::wiring::Write;
use crate::document::settings::sorted_names;
use crate::fields::pickers::name_or_above_question;
use crate::fields::question::Question;
use crate::playback::instrument_sound::Sound;
use crate::playback::realtime::backend::device_port_names;

/// Whether ENTER on a field writing this asks with a picker or a prompt of the page's own.
pub(super) fn asks_for(write: Write) -> bool {
    matches!(
        write,
        Write::GmSound | Write::Setting(InstrumentSetting::DEVICE) | Write::Part(_, spec::ARPEGGIO)
    )
}

/// What ENTER asks for on a field writing this, for the instrument as it stands, or a new one where it has gone.
pub(super) fn asked(instrument: Option<&Instrument>, write: Write) -> Question {
    match write {
        Write::GmSound => gm_sound_question(instrument),
        Write::Part(part, _) => arpeggio_question(instrument, part),
        _ => device_question(instrument),
    }
}

/// The picker of a sound from General MIDI's families, or none, opening on the instrument's.
fn gm_sound_question(instrument: Option<&Instrument>) -> Question {
    let written =
        instrument.and_then(|instrument| instrument.get_written(InstrumentSetting::GM_SOUND));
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

/// The prompt for a part's arpeggio, its semitones apart by spaces.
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

/// A part's arpeggio as typed: each step's semitones as a number.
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

/// The picker of a port of this computer, or no device, opening on the instrument's.
fn device_question(instrument: Option<&Instrument>) -> Question {
    let written =
        instrument.and_then(|instrument| instrument.get_written(InstrumentSetting::DEVICE));
    let device = written.and_then(Data::as_str);
    let devices = sorted_names(&device_ports(device));
    name_or_above_question(
        messages::MSG_DEVICE_TITLE,
        marks::MSG_NONE_SHOWN,
        devices,
        device,
    )
}

/// The ports this computer has now, and the instrument's own device among them even when it has gone, so that it can
/// be seen and kept. FluidSynth is an engine of its own on the Engine tab, so it is no device to choose here.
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
