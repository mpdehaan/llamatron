// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's own words a code reads, which no person sees.

/// The variables naming the folders a record of the window is written into (`llamatron-helper record-window`): one
/// file of descriptions a window test, and a picture of every stop of the tours; and how a record's line of the lights
/// starts, the lights following playback in real time.
pub const RECORD_VARIABLE: &str = "LLAMATRON_RECORD";
pub const PICTURES_VARIABLE: &str = "LLAMATRON_PICTURES";
pub const LIGHTS_ENTRY: &str = "lights";
/// The option of the window's command line that opens it on the stress table.
pub const STRESS_TABLE_OPTION: &str = "--stress-table";
/// The options of the command line that export the set without opening the window: the kind, the folder, and writing
/// over an earlier export.
pub(crate) const TO_OPTION: &str = "--to";
pub(crate) const OUT_OPTION: &str = "--out";
pub(crate) const REPLACE_OPTION: &str = "--replace";
/// The option of the command line that sends the window's sound to the sound output it names, which `--to` refuses.
pub(crate) const SOUND_OUTPUT_OPTION: &str = "--sound-output";
/// The options of the command line that print a listing and quit: the computer's sound outputs and its MIDI output
/// ports.
pub(crate) const LIST_AUDIO_OUTPUTS_OPTION: &str = "--list-audio-outputs";
pub(crate) const LIST_MIDI_PORTS_OPTION: &str = "--list-midi-ports";
/// What every option starts with, which a set's path never does.
pub(crate) const OPTION_START: &str = "--";
