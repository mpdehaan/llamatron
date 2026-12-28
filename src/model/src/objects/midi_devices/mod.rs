// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's MIDI devices: the hardware synths a person set up, which every set names by the names they were given,
//! and the list of them as its file saves it.

pub(crate) mod changes;
pub mod operations;
pub mod settings;

use std::borrow::Cow;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::constants::units::PAIR;
use llamatron_strings::{fill, midi_devices, named};

use self::settings::{
    midi_device_layout, InputWidth, AUDIO_INPUT, FIRST_CHANNEL, FIRST_INPUT, INPUTS, MIDI_DEVICE,
    NAME,
};
use crate::file::constants::file_format::MidiDeviceWords;
use crate::file::data::loading::load;
use crate::file::writing::dump_list;
use crate::objects::computer_devices::ConnectedSoundDevice;
use crate::objects::naming::{check_name, same_name};
use crate::objects::setlist::SongFileError;

/// A hardware synth a person set up: its settings.
#[derive(Clone, Debug, PartialEq)]
pub struct MidiDevice {
    settings: Settings,
}

impl MidiDevice {
    /// A device of a name, played on the first channel of a MIDI output port, with no audio input.
    pub fn new(name: &str, midi_device: &str) -> MidiDevice {
        let mut device = MidiDevice::blank(Some(name.to_string()));
        device.put(&MIDI_DEVICE, Some(midi_device.to_string()));
        device
    }

    /// A device with nothing set but its name, where it is given one.
    fn blank(name: Option<String>) -> MidiDevice {
        let mut device = MidiDevice::of(Settings::default());
        device.put(&NAME, name);
        device
    }

    /// The device with no name.
    pub(crate) fn without_name(mut self) -> MidiDevice {
        self.unset(&NAME);
        self
    }

    /// Whether it has a name, which it is saved under.
    pub(crate) fn has_name(&self) -> bool {
        self.own(&NAME).is_some_and(|name| !name.is_empty())
    }

    fn from_data(data: &Data) -> Result<MidiDevice, SongFileError> {
        if !matches!(data, Data::Map(_)) {
            let refusal = named(midi_devices::ERR_NOT_A_DEVICE, &[(fill::DATA, data.into())]);
            return Err(SongFileError::plain(refusal));
        }
        Ok(MidiDevice::of(MidiDevice::settings_layout().settings_of(data)))
    }

    fn to_data(&self) -> Data {
        Data::Map(MidiDevice::settings_layout().written(&self.settings))
    }

    /// Whether its sound comes back into llamatron, through an audio input.
    pub fn has_audio_input(&self) -> bool {
        self.own(&AUDIO_INPUT).is_some()
    }

    /// The interface its audio input is on, among those connected; none where it has no audio input, or the interface is
    /// not connected.
    pub fn interface_among<'a>(
        &self,
        connected: &'a [ConnectedSoundDevice],
    ) -> Option<&'a ConnectedSoundDevice> {
        ConnectedSoundDevice::of_name(&self.own(&AUDIO_INPUT)?, connected)
    }

    /// Whether an interface with so many inputs has those that it plays into.
    pub fn fits_inputs(&self, channels: usize) -> bool {
        let last = self.get(&FIRST_INPUT) - FIRST_CHANNEL + self.get(&INPUTS).channels() as i64;
        last <= channels as i64
    }

    /// The numbers of the interface's inputs that it plays into, counted from 1; none where it has no audio input.
    pub fn input_numbers(&self) -> Vec<i64> {
        let first = self.get(&FIRST_INPUT);
        let numbers = (first..).take(self.get(&INPUTS).channels());
        numbers.filter(|_| self.has_audio_input()).collect()
    }

    /// Chooses the interface it is plugged into, by its name, or none; another interface starts at its first input.
    fn choose_audio_input(&mut self, interface: Option<String>) -> Result<(), ValueError> {
        if interface != self.own(&AUDIO_INPUT) {
            self.unset(&FIRST_INPUT);
        }
        self.set(&AUDIO_INPUT, interface)
    }

    /// Chooses whether it plays into one input or two, the two being the pair that its input is in.
    fn choose_inputs(&mut self, width: Option<InputWidth>) -> Result<(), ValueError> {
        self.set(&INPUTS, width)?;
        if self.get(&INPUTS) == InputWidth::Stereo {
            let past_first = self.get(&FIRST_INPUT) - FIRST_CHANNEL;
            self.set(&FIRST_INPUT, Some(past_first / PAIR as i64 * PAIR as i64 + FIRST_CHANNEL))?;
        }
        Ok(())
    }
}

