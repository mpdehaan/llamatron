// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_BUILT_IN_NAME: &str = "(built-in)";
pub const MSG_NUMBER_JOINT: &str = "-";
/// What opens and closes the number of a copy marked in parentheses, as 8th swing 58 (2).
pub const MSG_COPY_NUMBER_OPEN: &str = " (";
pub const MSG_COPY_NUMBER_CLOSE: &str = ")";
pub const MSG_NUMBERED_NAME: &str = "{base}-{number}";
pub const MSG_SPLIT_BASE: &str = "{name}-split";
pub const MSG_DEFAULT_SCALE_NAME: &str = "{root}_{kind}";
pub const MSG_LEGACY_SCALE_NAME: &str = "{root} {kind}";
pub const MSG_DOCUMENT_UNNAMED_SCENE: &str = "unnamed";
pub const MSG_SCENE_WITHOUT_A_NAME: &str = "scene";
pub const MSG_NEW_SCENE_NAME: &str = "scene-{number}";
/// A track's or a scene's name where another of its kind shares it, by its place among those sharing it.
pub const MSG_DISPLAY_NAME: &str = "{name} ({number})";
pub const MSG_PREVIEW_TRACK_NAME: &str = "(preview)";
pub const MSG_PREVIEW_PATTERN_NAME: &str = "(sound)";
pub const MSG_NEW_PATTERN_WORD: &str = "pattern";
pub const MSG_NEW_GROUP_WORD: &str = "group";
pub const MSG_NEW_SCENE_WORD: &str = "scene";
/// The words a new main (melodic) track and a new drum track are named by, numbered straight after: main1, drum1.
pub const MSG_NEW_MAIN_TRACK_WORD: &str = "main";
pub const MSG_NEW_DRUM_TRACK_WORD: &str = "drum";
pub const MSG_JOINED_NUMBERED_NAME: &str = "{base}{number}";
pub const MSG_NEW_GROOVE_WORD: &str = "groove";
pub const MSG_NEW_SCALE_WORD: &str = "scale";
pub const MSG_NEW_SONG_WORD: &str = "song";
pub const MSG_UNNAMED_SCENE: &str = "Scene {number}";
pub const MSG_SCENE_DESCRIPTION: &str = "scene {number} ({name})";
pub const MSG_INSTRUMENT_PREVIEW_NAME: &str = "preview ({instrument})";
pub const MSG_PREVIEW_SCALE_NAME: &str = "chromatic on C";
/// The Words of a speech synth's preview pattern: one line, said over the whole pattern.
pub const MSG_PREVIEW_WORDS: [&str; 1] = ["danger danger will robinson"];
