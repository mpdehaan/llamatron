// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a MIDI keyboard plugged into the computer does, as the global settings hold it: the input it is, the channel its
//! keys are heard on, whether they write into the pattern editor, whether a note written sounds, and how loud its keys
//! sound; each declared once, with the computer's inputs the Device field offers.

use std::sync::OnceLock;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings as _, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_midi::{MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_strings::{errors, labels, marks, synths};

use super::GlobalSettings;
use crate::file::constants::file_format::{GlobalWords, MidiRecordingWords};

/// Whether a MIDI keyboard's keys write into the pattern editor: not at all; at the cursor, moving it on; at the
/// cursor, moving it on and adding a step past the pattern's last; or at the cursor alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiRecording {
    Off,
    StepRecording,
    ContinuousStepRecording,
    Cursor,
}

impl ClosedSet for MidiRecording {
    const ALL: &'static [MidiRecording] = &[
        MidiRecording::Off,
        MidiRecording::StepRecording,
        MidiRecording::ContinuousStepRecording,
        MidiRecording::Cursor,
    ];
    const WORDS: &'static [&'static str] = &[
        MidiRecordingWords::OFF,
        MidiRecordingWords::STEP,
        MidiRecordingWords::STEP_CONTINUOUS,
        MidiRecordingWords::CURSOR,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// Each way's word and the name a page shows it by.
pub static MIDI_RECORDING_NAMES: &[(&str, &str)] = &[
    (MidiRecordingWords::OFF, labels::MSG_RECORDING_OFF),
    (MidiRecordingWords::STEP, labels::MSG_STEP_RECORDING),
    (MidiRecordingWords::STEP_CONTINUOUS, labels::MSG_CONTINUOUS_STEP_RECORDING),
    (MidiRecordingWords::CURSOR, labels::MSG_CURSOR_RECORDING),
];

/// The computer's MIDI input a keyboard plays through, by its name; none where it is left out.
pub static MIDI_INPUT: Setting<TypedTextKind> =
    Setting::optional(GlobalWords::MIDI_INPUT, synths::MSG_DEVICE_LABEL, TypedTextKind)
        .error_text(errors::ERR_MIDI_INPUT_NOT_TEXT);
/// The channel the keyboard's keys are heard on, from 1; every channel where it is left out.
pub static MIDI_INPUT_CHANNEL: Setting<WholeKind> = Setting::optional(
    GlobalWords::MIDI_INPUT_CHANNEL,
    synths::MSG_CHANNEL_LABEL,
    WholeKind::between(MIN_CHANNEL, MAX_CHANNEL),
)
.error_text(errors::ERR_BAD_MIDI_INPUT_CHANNEL);
pub static MIDI_RECORDING: Setting<ChoiceKind<MidiRecording>> = Setting::new(
    GlobalWords::MIDI_RECORDING,
    labels::MSG_MIDI_RECORDING_LABEL,
    ChoiceKind::named(MIDI_RECORDING_NAMES),
)
.defaulting_to(MidiRecording::Off)
.error_text(errors::ERR_BAD_MIDI_RECORDING);
/// Whether a note written into a pattern sounds as it is written, and a key sounds while it is held; on where it is left
/// out (MIDI-1.15).
pub static AUDITION_NOTES: Setting<FlagKind> =
    Setting::new(GlobalWords::AUDITION_NOTES, labels::MSG_AUDITION_NOTES_LABEL, FlagKind)
        .defaulting_to(true)
        .error_text(errors::ERR_AUDITION_NOTES_NOT_TRUE_OR_FALSE);
/// Whether keys held together are written as a chord by the recording modes; other pages sound every key held either
/// way.
pub static CHORDS_ENABLED: Setting<FlagKind> =
    Setting::new(GlobalWords::CHORDS_ENABLED, labels::MSG_CHORDS_ENABLED_LABEL, FlagKind)
        .error_text(errors::ERR_CHORDS_ENABLED_NOT_TRUE_OR_FALSE);
/// How hard every key of the keyboard sounds, whatever it was struck at; as hard as it was struck where it is left out
/// (3556 A). A key's velocity is never written (3555).
pub static AUDITION_VELOCITY: Setting<WholeKind> = Setting::optional(
    GlobalWords::AUDITION_VELOCITY,
    labels::MSG_AUDITION_VELOCITY_LABEL,
    WholeKind::between(MIN_VELOCITY, MAX_VELOCITY),
)
.error_text(errors::ERR_BAD_AUDITION_VELOCITY)
.drawn(ControlKind::GAUGE);
/// The Audition velocity the global settings start with, before anyone changes them (3556 A).
pub(super) const STARTING_AUDITION_VELOCITY: i64 = 100;

/// What lists the computer's MIDI inputs, given once by the program's start; none is listed until then, as in every
/// test, so that no page depends on the computer.
static INPUT_LISTER: OnceLock<fn() -> Vec<String>> = OnceLock::new();

/// List the computer's MIDI inputs with `lister` from now on, wherever the Device field offers them; the first given
/// stands.
pub fn list_midi_inputs_with(lister: fn() -> Vec<String>) {
    let _ = INPUT_LISTER.set(lister);
}

/// The computer's MIDI inputs by their names, as they stand now.
fn midi_inputs() -> Vec<String> {
    INPUT_LISTER.get().map_or_else(Vec::new, |lister| lister())
}

/// The Device field's choices: none, then each of the computer's inputs.
fn input_choices(_: &GlobalSettings, _: &()) -> Vec<LabeledChoice> {
    let none = LabeledChoice::of(PlainValue::Nothing, marks::MSG_NONE_SHOWN.to_string());
    let inputs = midi_inputs()
        .into_iter()
        .map(|name| LabeledChoice::of(PlainValue::Text(name.clone()), name));
    std::iter::once(none).chain(inputs).collect()
}

/// The Device field's value: the input's name; "(not connected)" for one the computer lacks; "(none)" left out.
fn shown_input(global: &GlobalSettings, _: &()) -> String {
    match global.own(&MIDI_INPUT) {
        None => marks::MSG_NONE_SHOWN.to_string(),
        Some(name) if !midi_inputs().contains(&name) => labels::MSG_NOT_CONNECTED.to_string(),
        Some(name) => name,
    }
}

/// The MIDI Input group's rows, in its column's order.
pub(super) fn midi_input_entries() -> Vec<ObjectSetting<GlobalSettings, ()>> {
    vec![
        ObjectSetting::of(&MIDI_INPUT).offering(input_choices).shown_by(shown_input),
        ObjectSetting::of(&MIDI_INPUT_CHANNEL)
            .unset_label(|_, _| Some(labels::MSG_ANY_CHANNEL.to_string())),
        ObjectSetting::of(&MIDI_RECORDING),
        ObjectSetting::of(&AUDITION_NOTES),
        ObjectSetting::of(&CHORDS_ENABLED),
        ObjectSetting::of(&AUDITION_VELOCITY)
            .unset_label(|_, _| Some(labels::MSG_KEYBOARD_VELOCITY.to_string())),
    ]
}

impl GlobalSettings {
    /// The keys written of those played together, from the first pressed: all of them where chords are enabled, else
    /// the first pressed alone (3497 A).
    pub fn written_keys(&self, played: &[i64]) -> Vec<i64> {
        match self.get(&CHORDS_ENABLED) {
            true => played.to_vec(),
            false => played.iter().take(1).copied().collect(),
        }
    }

    /// Whether a key's channel, counted from 0, is one the keyboard is heard on: any where none is chosen.
    pub fn hears_midi_channel(&self, channel: u8) -> bool {
        self.own(&MIDI_INPUT_CHANNEL)
            .is_none_or(|chosen| chosen == i64::from(channel) + MIN_CHANNEL)
    }

    /// How hard a key struck at a velocity sounds: at Audition velocity where it is set, else as struck.
    pub fn sounded_velocity(&self, struck: u8) -> u8 {
        let chosen = self.own(&AUDITION_VELOCITY).and_then(|velocity| u8::try_from(velocity).ok());
        chosen.unwrap_or(struck)
    }
}
