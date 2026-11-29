// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_NAMED_FOR_KIND: &str = "{name} {word}";
pub const MSG_BUILT_IN_NAME: &str = "(built-in)";
pub const MSG_NUMBER_JOINT: &str = "-";
pub const MSG_NUMBERED_NAME: &str = "{base}-{number}";
pub const MSG_SPLIT_BASE: &str = "{name}-split";
pub const MSG_DEFAULT_SCALE_NAME: &str = "{root}_{kind}";
pub const MSG_LEGACY_SCALE_NAME: &str = "{root} {kind}";
pub const MSG_DOCUMENT_UNNAMED_SCENE: &str = "unnamed";
pub const MSG_SCENE_WITHOUT_A_NAME: &str = "scene";
pub const MSG_DEFAULT_SONG_NAME: &str = "untitled";
pub const MSG_NEW_SCENE_NAME: &str = "scene-{number}";
pub const MSG_NEW_TRACK_NAME: &str = "track-{number}";
pub const MSG_PREVIEW_TRACK_NAME: &str = "(preview)";
pub const MSG_PREVIEW_PATTERN_NAME: &str = "(sound)";
pub const MSG_NEW_PATTERN_NAME: &str = "pattern-{number}";
pub const MSG_NEW_PATTERN_WORD: &str = "pattern";
pub const MSG_NEW_GROUP_WORD: &str = "group";
pub const MSG_NEW_SCENE_WORD: &str = "scene";
pub const MSG_NEW_TRACK_WORD: &str = "track";
/// The words a new main (melodic) track and a new drum track are named by, numbered straight after: main1, drum1.
pub const MSG_NEW_MAIN_TRACK_WORD: &str = "main";
pub const MSG_NEW_DRUM_TRACK_WORD: &str = "drum";
pub const MSG_JOINED_NUMBERED_NAME: &str = "{base}{number}";
pub const MSG_NEW_GROOVE_WORD: &str = "groove";
pub const MSG_NEW_RIFF_WORD: &str = "riff";
pub const MSG_NEW_INSTRUMENT_WORD: &str = "instrument";
pub const MSG_NEW_SCALE_WORD: &str = "scale";
pub const MSG_NEW_SONG_WORD: &str = "song";
pub const MSG_THE_FILE: &str = "the file";
pub const MSG_PATTERN_WORD: &str = "pattern";
pub const MSG_CHAIN_WORD: &str = "chain";
pub const MSG_GROOVE_WORD: &str = "groove";
pub const MSG_INSTRUMENT_WORD: &str = "instrument";
pub const MSG_SCALE_WORD: &str = "scale";
pub const MSG_TRACK_WORD: &str = "track";
pub const MSG_DRAW_WORD: &str = "draw";
pub const MSG_SONG_WORD: &str = "song";
pub const MSG_UNNAMED_SCENE: &str = "Scene {number}";
pub const MSG_SCENE_DESCRIPTION: &str = "scene {number} ({name})";
pub const MSG_ABLETON_EXPORT_LABEL: &str = "Ableton set";
pub const MSG_MIDI_FILE_EXPORT_LABEL: &str = "MIDI (Multitrack)";
pub const MSG_GENERAL_MIDI_EXPORT_LABEL: &str = "MIDI (General MIDI)";
pub const MSG_WAV_EXPORT_LABEL: &str = "WAV";
pub const MSG_STEMS_EXPORT_LABEL: &str = "MIDI stems";
pub const MSG_CLIP_TREE_EXPORT_LABEL: &str = "MIDI clips";
pub const MSG_INSTRUMENT_PREVIEW_NAME: &str = "preview ({instrument})";
pub const MSG_PREVIEW_SCALE_NAME: &str = "chromatic on C";
pub const MSG_GENERATOR_KIND_ROW: &str = "generator {kind}";
