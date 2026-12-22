// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the program makes from other names and numbers: export files, the settings a ramp or a shape keeps by its
//! part, the keys of a sound's numbered parts, and the seeds a random choice draws from. Each is a template, filled by
//! name where it is used.

/// The name an export's files take, from the set's file's name and the song's.
pub(crate) const EXPORT_NAME: &str = "{name}_{song}";
/// The files an export writes for a song, by its name: the Live set, the MIDI file of the whole song and its General
/// MIDI one, the WAV file, a track's stem, by its number and by its name, and a clip's file, and the patterns the status
/// shows for the stems and the clips.
pub(crate) const LIVE_SET_FILE: &str = "{name}.als";
pub const MIDI_SONG_FILE: &str = "{name}.mid";
pub const MIDI_GM_FILE: &str = "{name}_gm.mid";
pub(crate) const WAV_FILE: &str = "{name}.wav";
pub(crate) const MIDI_STEM_FILES: &str = "{name}_stem_*.mid";
pub(crate) const MIDI_CLIP_FILES: &str = "{name}_clip_*.mid";
pub(crate) const MIDI_STEM_FILE: &str = "{name}_stem_{number:03}.mid";
pub(crate) const MIDI_NAMED_STEM_FILE: &str = "{name}_stem_{number:03}-{track}.mid";
pub(crate) const MIDI_CLIP_FILE: &str = "{name}_clip_{scene}-{track}.mid";
/// The mark in those patterns that stands for the part each file names differently.
pub(crate) const ANY_PART: char = '*';
/// A Live set's track with no name, by its number, and the path of a clip's loop setting.
pub(crate) const LIVE_UNNAMED_TRACK: &str = "{number}-MIDI";
pub(crate) const LIVE_LOOP_SETTING: &str = "Loop/{setting}";
