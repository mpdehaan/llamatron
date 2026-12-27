// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of the computer's MIDI devices, opened from the Instrument page of a track whose engine is MIDI: a new
//! device's, and that of the device the track plays through; and the measurement of the latency of the one in the dialog.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::midi_devices::device_dialog::DeviceDialog;
use llamatron_model::objects::midi_devices::settings::LATENCY;
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_strings::midi_devices;

use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;

impl SetSession {
    /// Whether the page shown is that of an instrument that plays a MIDI device.
    pub fn is_on_midi_instrument(&self) -> bool {
        self.page_instrument().is_some_and(|held| held.get(&SOUND_ENGINE) == SoundEngine::Midi)
    }

    /// The dialog of the MIDI device that the instrument of the page shown plays through; none where it plays through
    /// none that is set up.
    fn shown_device(&self) -> Option<DeviceDialog> {
        let instrument = self.sounding_instrument().filter(|_| self.is_on_midi_instrument())?;
        DeviceDialog::from_instrument(self.document.scope(), &instrument)
    }

    /// Whether the instrument of the page shown plays through a MIDI device that is set up.
    pub fn is_on_midi_device(&self) -> bool {
        self.shown_device().is_some()
    }

    /// Open the dialog of a new MIDI device for the instrument of the page shown; a refusal shown where the devices
    /// cannot be changed.
    pub fn open_new_device(&mut self) {
        let Some(instrument) = self.sounding_instrument() else { return };
        match DeviceDialog::new(self.document.scope(), &instrument) {
            Ok(dialog) => self.open_settings_dialog(SharedPending::new(dialog)),
            Err(refusal) => self.show_refusal(refusal),
        }
    }

    /// The MIDI device as the dialog open has it now; none where no device's dialog is open.
    fn device_in_dialog(&self) -> Option<&MidiDevice> {
        let Some(OpenDialog::Settings(dialog)) = &self.dialog else { return None };
        dialog.object().downcast::<DeviceDialog>().map(DeviceDialog::device)
    }

    /// Measure the latency of the device in the dialog open, which stays open; where it cannot be, the status line says why.
    pub(crate) fn measure_shown_device(&mut self) {
        let device = self.device_in_dialog().filter(|device| device.has_audio_input()).cloned();
        let Some(device) = device else { return };
        match self.playback.measure_latency(&device) {
            Ok(()) => self.tell(midi_devices::MSG_MEASURING.to_string()),
            Err(problem) => self.show_refusal(Refused::said(problem.into_message())),
        }
    }

    /// Fill in the latency measured, once it is known, or say why it is not; the measurement ends where its device is no
    /// longer the one in the dialog open.
    pub(crate) fn follow_measurement(&mut self) {
        let Some(measured) = self.playback.measured_device() else { return };
        if self.device_in_dialog() != Some(measured) {
            self.playback.stop_measurement();
            return;
        }
        match self.playback.take_measured_latency() {
            Some(Ok(milliseconds)) => {
                self.clear_status();
                self.fill_dialog_field(LATENCY.id(), &milliseconds.to_string());
            }
            Some(Err(problem)) => self.show_refusal(Refused::said(problem.into_message())),
            None => {}
        }
    }

    /// Open the dialog of the MIDI device that the instrument of the page shown plays through.
    pub fn open_shown_device(&mut self) {
        if let Some(dialog) = self.shown_device() {
            self.open_settings_dialog(SharedPending::new(dialog));
        }
    }
}
