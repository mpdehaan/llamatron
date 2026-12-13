// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of an instrument: its MIDI device, picked from this computer's ports.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::{Instrument, DEVICE};
use llamatron_session::document::addresses::InstrumentRef;
use llamatron_session::document::settings::sorted_names;
use llamatron_session::playback::realtime::backend::device_port_names;
use llamatron_strings::{messages, synths};

use crate::fields::field::{Clearing, Field};
use crate::fields::pickers::name_or_above_question;
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<InstrumentRef>] =
    &[SettingSpec { build_with: Some(device_field), ..SettingSpec::hints(DEVICE.id()) }];

/// The MIDI device it plays through, picked from this computer's ports.
fn device_field(app: &App, target: &InstrumentRef) -> Field {
    let device =
        target.instrument(&app.session.document).and_then(|instrument| instrument.own(&DEVICE));
    let shown = device.as_deref().unwrap_or(marks::MSG_NONE_SHOWN);
    let asker = target.clone();
    Field::picker(synths::MSG_DEVICE_LABEL, shown)
        .with_clear(Clearing::Clear)
        .with_question(move |app| device_question(asker.instrument(&app.session.document)))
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
