// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The MIDI device of the instrument whose page is shown: what can be done with it, and the measurement of its latency.

use std::borrow::Cow;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::DeviceRef;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{Instrument, DEVICE, SOUND_ENGINE};
use llamatron_model::objects::midi_devices::settings::{GAIN, LATENCY};
use llamatron_model::objects::midi_devices::{MidiDevice, MidiDevices};
use llamatron_strings::midi_devices;

use crate::set_session::SetSession;

impl SetSession {
    /// The instrument of the page shown, where its engine is MIDI.
    fn midi_instrument(&self) -> Option<&Instrument> {
        let instrument = self.page_instrument()?;
        (instrument.get(&SOUND_ENGINE) == SoundEngine::Midi).then_some(instrument)
    }

    /// The computer's MIDI devices.
    fn midi_devices(&self) -> &MidiDevices {
        self.document.global().midi_devices()
    }

    /// The MIDI device of the instrument of the page shown, as its track plays it.
    fn shown_device(&self) -> Option<Cow<'_, MidiDevice>> {
        Some(self.midi_instrument()?.midi_device(self.midi_devices()))
    }

    /// Whether the page shown is that of an instrument whose engine is MIDI.
    pub fn is_on_midi_instrument(&self) -> bool {
        self.midi_instrument().is_some()
    }

    /// Whether the instrument of the page shown names a MIDI device that is set up on this computer.
    pub fn is_on_saved_device(&self) -> bool {
        let named = self.midi_instrument().and_then(|instrument| instrument.own(&DEVICE));
        named.is_some_and(|name| self.midi_devices().device(&name).is_some())
    }

    /// Whether what the page shown sets of a MIDI device can be saved.
    pub fn can_save_shown_device(&self) -> bool {
        let devices = self.midi_devices();
        self.midi_instrument().is_some_and(|instrument| instrument.can_save_device(devices))
    }

    /// Whether the MIDI device of the page shown has an audio input.
    pub fn has_shown_audio_input(&self) -> bool {
        self.shown_device().is_some_and(|device| device.has_audio_input())
    }

    /// How much the MIDI device of the page shown turns its audio input up or down, in decibels.
    pub fn shown_input_gain(&self) -> i64 {
        self.shown_device().map_or_else(|| GAIN.default_value(), |device| device.get(&GAIN))
    }

    /// Measure the latency of the MIDI device of the page shown; where it cannot be, the status line says why.
    pub(crate) fn measure_shown_latency(&mut self) {
        let Some(device) = self.shown_device().map(Cow::into_owned) else { return };
        match self.playback.measure_latency(&device) {
            Ok(()) => self.tell(midi_devices::MSG_MEASURING.to_string()),
            Err(problem) => self.show_refusal(Refused::said(problem.into_message())),
        }
    }

    /// Set the latency measured, once it is known, as a change of the track's device, or say why it is not known; the
    /// measurement ends where its device is no longer the one shown as it was measured.
    pub(crate) fn follow_measurement(&mut self) {
        let Some(measured) = self.playback.measured_device() else { return };
        if self.shown_device().as_deref() != Some(measured) {
            self.playback.stop_measurement();
            return;
        }
        match self.playback.take_measured_latency() {
            Some(Ok(milliseconds)) => {
                self.clear_status();
                self.set_shown_latency(milliseconds);
            }
            Some(Err(problem)) => self.show_refusal(Refused::said(problem.into_message())),
            None => {}
        }
    }

    /// Set the latency of the MIDI device of the page shown for its track; a refusal shown.
    fn set_shown_latency(&mut self, milliseconds: i64) {
        let Some(instrument) = self.sounding_instrument() else { return };
        let device = DeviceRef { instrument };
        let set = self.edit(|edited, _| {
            Ok(device.change_in(edited, |device| device.set(&LATENCY, Some(milliseconds)))?)
        });
        if let Err(refusal) = set {
            self.show_refusal(refusal);
        }
    }
}
