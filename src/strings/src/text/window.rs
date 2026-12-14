// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of llamatron's window. The captured pages' texts go with the captures when the window draws real pages.


pub const MSG_WINDOW_CAPTURE_LINE: &str = "{name}\t{text}";
pub const ERR_WINDOW_UNKNOWN_CAPTURE: &str = "unknown captured page ({name}); the captured pages are:\n{names}";
pub const MSG_WINDOW_CAPTURE_TOP_BAR: &str = "Arrange under the top bar: the set's file name, the set's buttons, the song's button, the clock";
pub const MSG_WINDOW_CAPTURE_REFUSAL: &str = "Arrange with a refusal lit in the info bar until the first key";
pub const MSG_WINDOW_CAPTURE_PAGE: &str = "the page of {name}, every tab from the tracker's own screens";
pub const MSG_WINDOW_CAPTURE_SIDEBAR: &str = "Arrange with the keys in the sidebar's list, each mode's list from the tracker's own";
/// The markings of the chips on the circuit board under the window's glass: llamatron's own, no maker's.
pub static MSG_BOARD_MARKINGS: &[&str] =
    &["INTERLOCKS", "LLAMA DSP", "MPD-919", "DYNOTHERMS", "SYRINX 2112", "ACMELABS 5150", "INFRACELLS", "TRIMAX DS"];
/// The circuit board's silkscreen: its name and revision, and the letters its references start with.
pub const MSG_BOARD_TITLE: &str = "LLAMATRON";
pub const MSG_BOARD_REVISION: &str = "MAIN BOARD  REV C";
pub const MSG_BOARD_CHIP: &str = "U";
pub const MSG_BOARD_CAPACITOR: &str = "C";
/// Printed over the crystal, in place of its reference: where the project lives.
pub const MSG_BOARD_SITE: &str = "github.com/mpdehaan/llamatron";
pub const MSG_BOARD_INDUCTOR: &str = "L";
pub const MSG_BOARD_HEADER: &str = "J";
pub const MSG_BOARD_LIGHT: &str = "D";
pub const MSG_BOARD_TEST_POINT: &str = "TP";
pub const MSG_BOARD_DISPLAY: &str = "DS";
pub const MSG_WINDOW_CAPTURES_USAGE: &str = "usage: llamatron-window-captures FOLDER";
pub const MSG_WINDOW_CAPTURES_WRITTEN: &str = "the window's captured pages: {count} files written in {text} seconds";
pub const ERR_WINDOW_CAPTURES: &str = "the window's captured pages could not be made: {text}";
pub const ERR_WINDOW_STEPS_SECTIONS: &str = "a pattern's steps' sections do not all open: {names}";
pub const MSG_WINDOW_CAPTURE_STRESS_TABLE: &str = "the speed test's table of 1,300 cells, every one of which changes on any key";

/// The names of a pattern's two views, in the order the tracker shows them: the piano roll, then, on Tab, the steps.
pub const MSG_WINDOW_PIANO_ROLL: &str = "Piano roll";
pub const MSG_WINDOW_STEPS: &str = "Steps";
/// What a button says under the pointer: the action, and the key it is pressed with.
pub const MSG_WINDOW_ACTION_HINT: &str = "{action} ({key})";
/// What a button says under the pointer, and the info bar when it is pressed, where its action does nothing yet.
pub const MSG_WINDOW_NOT_BUILT: &str = "{action}: not built yet";
/// What the sidebar's pattern group says under the pointer, and the title of the picker a click on it opens.
pub const MSG_WINDOW_PATTERN_GROUP: &str = "Pattern group";
/// The pattern group filter's first choices: every pattern (the default), and the patterns in no group.
pub const MSG_WINDOW_ALL_PATTERNS: &str = "(all)";
pub const MSG_WINDOW_UNGROUPED_PATTERNS: &str = "(ungrouped)";
/// The last row of every list of the window that adds to it, the sidebar's, a clip's patterns' and the top bar's
/// dropdown of songs: ENTER on it adds as Add does.
pub const MSG_WINDOW_ADD_ROW: &str = "+ Add";
/// Help's tabs: the keys list, and the tracker's About.
pub const MSG_WINDOW_HELP_KEYS: &str = "Keyboard Navigation";
pub const MSG_WINDOW_HELP_ABOUT: &str = "About";
/// The caption of a song's own page.
pub const MSG_WINDOW_SONG_CAPTION: &str = "Editing Song: {name}";
/// The caption of a scene's own page.
pub const MSG_WINDOW_SCENE_CAPTION: &str = "Editing Scene: {name}";
/// The caption of the set's own page, which the top bar's gear opens.
pub const MSG_WINDOW_FILE_SETTINGS_CAPTION: &str = "File Settings (All Songs In Set)";
/// The title of the dialog that names each page file the window could not read, beside why.
pub const ERR_WINDOW_UNREADABLE_PAGES: &str = "These pages could not be read";
/// What parts an action's keys where it has more than one, as the tracker shows them.
pub const MSG_WINDOW_KEYS_JOINED: &str = "/";
/// The caption of a track's own page, on its Track side.
pub const MSG_WINDOW_TRACK_CAPTION: &str = "Editing Track: {name}";
/// The caption of a clip's own page.
pub const MSG_WINDOW_CLIP_CAPTION: &str = "Editing Clip: ({scene}, {track})";

/// The menus' titles.
pub const MSG_WINDOW_MENU_APP: &str = "llamatron";
pub const MSG_WINDOW_MENU_FILE: &str = "File";
pub const MSG_WINDOW_MENU_EDIT: &str = "Edit";
pub const MSG_WINDOW_MENU_WINDOW: &str = "Window";
pub const MSG_WINDOW_MENU_HELP: &str = "Help";

