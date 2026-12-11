// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The questions that ask for an instrument's General MIDI sound and device.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::FLUIDSYNTH_DEVICE;
use llamatron_model::objects::instrument::{Instrument, DEVICE, GM_SOUND};
use llamatron_strings::messages;

use super::gm_sounds::sound_families;
use super::wiring::Write;
use crate::document::settings::sorted_names;
use crate::fields::pickers::name_or_above_question;
use crate::fields::question::Question;
use crate::playback::realtime::backend::device_port_names;
use crate::prelude::*;

pub(super) fn has_question(write: Write) -> bool {
    write == Write::GmSound || write == Write::Setting(DEVICE.id())
}

pub(super) fn question_for(instrument: Option<&Instrument>, write: Write) -> Question {
    match write {
        Write::GmSound => gm_sound_question(instrument),
        _ => device_question(instrument),
    }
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
    ports.retain(|port| port != FLUIDSYNTH_DEVICE);
    ports
}
