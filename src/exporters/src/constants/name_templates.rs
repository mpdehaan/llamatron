// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the program makes from other names and numbers: export files, the settings a ramp or a shape keeps by its
//! part, the keys of a sound's numbered parts, and the seeds a random choice draws from. Each is a template, filled by
//! name where it is used.

/// The files an export writes for a song, by its name: the Live set, the WAV file, the MIDI file of the whole song and
/// its General MIDI one, a track's stem and a clip's file, and the patterns a dialog lists for the stems and the clips.
pub const LIVE_SET_FILE: &str = "{name}.als";
pub const MIDI_SONG_FILE: &str = "{name}.mid";
pub const MIDI_GM_FILE: &str = "{name}_gm.mid";
pub(crate) const MIDI_STEM_FILE: &str = "{name}_stem_{number:03}.mid";
pub(crate) const MIDI_NAMED_STEM_FILE: &str = "{name}_stem_{number:03}-{track}.mid";
pub(crate) const MIDI_CLIP_FILE: &str = "{name}_clip_{scene}-{track}.mid";
pub const MIDI_STEM_FILES: &str = "{name}_stem_*.mid";
pub const MIDI_CLIP_FILES: &str = "{name}_clip_*.mid";
/// How a song's stems' and clips' file names start, by which an export finds the files it wrote before.
pub const MIDI_STEM_FILE_START: &str = "{name}_stem_";
pub const MIDI_CLIP_FILE_START: &str = "{name}_clip_s_";
/// A Live set's track with no name, by its number, and the path of a clip's loop setting.
pub(crate) const LIVE_UNNAMED_TRACK: &str = "{number}-MIDI";
pub(crate) const LIVE_LOOP_SETTING: &str = "Loop/{setting}";
