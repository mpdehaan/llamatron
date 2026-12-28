// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the analysis tool prints for a person: each subcommand's arguments and what it does, and the comparison of a
//! synth's presets.

pub(crate) const MSG_STYLES_ARGUMENTS: &str = "[STYLE ...]";
pub(crate) const MSG_STYLE_ARGUMENT: &str = "STYLE";
pub(crate) const MSG_SHOW_WIZARD_SONG_MEASURES: &str =
    "What sixty songs of the song wizard come to, of each style named \
or of every style: each measure's number beside the number to reach.";
pub(crate) const MSG_SHOW_WIZARD_SONG_NOTES_ARGUMENTS: &str = "SUBGENRE SEED";
pub(crate) const MSG_SHOW_WIZARD_SONG_NOTES: &str =
    "The song that the song wizard makes of a subgenre from a seed, as notes to read: its key, tempo and form, then \
section by section its chords and what every track plays, bar by bar.";
pub(crate) const MSG_SHOW_WIZARD_SUBGENRE_AVERAGES_ARGUMENTS: &str = "SUBGENRE";
pub(crate) const MSG_SHOW_WIZARD_SUBGENRE_AVERAGES: &str =
    "What sixty songs of a subgenre of the song wizard have on average: their tempo, how many are in each key and of \
each form, and what each player plays in each kind of section.";
pub(crate) const MSG_SHOW_WIZARD_MEASURE_LIST: &str =
    "Every measure of the song wizard's songs, by subject: what it \
counts, in one sentence, and the number to reach.";
pub(crate) const MSG_RECORD_SONGS: &str =
    "The notes of sixty songs of a style as they are now, written to \
development/comparisons/wizard_songs/ for show-song-changes.";
pub(crate) const MSG_SHOW_SONG_LEVELS_ARGUMENTS: &str = "SONGS [STYLE ...]";
pub(crate) const MSG_SHOW_SONG_LEVELS: &str = "plays that many songs of each style of the song wizard named, or of every style, offline and shows how loud their sections, players and drums are as heard";
pub(crate) const MSG_GENERATE_SONG_WAV_ARGUMENTS: &str = "STYLE SEED FILE";
pub(crate) const MSG_GENERATE_SONG_WAV: &str =
    "writes a WAV file of the song a style of the song wizard makes from a seed";
pub(crate) const MSG_SHOW_SET_LEVELS_ARGUMENTS: &str = "SET ...";
pub(crate) const MSG_SHOW_SET_LEVELS: &str = "plays each set's current song offline and shows how far every drum's hits are over the rest of the band, a line a drum and scene, and the low end of the band and of each player, its columns parted by tabs";
pub(crate) const MSG_SHOW_SONG_CHANGES: &str =
    "What changed in a style's sixty songs since record-songs: how many \
changed, in which tracks and sections and by how many notes, and how the songs grow now. It fails on no change.";

pub(crate) const MSG_COMPARE_SYNTH_PRESETS_ARGUMENTS: &str = "SYNTH";
pub(crate) const MSG_COMPARE_SYNTH_PRESETS: &str =
    "How loud each preset of a type of the built-in synth is, and which of its other presets it sounds most like, each \
played offline as a set exports it: the same tune and chord, or for a kit the same groove.";
pub(crate) const MSG_NO_SUCH_SYNTH: &str =
    "There is no synth called {name}. The synths are {choices}.";
/// The head of the comparison of presets, a preset's row, that of a preset with no other beside it, and the foot.
pub(crate) const MSG_PRESETS_COLUMNS: &str = "\
each preset, the other it sounds most like, and how different that one is in decibels: of its color, over
third octaves, and of its shape, over time
  LUFS   color  shape   preset, the other";
pub(crate) const MSG_PRESET_ROW: &str = "{value:6.1f}  {color:6.1f} {shape:6.1f}   {name}, {other}";
pub(crate) const MSG_PRESET_ALONE: &str = "{value:6.1f}                  {name}";
pub(crate) const MSG_PRESETS_LOUDNESS: &str =
    "{count} presets, the quietest at {lowest:.1f} LUFS and the loudest at {highest:.1f}";
