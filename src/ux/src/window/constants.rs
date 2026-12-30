// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's own words a code reads, which no person sees.

/// The variables naming the folders that the check's record of the window is written into: one file of descriptions a
/// window test, and a picture of every stop of the tours; how the line of a picture of a sound's part starts, which a
/// thread draws at another moment in each run, with the name of what it is made from after the word; and how the file
/// of a picture ends that shows something moving, which looks different in each run.
pub const RECORD_VARIABLE: &str = "LLAMATRON_RECORD";
pub const PICTURES_VARIABLE: &str = "LLAMATRON_PICTURES";
pub const PART_PICTURE_ENTRY: &str = "part_picture";
pub const MOVING_PICTURE_END: &str = ".moving.png";
/// The option of the window's command line that opens it on the stress table.
pub const STRESS_TABLE_OPTION: &str = "--stress-table";
/// The options of the command line that export the set without opening the window: the kind, the folder, and writing
/// over an earlier export.
pub(crate) const TO_OPTION: &str = "--to";
pub(crate) const OUT_OPTION: &str = "--out";
pub(crate) const REPLACE_OPTION: &str = "--replace";
/// The option of the command line that sends the window's sound to the sound output it names, which `--to` refuses.
pub(crate) const SOUND_OUTPUT_OPTION: &str = "--sound-output";
/// The launch options of the command line, which `--to` refuses: playing the song as the window opens, quitting once it
/// has played, quitting after so many seconds, a recording's take, and a take the person plays.
pub(crate) const AUTOPLAY_OPTION: &str = "--autoplay";
pub(crate) const QUIT_WHEN_FINISHED_OPTION: &str = "--autoplay-quit-when-finished";
pub(crate) const MAX_SECONDS_OPTION: &str = "--max-seconds";
pub(crate) const FOR_RECORDING_OPTION: &str = "--launch-for-recording";
pub(crate) const INTERACTIVE_OPTION: &str = "--interactive";
/// The options of the command line that print a listing and quit: the computer's sound outputs and its MIDI output
/// ports.
pub(crate) const LIST_AUDIO_OUTPUTS_OPTION: &str = "--list-audio-outputs";
pub(crate) const LIST_MIDI_PORTS_OPTION: &str = "--list-midi-ports";
/// What every option starts with, which a set's path never does.
pub(crate) const OPTION_START: &str = "--";
