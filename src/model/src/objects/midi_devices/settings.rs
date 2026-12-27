// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a MIDI device, each declared once, and how its dialog groups them.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::column::ColumnHeading;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasSettings as _, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_midi::{MAX_CHANNEL, MIN_CHANNEL};
use llamatron_strings::{errors, fill, labels, marks, messages, midi_devices, named, synths};

use super::MidiDevice;
use crate::constants::tabs;
use crate::file::constants::file_format::{FileLayout, InputWidthWords, MidiDeviceWords};
use crate::objects::computer_devices::{
    channel_pair_label, port_choices, shown_port, shown_sound_device, sound_device_choices,
    ConnectedSoundDevice, AUDIO_INPUTS, HIGHEST_PAIR, MIDI_OUTPUTS,
};
use crate::objects::instrument::settings::{limited_prompt, MILLISECONDS};
use crate::objects::naming::NAME_LIMIT;

/// The least and the most latency a device has, in milliseconds.
const MIN_LATENCY: i64 = 0;
const MAX_LATENCY: i64 = 500;
/// The most that Gain turns the audio input up or down, in decibels, and the Gain that changes nothing.
const MOST_GAIN: i64 = 24;
const NO_GAIN: i64 = 0;
/// The first of an interface's inputs, and the last that can be chosen.
pub(super) const FIRST_CHANNEL: i64 = 1;
const LAST_CHANNEL: i64 = HIGHEST_PAIR * PAIR as i64;

/// How many of an interface's inputs a device plays into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputWidth {
    Mono,
    Stereo,
}

impl ClosedSet for InputWidth {
    const ALL: &'static [InputWidth] = &[InputWidth::Mono, InputWidth::Stereo];
    const WORDS: &'static [&'static str] = &[InputWidthWords::MONO, InputWidthWords::STEREO];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// Each width's word and the name the dialog shows it by.
static INPUT_WIDTH_NAMES: &[(&str, &str)] = &[
    (InputWidthWords::MONO, midi_devices::MSG_MONO),
    (InputWidthWords::STEREO, midi_devices::MSG_STEREO),
];

impl InputWidth {
    /// How many inputs it is.
    pub fn channels(self) -> usize {
        match self {
            InputWidth::Mono => 1,
            InputWidth::Stereo => PAIR,
        }
    }
}

/// The name a person gave the device, by which a set names it.
pub static NAME: Setting<TypedTextKind> =
    Setting::optional(FileLayout::NAME, labels::MSG_NAME_LABEL, TypedTextKind)
        .error_text(errors::ERR_NAME_NOT_TEXT);
/// The MIDI output port the device is played through.
pub static MIDI_DEVICE: Setting<TypedTextKind> = Setting::optional(
    MidiDeviceWords::MIDI_DEVICE,
    midi_devices::MSG_MIDI_DEVICE_LABEL,
    TypedTextKind,
)
.error_text(midi_devices::ERR_MIDI_DEVICE_NOT_TEXT);
/// The MIDI channel the device is played on.
pub static MIDI_CHANNEL: Setting<WholeKind> = Setting::new(
    MidiDeviceWords::MIDI_CHANNEL,
    midi_devices::MSG_MIDI_CHANNEL_LABEL,
    WholeKind::between(MIN_CHANNEL, MAX_CHANNEL),
)
.defaulting_to(MIN_CHANNEL)
.error_text(midi_devices::ERR_BAD_MIDI_CHANNEL);
/// How many milliseconds after a note is sent the device is heard: its notes are sent that much earlier.
pub static LATENCY: Setting<WholeKind> = Setting::new(
    MidiDeviceWords::LATENCY,
    synths::MSG_LATENCY_LABEL,
    WholeKind::between(MIN_LATENCY, MAX_LATENCY),
)
.defaulting_to(MIN_LATENCY)
.error_text(errors::ERR_BAD_LATENCY)
.drawn(ControlKind::GAUGE)
.formatted_as(MILLISECONDS);
/// The sound input device that the device is plugged into, by its name; none where only MIDI is sent.
pub static AUDIO_INPUT: Setting<TypedTextKind> = Setting::optional(
    MidiDeviceWords::AUDIO_INPUT,
    midi_devices::MSG_AUDIO_INPUT_LABEL,
    TypedTextKind,
)
.error_text(midi_devices::ERR_AUDIO_INPUT_NOT_TEXT);
/// Whether the device plays into one input or two.
pub static INPUTS: Setting<ChoiceKind<InputWidth>> = Setting::new(
    MidiDeviceWords::INPUTS,
    midi_devices::MSG_INPUTS_LABEL,
    ChoiceKind::named(INPUT_WIDTH_NAMES),
)
.defaulting_to(InputWidth::Mono)
.error_text(midi_devices::ERR_BAD_INPUTS);
/// The input the device plays into, counted from 1, the first of the two where it is stereo.
pub static FIRST_INPUT: Setting<WholeKind> = Setting::new(
    MidiDeviceWords::FIRST_INPUT,
    midi_devices::MSG_FIRST_INPUT_LABEL,
    WholeKind::between(FIRST_CHANNEL, LAST_CHANNEL),
)
.defaulting_to(FIRST_CHANNEL)
.error_text(midi_devices::ERR_BAD_FIRST_INPUT);
/// How much louder or quieter than it arrives the audio input plays, in decibels.
pub static GAIN: Setting<WholeKind> = Setting::new(
    MidiDeviceWords::GAIN,
    midi_devices::MSG_GAIN_LABEL,
    WholeKind::between(-MOST_GAIN, MOST_GAIN),
)
.defaulting_to(NO_GAIN)
.error_text(midi_devices::ERR_BAD_GAIN)
.drawn(ControlKind::GAUGE)
.formatted_as(Format::filled(synths::MSG_DB_SHOWN, fill::NUMBER).with_plus_sign());

