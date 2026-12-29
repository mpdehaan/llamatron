// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the analysis tool prints for a person: each subcommand's arguments and what it does, and the comparison of a
//! synth's presets.

pub(crate) const MSG_SHOW_SET_LEVELS_ARGUMENTS: &str = "SET ...";
pub(crate) const MSG_SHOW_SET_LEVELS: &str = "plays each set's current song offline and shows how far every drum's hits are over the rest of the band, a line a drum and scene, and the low end of the band and of each player, its columns parted by tabs";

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
