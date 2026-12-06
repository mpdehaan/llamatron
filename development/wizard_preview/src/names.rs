// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The wizard preview's own names: where it writes, what it names each set and song, the seeds it makes by default,
//! and what it says.

/// The folder the previews go in, which git ignores (SW7).
pub(crate) const PREVIEW_FOLDER: &str = "output/previews/song_wizard_design";
pub(crate) const SET_FILE: &str = "{name}.yml";
/// What stands for a space in a set file's name.
pub(crate) const FILE_NAME_JOIN: char = '_';
pub(crate) const SONG_NAME: &str = "{name} {number}";
pub(crate) const FIRST_SEEDS: [i64; 4] = [1, 2, 3, 4];
pub(crate) const WROTE: &str = "wrote {path}";