/// "(none)" fixed in a field of the audio input where the device has none.
fn no_audio_input(device: &MidiDevice, _: &()) -> Option<&'static str> {
    device.own(&AUDIO_INPUT).is_none().then_some(marks::MSG_NONE_SHOWN)
}

/// The computer's MIDI outputs.
fn midi_device_choices(_: &MidiDevice, _: &()) -> Vec<LabeledChoice> {
    port_choices(None, MIDI_OUTPUTS.connected())
}

fn shown_midi_device(device: &MidiDevice, _: &()) -> String {
    shown_port(marks::MSG_NONE_SHOWN, &MIDI_OUTPUTS.connected(), device.own(&MIDI_DEVICE))
}

/// None, then each of the computer's sound inputs.
fn audio_input_choices(device: &MidiDevice, _: &()) -> Vec<LabeledChoice> {
    let chosen = device.own(&AUDIO_INPUT);
    sound_device_choices(marks::MSG_NONE_SHOWN, AUDIO_INPUTS.connected(), chosen.as_deref())
}

fn shown_audio_input(device: &MidiDevice, _: &()) -> String {
    let chosen = device.own(&AUDIO_INPUT);
    shown_sound_device(marks::MSG_NONE_SHOWN, &AUDIO_INPUTS.connected(), chosen.as_deref())
}

/// The input's own field beside Inputs, where the device has an audio input.
fn input_beside(device: &MidiDevice, _: &()) -> Option<SettingId> {
    device.own(&AUDIO_INPUT).is_some().then(|| FIRST_INPUT.id())
}

/// Each input of the interface, or each pair of its inputs where the device is stereo; the first alone of an interface
/// that is not connected.
fn input_choices(device: &MidiDevice, _: &()) -> Vec<LabeledChoice> {
    let connected = AUDIO_INPUTS.connected();
    let interface = device.interface_among(&connected);
    let width = device.get(&INPUTS);
    let has = interface.map_or(width.channels(), |interface| interface.channels);
    let firsts =
        (1..=has).step_by(width.channels()).filter(|first| first + width.channels() - 1 <= has);
    let choice = |first: usize| {
        let first = first as i64;
        LabeledChoice::of(PlainValue::Whole(first), input_label(width, first))
    };
    firsts.map(choice).collect()
}

/// An input by its number, or a pair by both numbers.
fn input_label(width: InputWidth, first: i64) -> String {
    match width {
        InputWidth::Mono => first.to_string(),
        InputWidth::Stereo => channel_pair_label(first),
    }
}

/// The input's value: its number or its pair's, "(not connected)" after those that the interface does not have.
fn shown_input(device: &MidiDevice, _: &()) -> String {
    let label = input_label(device.get(&INPUTS), device.get(&FIRST_INPUT));
    let connected = AUDIO_INPUTS.connected();
    let lacks = |interface: &ConnectedSoundDevice| !device.fits_inputs(interface.channels);
    match device.interface_among(&connected).is_some_and(lacks) {
        true => named(labels::MSG_OUTPUTS_NOT_CONNECTED, &[(fill::NAME, label.into())]),
        false => label,
    }
}

/// A device's settings in its file's order, and its dialog: its name, then its MIDI settings and its audio settings,
/// each group under its heading.
pub(super) fn midi_device_layout() -> ObjectLayout<MidiDevice> {
    let channel = limited_prompt(messages::MSG_CHANNEL_PROMPT, MIN_CHANNEL, MAX_CHANNEL);
    let latency = limited_prompt(messages::MSG_LATENCY_PROMPT, MIN_LATENCY, MAX_LATENCY);
    let group = |heading: &str, settings: Vec<SettingId>| {
        vec![(ColumnHeading::Own(heading.to_string()), settings)]
    };
    let midi = vec![MIDI_DEVICE.id(), MIDI_CHANNEL.id(), LATENCY.id()];
    let audio = vec![AUDIO_INPUT.id(), INPUTS.id(), GAIN.id()];
    let tab = SettingsTab {
        top: vec![NAME.id()],
        column_groups: vec![
            group(midi_devices::MSG_MIDI_HEADING, midi),
            group(midi_devices::MSG_AUDIO_HEADING, audio),
        ],
        ..SettingsTab::new(tabs::SETTINGS, Vec::new())
    };
    ObjectLayout::filed(vec![
        ObjectSetting::of(&NAME).text_limited_by(|_, _| NAME_LIMIT),
        ObjectSetting::of(&MIDI_DEVICE).offering(midi_device_choices).shown_by(shown_midi_device),
        ObjectSetting::of(&MIDI_CHANNEL).titled(channel),
        ObjectSetting::of(&LATENCY).titled(latency),
        ObjectSetting::through(&AUDIO_INPUT, MidiDevice::choose_audio_input)
            .offering(audio_input_choices)
            .shown_by(shown_audio_input),
        ObjectSetting::through(&INPUTS, MidiDevice::choose_inputs)
            .beside(input_beside)
            .locked(no_audio_input),
        ObjectSetting::of(&FIRST_INPUT).offering(input_choices).shown_by(shown_input),
        ObjectSetting::of(&GAIN).locked(no_audio_input),
    ])
    .with_tab(tab)
}
