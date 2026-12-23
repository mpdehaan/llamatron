// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the reading of a song's levels prints for a person.

pub(super) const MSG_BUILT_IN_SYNTH: &str = "built-in synth";
pub(super) const MSG_GM_DRUMS: &str = "General MIDI drums";
pub(super) const MSG_NAME_A_SET: &str =
    "Name the set files to play, such as examples/learning/12_acid_glide.yml.";
pub(super) const MSG_SET_NOT_PLAYED: &str = "{file}: {problem}";

/// The columns of a line for each drum of each scene.
pub(super) const MSG_DRUM_COLUMNS: &str = "set\tscene\ttrack\tdrum\thits\tvelocity\tset by\t\
dB over the band in the scene\tdB over what else sounds at the hit\tthe same from 2 to 5 kHz\tLUFS of the hit\t\
the same from 2 to 5 kHz";

/// What sets a velocity.
pub(super) const MSG_FROM_PATTERN: &str = "the pattern";
pub(super) const MSG_FROM_TRACK_DEFAULT: &str = "the track's Default velocity";
pub(super) const MSG_FROM_SONG: &str = "the song's Default velocity";
pub(super) const MSG_FROM_WITH_PERCENT: &str = "{what}, the track's Velocity at {percent}%";