impl HasSettings for MidiDevice {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for MidiDevice {
    fn of(settings: Settings) -> MidiDevice {
        MidiDevice { settings }
    }

    fn layout() -> ObjectLayout<MidiDevice> {
        midi_device_layout()
    }
}

/// The computer's MIDI devices, in the order they were added, no two of one name; or, where their file could not be read,
/// none, and why they cannot be changed, so that the file stays as it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MidiDevices {
    devices: Vec<MidiDevice>,
    refusal: Option<String>,
}

impl MidiDevices {
    /// The devices that a file's text lists; refused where the text is not a list of devices, each with a name of its own.
    pub fn read_text(text: &str) -> Result<MidiDevices, SongFileError> {
        MidiDevices::from_data(&load(text)?)
    }

    /// The devices that some data lists; an empty file lists none.
    fn from_data(data: &Data) -> Result<MidiDevices, SongFileError> {
        if data.is_null() {
            return Ok(MidiDevices::default());
        }
        let listed = data.get(MidiDeviceWords::DEVICES).and_then(Data::as_list);
        let listed = listed
            .ok_or_else(|| SongFileError::plain(midi_devices::ERR_NOT_DEVICES.to_string()))?;
        let mut devices = MidiDevices::default();
        for each in listed {
            let device = MidiDevice::from_data(each)?;
            let refused = |refusal: Refused| SongFileError::plain(refusal.lines.concat());
            check_name(&device.get(&NAME), &devices.names()).map_err(refused)?;
            devices.devices.push(device);
        }
        Ok(devices)
    }

    /// No devices, and none that can be changed, since their file could not be read, for a reason.
    pub fn unreadable(path: &str, problem: &str) -> MidiDevices {
        let fills = [(fill::PATH, path.into()), (fill::PROBLEM, problem.into())];
        let refusal = Some(named(midi_devices::ERR_DEVICES_NOT_READ, &fills));
        MidiDevices { devices: Vec::new(), refusal }
    }

    /// The text of their file.
    pub fn to_text(&self) -> String {
        let devices = self.devices.iter().map(MidiDevice::to_data).collect();
        dump_list(MidiDeviceWords::DEVICES, &Data::List(devices))
    }

    /// Why the devices cannot be changed: their file could not be read; none where they can.
    pub fn refusal(&self) -> Option<&str> {
        self.refusal.as_deref()
    }

    /// A device by its name.
    pub fn device(&self, name: &str) -> Option<&MidiDevice> {
        self.devices.iter().find(|device| device.get(&NAME) == name)
    }

    /// A device by its name, or one with nothing else set where there is none of that name or no name is given.
    pub(crate) fn device_or_blank(&self, name: Option<String>) -> Cow<'_, MidiDevice> {
        let saved = name.as_deref().and_then(|name| self.device(name));
        saved.map_or_else(|| Cow::Owned(MidiDevice::blank(name)), Cow::Borrowed)
    }

    pub fn devices(&self) -> &[MidiDevice] {
        &self.devices
    }

    pub fn names(&self) -> Vec<String> {
        self.devices.iter().map(|device| device.get(&NAME)).collect()
    }

    /// Saves a device as it was edited: in the place of the one it replaces, by that one's name, else last. Refused, and
    /// nothing changed, where its name is empty, too long or another device's, and where the devices cannot be changed.
    pub fn save(&mut self, replaced: Option<&str>, device: MidiDevice) -> Result<(), Refused> {
        self.check_changeable()?;
        let is_other = |name: &String| !replaced.is_some_and(|replaced| same_name(replaced, name));
        let taken: Vec<String> = self.names().into_iter().filter(is_other).collect();
        check_name(&device.get(&NAME), &taken)?;
        let place = self.devices.iter().position(|each| Some(each.get(&NAME).as_str()) == replaced);
        match place {
            Some(place) => self.devices[place] = device,
            None => self.devices.push(device),
        }
        Ok(())
    }

    /// Takes a device out, by its name; refused where the devices cannot be changed.
    pub fn delete(&mut self, name: &str) -> Result<(), Refused> {
        self.check_changeable()?;
        self.devices.retain(|device| device.get(&NAME) != name);
        Ok(())
    }

    fn check_changeable(&self) -> Result<(), Refused> {
        self.refusal.as_ref().map_or(Ok(()), |refusal| Err(Refused::said(refusal.clone())))
    }
}

#[cfg(test)]
mod tests;
