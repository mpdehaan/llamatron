// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of llamatron's window. The sample pages' texts go with the samples when the window draws real pages.


pub const MSG_WINDOW_SAMPLE_LINE: &str = "{name}\t{text}";
pub const ERR_WINDOW_UNKNOWN_SAMPLE: &str = "unknown sample ({name}); the samples are:\n{names}";
pub const MSG_WINDOW_SAMPLE_TOP_BAR: &str = "Arrange under the top bar: the set's name over the song's, whether the set is saved, the clock";
pub const MSG_WINDOW_SAMPLE_REFUSAL: &str = "Arrange with a refusal lit in the info bar until the first key";
pub const MSG_WINDOW_SAMPLE_ARRANGE: &str = "Arrange: the grid of scenes and tracks, with the sidebar beside it";
pub const MSG_WINDOW_SAMPLE_PAGE: &str = "the page of {name}, every tab from the tracker's own screens";
pub const MSG_WINDOW_SAMPLE_SIDEBAR: &str = "Arrange with the keys in the sidebar's list, each mode's list from the tracker's own";
pub const MSG_WINDOW_SAMPLE_LIGHTS: &str = "Arrange with its lights in each of their six states";
pub const MSG_WINDOW_SAMPLES_USAGE: &str = "usage: llamatron-window-samples FOLDER";
pub const MSG_WINDOW_SAMPLES_WRITTEN: &str = "the window's samples: {count} files written in {text} seconds";
pub const ERR_WINDOW_SAMPLES: &str = "the window's samples could not be made: {text}";
pub const MSG_WINDOW_SAMPLE_STRESS_TABLE: &str = "the speed test's table of 1,300 cells, every one of which changes on any key";

/// What a button says under the pointer: the action, and the key it is pressed with.
pub const MSG_WINDOW_ACTION_HINT: &str = "{action} ({key})";
/// What a button says under the pointer where its action does nothing yet.
pub const MSG_WINDOW_NOT_BUILT: &str = "{action}: not built yet";
/// What the sidebar's pattern group says under the pointer: a click shows the next group's patterns.
pub const MSG_WINDOW_PATTERN_GROUP: &str = "Pattern group: click for the next";
/// What parts an action's keys where it has more than one, as the tracker shows them.
pub const MSG_WINDOW_KEYS_JOINED: &str = "/";

/// The menus' titles.
pub const MSG_WINDOW_MENU_APP: &str = "llamatron";
pub const MSG_WINDOW_MENU_FILE: &str = "File";
pub const MSG_WINDOW_MENU_EDIT: &str = "Edit";
pub const MSG_WINDOW_MENU_WINDOW: &str = "Window";
pub const MSG_WINDOW_MENU_HELP: &str = "Help";

/// The actions' titles, in the menus, on the buttons and in the keys list.
pub const MSG_WINDOW_OPEN: &str = "Open…";
pub const MSG_WINDOW_UNDO: &str = "Undo";
pub const MSG_WINDOW_REDO: &str = "Redo";
pub const MSG_WINDOW_CUT: &str = "Cut";
pub const MSG_WINDOW_COPY: &str = "Copy";
pub const MSG_WINDOW_PASTE: &str = "Paste";
pub const MSG_WINDOW_DELETE: &str = "Delete";
pub const MSG_WINDOW_KEYS_LIST: &str = "Keys on this page";
pub const MSG_WINDOW_BACK: &str = "Back";
pub const MSG_WINDOW_PREVIEW_PATTERN: &str = "Preview pattern";
pub const MSG_WINDOW_PLAY: &str = "Play";
pub const MSG_WINDOW_LISTEN: &str = "Listen";
pub const MSG_WINDOW_STOP: &str = "Stop";
pub const MSG_WINDOW_SILENCE: &str = "Silence everything";
pub const MSG_WINDOW_INSERT_SCENE: &str = "Insert scene";
pub const MSG_WINDOW_FRACTURE: &str = "Fracture";
pub const MSG_WINDOW_SCENE_VIEW: &str = "Scene view";
pub const MSG_WINDOW_KEYSWITCH_MAP: &str = "Keyswitch map";
pub const MSG_WINDOW_RESET_PART: &str = "Reset part";
pub const MSG_WINDOW_STEPS_OR_PIANO_ROLL: &str = "Steps or piano roll";
pub const MSG_WINDOW_INSERT_STEP: &str = "Insert step";
pub const MSG_WINDOW_REMOVE_STEP: &str = "Remove step";
pub const MSG_WINDOW_SIZE: &str = "Size";
pub const MSG_WINDOW_MUNGE: &str = "Munge";
pub const MSG_WINDOW_RECONFIGURE: &str = "Reconfigure";
pub const MSG_WINDOW_LOAD_OVER: &str = "Load over";
pub const MSG_WINDOW_CHORD: &str = "Chord";
pub const MSG_WINDOW_KEYSWITCH: &str = "Keyswitch";
pub const MSG_WINDOW_GRAB: &str = "Grab";
pub const MSG_WINDOW_SPLIT: &str = "Split";
pub const MSG_WINDOW_SHARP_OR_FLAT: &str = "Sharp or flat";
pub const MSG_WINDOW_ENTRY_SIZE: &str = "Entry size";
pub const MSG_WINDOW_GROUP: &str = "Group";
pub const MSG_WINDOW_UNGROUP: &str = "Ungroup";
pub const MSG_WINDOW_SORT: &str = "Sort";
pub const MSG_WINDOW_NEW: &str = "New";
