// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI device as its dialog asks for it, a new one or one that is there already: saved to the computer's devices once
//! answered, and chosen on the track whose page opened the dialog.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{fill, midi_devices, named};

use crate::addresses::pending_rows::{PendingField, PendingPart};
use crate::addresses::scope::{EditScope, ReadScope, RenamedDevice};
use crate::commands::bars::LATENCY_BUTTONS;
use crate::commands::command::Command;
use crate::commands::outcome::Outcome;
use crate::commands::pending_object::{AnswerTitles, PartRows, PendingObject};
use crate::fields::field_edits::{object_row, store_value};
use crate::file::constants::file_format::MidiDeviceWords;
use crate::objects::instrument::DEVICE;
use crate::objects::midi_devices::settings::{LATENCY, NAME};
use crate::objects::midi_devices::MidiDevice;
use crate::objects::naming::new_name;
use crate::pages::page::Caption;
use crate::pages::page_tab::PageTab;

/// The dialog's one part, the device.
const DEVICE_PART: PendingPart = PendingPart { kind: MidiDeviceWords::DEVICES, place: 0 };

/// A MIDI device being edited: its settings as they are now, the name of the device it replaces, none for a new one, and
/// the key of the instrument whose page opened the dialog.
#[derive(Clone, Debug)]
pub struct DeviceDialog {
    device: MidiDevice,
    replaced: Option<String>,
    instrument: String,
}

impl DeviceDialog {
    /// A new device for an instrument, by the instrument's key: under the name of the device that the instrument plays
    /// through where that is not set up, else under a new name. Refused where the devices cannot be changed.
    pub fn new(scope: ReadScope<'_>, instrument: &str) -> Result<DeviceDialog, Refused> {
        let devices = scope.global().midi_devices();
        devices.check_changeable()?;
        let chosen = scope.setlist().instrument(instrument).and_then(|own| own.own(&DEVICE));
        let missing = chosen.filter(|name| devices.device(name).is_none());
        let named = |names: &[String]| new_name(midi_devices::MSG_NEW_DEVICE_NAME, names);
        let name = missing.unwrap_or_else(|| named(&devices.names()));
        let device = MidiDevice::new(&name, None)?;
        Ok(DeviceDialog { device, replaced: None, instrument: instrument.to_string() })
    }

    /// The device that an instrument plays through, by the instrument's key; none where it plays through none that is set
    /// up.
    pub fn from_instrument(scope: ReadScope<'_>, instrument: &str) -> Option<DeviceDialog> {
        let name = scope.setlist().instrument(instrument)?.played_device()?;
        let device = scope.global().midi_devices().device(&name)?.clone();
        Some(DeviceDialog { device, replaced: Some(name), instrument: instrument.to_string() })
    }

    /// The device as the dialog has it now.
    pub fn device(&self) -> &MidiDevice {
        &self.device
    }

    /// The instrument plays through a device by its name, or through none.
    fn choose_device(
        &self,
        edited: &mut EditScope<'_>,
        name: Option<String>,
    ) -> Result<(), Refused> {
        let chosen = edited
            .setlist
            .change_instrument(&self.instrument, |instrument| instrument.set(&DEVICE, name));
        Ok(chosen?)
    }
}

impl PendingObject for DeviceDialog {
    fn caption(&self, _scope: ReadScope<'_>) -> Caption {
        Caption::from_text(match self.replaced {
            Some(_) => midi_devices::MSG_EDIT_DEVICE_TITLE,
            None => midi_devices::MSG_NEW_DEVICE_TITLE,
        })
    }

    fn answer_titles(&self) -> AnswerTitles {
        AnswerTitles { accept: ActionTitle::SAVE, refuse: ActionTitle::CANCEL }
    }

    fn tabs(&self, rows_of: PartRows<'_>, _scope: ReadScope<'_>) -> Vec<PageTab> {
        PageTab::all_placed::<MidiDevice, ()>(&rows_of(DEVICE_PART))
    }

    fn row(&self, field: PendingField, _scope: ReadScope<'_>) -> Option<ResolvedRow> {
        object_row(&self.device, &(), field.setting)
    }

    fn write(
        &mut self,
        field: PendingField,
        value: Option<&Data>,
        _scope: ReadScope<'_>,
    ) -> Result<(), Refused> {
        store_value(&mut self.device, &(), field.setting, value)
    }

    /// The device saved among the computer's: a new one chosen by the instrument, a renamed one under its new name in
    /// every track that plays through it.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused> {
        let new_name = self.device.get(&NAME);
        edited.global.midi_devices_mut().save(self.replaced.as_deref(), self.device.clone())?;
        match &self.replaced {
            None => self.choose_device(edited, Some(new_name))?,
            Some(name) if *name != new_name => {
                edited.rename_midi_device(RenamedDevice { name: name.clone(), new_name });
            }
            Some(_) => {}
        }
        Ok(Outcome::default())
    }

    fn can_be_deleted(&self) -> bool {
        self.replaced.is_some()
    }

    /// The device taken out of the computer's, the instrument left with none; refused where another track plays through
    /// it, which is named.
    fn delete(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused> {
        let Some(name) = &self.replaced else { return Ok(Outcome::default()) };
        if let Some(track) = edited.setlist.track_on_midi_device(name, &self.instrument) {
            let fills = [(fill::NAME, track.into())];
            return Err(Refused::said(named(midi_devices::ERR_DEVICE_IN_USE, &fills)));
        }
        edited.global.midi_devices_mut().delete(name)?;
        self.choose_device(edited, None)?;
        Ok(Outcome::default())
    }

    fn command_beside(&self, setting: SettingId) -> Option<Command> {
        LATENCY_BUTTONS.commands().find(|_| setting == LATENCY.id())
    }

    fn can_be_measured(&self) -> bool {
        self.device.has_audio_input()
    }

    fn clone_box(&self) -> Box<dyn PendingObject> {
        Box::new(self.clone())
    }
}
