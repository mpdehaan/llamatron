// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of the files an export writes, each a template, filled by name where it is used.

/// The name an export's files take, from the set's file's name and the song's.
pub(crate) const EXPORT_NAME: &str = "{name}_{song}";
/// The files an export writes for a song, by its name: the MIDI file of the whole song and its General MIDI one, the WAV
/// file, and a track's stem, by its number and by its name, and the pattern the status shows for the stems.
pub const MIDI_SONG_FILE: &str = "{name}.mid";
pub const MIDI_GM_FILE: &str = "{name}_gm.mid";
pub(crate) const WAV_FILE: &str = "{name}.wav";
pub(crate) const MIDI_STEM_FILES: &str = "{name}_stem_*.mid";
pub(crate) const MIDI_STEM_FILE: &str = "{name}_stem_{number:03}.mid";
pub(crate) const MIDI_NAMED_STEM_FILE: &str = "{name}_stem_{number:03}-{track}.mid";
/// The mark in that pattern that stands for the part each file names differently.
pub(crate) const ANY_PART: char = '*';
