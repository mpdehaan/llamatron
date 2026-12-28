// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The devices of the computer that a field can name: how they are listed, which one a saved name means, and the choices
//! and the text of such a field.

use std::sync::OnceLock;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::constants::units::PAIR;
use llamatron_strings::{fill, labels, named};

/// The first pair of a sound device's channels, its channels 1 and 2, and the highest that can be chosen, counted from 1.
pub(crate) const FIRST_PAIR: i64 = 1;
pub(crate) const HIGHEST_PAIR: i64 = 128;

/// The computer's sound outputs, its sound inputs, its MIDI inputs and its MIDI outputs. None is listed until the
/// program's start gives each its lister, as in every test, so that no page depends on the computer.
pub static AUDIO_OUTPUTS: ComputerDevices<ConnectedSoundDevice> = ComputerDevices::new();
pub static AUDIO_INPUTS: ComputerDevices<ConnectedSoundDevice> = ComputerDevices::new();
pub static MIDI_INPUTS: ComputerDevices<String> = ComputerDevices::new();
pub static MIDI_OUTPUTS: ComputerDevices<String> = ComputerDevices::new();

/// The computer's devices of a kind, as what lists them gives them.
pub struct ComputerDevices<T: 'static> {
    lister: OnceLock<fn() -> Vec<T>>,
}

impl<T> ComputerDevices<T> {
    const fn new() -> ComputerDevices<T> {
        ComputerDevices { lister: OnceLock::new() }
    }

    /// List them with `lister` from now on, wherever a field offers them; the first given is used.
    pub fn list_with(&self, lister: fn() -> Vec<T>) {
        let _ = self.lister.set(lister);
    }

    /// Those connected now.
    pub(crate) fn connected(&self) -> Vec<T> {
        self.lister.get().map_or_else(Vec::new, |lister| lister())
    }
}

/// A sound device of the computer: the system's id of it; the name it is shown and chosen by, which has its number where
/// others share its own name; its own name; how many outputs, or inputs, it has; and whether it is the computer's
/// default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectedSoundDevice {
    pub id: String,
    pub name: String,
    pub own_name: String,
    pub channels: usize,
    pub is_default: bool,
}

impl ConnectedSoundDevice {
    /// The device that a saved name means among those connected: the first whose own name it is, else the one shown by
    /// that name, such as the second of two; none where it is not connected.
    pub fn of_name<'a>(
        name: &str,
        connected: &'a [ConnectedSoundDevice],
    ) -> Option<&'a ConnectedSoundDevice> {
        let own_named = connected.iter().find(|device| device.own_name == name);
        own_named.or_else(|| connected.iter().find(|device| device.name == name))
    }

    /// How many pairs of channels it has; a device with one channel has one pair, whose left it plays.
    pub(crate) fn pairs(&self) -> i64 {
        i64::try_from(self.channels / PAIR).unwrap_or(HIGHEST_PAIR).clamp(FIRST_PAIR, HIGHEST_PAIR)
    }

    /// Whether it has a pair of channels, counted from 1.
    pub fn has_pair(&self, pair: i64) -> bool {
        (FIRST_PAIR..=self.pairs()).contains(&pair)
    }
}

/// A pair of a sound device's channels as a page names it, by its number from 1, such as "3 & 4".
pub(crate) fn pair_label(pair: i64) -> String {
    channel_pair_label(pair * PAIR as i64 - 1)
}

/// Two channels of a sound device side by side as a page names them, by the number of the first, such as "3 & 4".
pub(crate) fn channel_pair_label(first: i64) -> String {
    let fills = [(fill::FIRST, first.into()), (fill::OTHER, (first + 1).into())];
    named(labels::MSG_OUTPUT_PAIR, &fills)
}

/// The choices of a field that names a sound device: none, under its label, then each device by name, ignoring case. The
/// device chosen has the name it was chosen by as its value, so that the picker opens on it.
pub(crate) fn sound_device_choices(
    none_label: &str,
    mut connected: Vec<ConnectedSoundDevice>,
    chosen: Option<&str>,
) -> Vec<LabeledChoice> {
    let chosen_id = chosen
        .and_then(|name| ConnectedSoundDevice::of_name(name, &connected))
        .map(|device| device.id.clone());
    connected.sort_by_key(|device| device.name.to_lowercase());
    let devices = connected.into_iter().map(|device| {
        let chosen_by = chosen.filter(|_| chosen_id.as_ref() == Some(&device.id));
        LabeledChoice::word(chosen_by.unwrap_or(&device.name), device.name.clone())
    });
    std::iter::once(none_choice(none_label)).chain(devices).collect()
}

/// The value of a field that names a sound device: the name the device is shown by; "(not connected)" for one the
/// computer lacks; the label of none left out.
pub(crate) fn shown_sound_device(
    none_label: &str,
    connected: &[ConnectedSoundDevice],
    chosen: Option<&str>,
) -> String {
    let Some(chosen) = chosen else { return none_label.to_string() };
    let device = ConnectedSoundDevice::of_name(chosen, connected);
    device.map_or(labels::MSG_NOT_CONNECTED, |device| &device.name).to_string()
}

/// The choices of a field that names a MIDI port: none, under its label where the field can be left out, then each port.
pub(crate) fn port_choices(none_label: Option<&str>, connected: Vec<String>) -> Vec<LabeledChoice> {
    let ports =
        connected.into_iter().map(|name| LabeledChoice::of(PlainValue::Text(name.clone()), name));
    none_label.map(none_choice).into_iter().chain(ports).collect()
}

/// The value of a field that names a MIDI port: the port's name; "(not connected)" for one the computer lacks; the label
/// of none left out.
pub(crate) fn shown_port(none_label: &str, connected: &[String], chosen: Option<String>) -> String {
    match chosen {
        None => none_label.to_string(),
        Some(name) if !connected.contains(&name) => labels::MSG_NOT_CONNECTED.to_string(),
        Some(name) => name,
    }
}

/// The choice that leaves a device's field out, by its label.
fn none_choice(label: &str) -> LabeledChoice {
    LabeledChoice::of(PlainValue::Nothing, label.to_string())
}