/// The actions' titles, in the menus, on the buttons and in the keys list.
pub struct ActionTitle;

impl ActionTitle {
    pub const OPEN: &'static str = "Open…";
    pub const UNDO: &'static str = "Undo";
    pub const REDO: &'static str = "Redo";
    pub const CUT: &'static str = "Cut";
    pub const COPY: &'static str = "Copy";
    pub const PASTE: &'static str = "Paste";
    pub const DELETE: &'static str = "Delete";
    pub const BACK: &'static str = "Back";
    pub const CHOOSE: &'static str = "Choose";
    pub const MODE: &'static str = "Mode";
    pub const PREVIOUS_MODE: &'static str = "Previous mode";
    pub const NEXT_MODE: &'static str = "Next mode";
    pub const JUMP: &'static str = "Jump";
    pub const PREVIEW_PATTERN: &'static str = "Preview pattern";
    pub const PLAY: &'static str = "Play";
    pub const LISTEN: &'static str = "Listen";
    pub const STOP: &'static str = "Stop";
    pub const SILENCE: &'static str = "Silence";
    pub const INSERT_SCENE: &'static str = "Insert scene";
    pub const INSERT_TRACK: &'static str = "Insert track";
    pub const BLANK_PATTERN: &'static str = "Blank pattern";
    pub const FRACTURE: &'static str = "Fracture";
    pub const SCENE_VIEW: &'static str = "Scene view";
    pub const SONG_SETTINGS: &'static str = "Song settings";
    pub const KEYSWITCH_MAP: &'static str = "Keyswitch map";
    pub const RESET_PART: &'static str = "Reset part";
    pub const STEPS_OR_PIANO_ROLL: &'static str = "Steps or piano roll";
    pub const INSERT_STEP: &'static str = "Insert step";
    pub const REMOVE_STEP: &'static str = "Remove step";
    pub const SIZE: &'static str = "Size";
    pub const MUNGE: &'static str = "Munge";
    pub const RECONFIGURE: &'static str = "Reconfigure";
    pub const LOAD_OVER: &'static str = "Load over";
    pub const CHORD: &'static str = "Chord";
    pub const KEYSWITCH: &'static str = "Keyswitch";
    pub const GRAB: &'static str = "Grab";
    pub const SPLIT: &'static str = "Split";
    pub const SHARP_OR_FLAT: &'static str = "sharp/flat";
    pub const ENTRY_SIZE: &'static str = "Entry size";
    pub const ADJUST: &'static str = "adjust";
    pub const GROUP: &'static str = "Group";
    pub const UNGROUP: &'static str = "Ungroup";
    pub const SORT: &'static str = "Sort";
    pub const ADD: &'static str = "Add";
    pub const SONG_WIZARD: &'static str = "Song wizard";
    pub const FILE_SETTINGS: &'static str = "File settings";
    pub const HELP: &'static str = "Help";
    pub const OK: &'static str = "OK";
    pub const CANCEL: &'static str = "Cancel";
    pub const POWER: &'static str = "Power";
    pub const OPEN_OR_CLOSE_SECTION: &'static str = "open/close";
    pub const RENAME: &'static str = "Rename";
    pub const MOVE: &'static str = "Move";
    pub const CARRY: &'static str = "Carry";
    pub const DROP: &'static str = "Drop";
    pub const RENAME_GROUP: &'static str = "Rename group";
    pub const COPY_GROUP: &'static str = "Copy group";
    pub const TOGGLE: &'static str = "toggle";
    pub const ADD_CLIP: &'static str = "Add clip";
    pub const ADD_PATTERN: &'static str = "Add pattern";
    pub const ADD_TRACK: &'static str = "Add track";
    pub const ADD_SCENE: &'static str = "Add scene";
    pub const MUTE: &'static str = "Mute";
    pub const SOLO: &'static str = "Solo";
    pub const RENAME_TRACK: &'static str = "Rename track";
    pub const RENAME_SCENE: &'static str = "Rename scene";
}

/// The caption of a groove's own page.
pub const MSG_WINDOW_GROOVE_CAPTION: &str = "Editing Groove: {name}";
/// The caption of a scale's own page.
pub const MSG_WINDOW_SCALE_CAPTION: &str = "Editing Scale: {name}";
/// A column of the sidebar's row under its cursor, as the info bar shows it: its heading in the text UI's list, then
/// its value; the columns are joined as a list is.
pub const MSG_WINDOW_ROW_COLUMN: &str = "{label} {value}";
/// Why nothing plays, in the info bar: the tracker's dialog's title, then its lines.
pub const MSG_WINDOW_REFUSAL: &str = "{title}: {text}";
/// The caption of a draw's own page.
pub const MSG_WINDOW_DRAW_CAPTION: &str = "Editing Draw: {name}";
/// The caption of a pattern's own page, and of a kit pattern's with its count of voices.
pub const MSG_WINDOW_PATTERN_CAPTION: &str = "Editing Pattern: {name}";
pub const MSG_WINDOW_KIT_PATTERN_CAPTION: &str = "Editing Kit Pattern: {name}   {count} voices";
/// The word after the gear in Arrange's upper-left cell, which opens the song's settings.
pub const MSG_WINDOW_SONG_CORNER: &str = "SONG";
/// What the sidebar's filter box shows, dim, while it is empty.
pub const MSG_WINDOW_FILTER_PLACEHOLDER: &str = "search";
/// The caption of a track's page on its Instrument side.
pub const MSG_WINDOW_INSTRUMENT_CAPTION: &str = "Editing Instrument: {name}";
/// The caption of a named generator's own page, by its kind's label.
pub const MSG_WINDOW_GENERATOR_CAPTION: &str = "Editing {kind}: {name}";
