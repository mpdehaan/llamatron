// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a track changed of the MIDI device it plays through: the settings that differ from the device's saved ones,
//! which the set saves with the track.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::kind::{TakesEveryValue, ValueKind};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Wording;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{errors, fill, named};

use super::MidiDevice;

/// The settings of a MIDI device that a track changed, each by its word in the devices' file and its value, `false` for
/// one taken out.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct DeviceChanges {
    changes: Vec<(Data, Data)>,
}

impl DeviceChanges {
    /// The changes that some data gives; those of no setting of a device are left out.
    fn from_data(data: &Data) -> DeviceChanges {
        let layout = MidiDevice::settings_layout();
        let is_of_device =
            |(word, _): &&(Data, Data)| word.as_str().is_some_and(|word| layout.saves_under(word));
        DeviceChanges { changes: data.pairs().iter().filter(is_of_device).cloned().collect() }
    }

    /// What a device sets otherwise than the one saved.
    pub(crate) fn between(saved: &MidiDevice, changed: &MidiDevice) -> DeviceChanges {
        let layout = MidiDevice::settings_layout();
        DeviceChanges { changes: layout.changes(saved.settings(), changed.settings()) }
    }

    /// Whether the track plays the device as it is saved.
    pub(crate) fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// A device with the changes made to it.
    pub(crate) fn applied_to(&self, device: &MidiDevice) -> MidiDevice {
        let layout = MidiDevice::settings_layout();
        MidiDevice::of(layout.with_changes(device.settings(), &self.changes))
    }
}

/// The kind of the setting that stores a track's changes, which no page shows as one value.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeviceChangesKind;

impl TakesEveryValue for DeviceChangesKind {}

impl ValueKind for DeviceChangesKind {
    type Value = DeviceChanges;
    type Default = ();

    fn default_value(&self, _default: ()) -> DeviceChanges {
        DeviceChanges::default()
    }

    fn kind_default(&self) -> DeviceChanges {
        DeviceChanges::default()
    }

    /// Settings by their words; anything else refused.
    fn taken(&self, _wording: &Wording, data: &Data) -> Result<DeviceChanges, NearestValueError> {
        match data {
            Data::Map(_) => Ok(DeviceChanges::from_data(data)),
            _ => Err(NearestValueError::new(named(
                errors::ERR_NOT_SETTINGS,
                &[(fill::VALUE, data.into())],
            ))),
        }
    }

    fn written(&self, value: &DeviceChanges) -> Data {
        Data::Map(value.changes.clone())
    }

    fn to_plain(&self, _value: &DeviceChanges) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<DeviceChanges> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::OwnEditor
    }
}
