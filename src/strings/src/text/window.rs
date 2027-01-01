// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of llamatron's window.

/// The markings of the chips on the circuit board under the window's glass: llamatron's own, no maker's.
pub static MSG_BOARD_MARKINGS: &[&str] = &[
    "INTERLOCKS",
    "LLAMA DSP",
    "MPD-919",
    "DYNOTHERMS",
    "SYRINX 2112",
    "ACMELABS 5150",
    "INFRACELLS",
    "TRIMAX DS",
];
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

/// What a button says under the pointer: the action, and the key it is pressed with.
pub const MSG_WINDOW_ACTION_HINT: &str = "{action} ({key})";
/// What a button says under the pointer, and the status when it is pressed, where its action does nothing yet.
pub const MSG_WINDOW_NOT_BUILT: &str = "{action}: not built yet";
pub const MSG_WINDOW_UNGROUPED: &str = "ungrouped";
pub const MSG_PATTERNS_BY_GROUP: &str = "By Group";
pub const MSG_PATTERNS_BY_TRACK: &str = "By Track";
pub const MSG_ALL_PATTERNS: &str = "All patterns";
pub const MSG_PATTERNS_IN_OTHER_SONGS: &str = "IN OTHER SONGS";
pub const MSG_PATTERNS_NOT_USED: &str = "NOT USED";
pub static MSG_PATTERNS_COUNTED: &[&str] = &["{count} pattern", "{count} patterns"];
pub const MSG_PATTERNS_SHOWN: &str = "{name} · {patterns}";
pub const MSG_PATTERN_FACTS: &str = "{kind} · {length} of {size} · {group}";
pub const MSG_PATTERN_IN_GROUP: &str = "in group {name}";
pub const MSG_PATTERN_IN_NO_GROUP: &str = "no group";
pub const MSG_PATTERN_USED: &str = "Used in {clips}: {uses}";
pub const MSG_PATTERN_NOT_USED: &str = "Not used in any clip";
pub const MSG_USE_TRACK_IN_SCENE: &str = "{track} in {scene}";
pub const MSG_USE_TRACK_IN_SCENE_OF_SONG: &str = "{track} in {scene} of {song}";
pub const MSG_NEW_PATTERN_BUTTON: &str = "+ New Pattern";
pub const MSG_ADD_GROUP_ROW: &str = "+ Add Group";
pub const MSG_WINDOW_PATTERN_LIST: &str = "Pattern list:";
pub const MSG_WINDOW_ADD_PATTERN: &str = "+ Pattern";
/// The window of the songs: the headings of its columns that no setting has the label of, the button at the end of a
/// song's row, which deletes the song, and the button under the songs, which adds one.
pub const MSG_SONG_SCENES_HEADING: &str = "Scenes";
pub const MSG_SONG_LENGTH_HEADING: &str = "Length";
pub const MSG_DELETE_SONG_BUTTON: &str = "del";
pub const MSG_ADD_SONG_BUTTON: &str = "+ Song";
/// Help's tabs: the keys list, and About.
pub const MSG_WINDOW_HELP_KEYS: &str = "Keyboard Navigation";
pub const MSG_WINDOW_HELP_ABOUT: &str = "About";
/// Beside the llama in its button on the context bar, which shows Arrange.
pub const MSG_WINDOW_HOME: &str = "HOME";
/// Under the clock's time, what plays where it is not the song: one clip, or a preview.
pub const MSG_WINDOW_CLIP_PLAYS: &str = "(clip)";
pub const MSG_WINDOW_PREVIEW_PLAYS: &str = "(preview)";
/// What parts an action's keys where it has more than one, as the keys list shows them.
pub const MSG_WINDOW_KEYS_JOINED: &str = "/";

/// The program's name: the window's title and its menu's on the bar.
pub const MSG_PROGRAM_NAME: &str = "llamatron";
/// The other menus' titles.
pub const MSG_WINDOW_MENU_FILE: &str = "File";
pub const MSG_WINDOW_MENU_EDIT: &str = "Edit";
pub const MSG_WINDOW_MENU_WINDOW: &str = "Window";
pub const MSG_WINDOW_MENU_HELP: &str = "Help";

/// The actions' titles, in the menus, on the buttons and in the keys list.
pub struct ActionTitle;

impl ActionTitle {
    pub const OPEN: &'static str = "Open…";
    pub const IMPORT_MIDI: &'static str = "Import MIDI";
    pub const UNDO: &'static str = "Undo";
    pub const REDO: &'static str = "Redo";
    pub const CUT: &'static str = "Cut";
    pub const COPY: &'static str = "Copy";
    pub const PASTE: &'static str = "Paste";
    pub const DELETE: &'static str = "Delete";
    pub const BACK: &'static str = "Back";
    pub const CLOSE: &'static str = "Close";
    pub const PREVIOUS_MODE: &'static str = "Previous mode";
    pub const NEXT_MODE: &'static str = "Next mode";
    pub const JUMP: &'static str = "Jump";
    pub const HOME: &'static str = "Home";
    pub const PREVIEW_WORDS: &'static str = "Preview words";
    pub const PLAY: &'static str = "Play";
    pub const LISTEN: &'static str = "Listen";
    pub const LOOP: &'static str = "Loop";
    pub const STOP: &'static str = "Stop";
    pub const SILENCE: &'static str = "Silence";
    pub const INSERT_SCENE: &'static str = "Insert scene";
    pub const INSERT_TRACK: &'static str = "Insert track";
    pub const FRACTURE: &'static str = "Fracture";
    pub const SCENE_VIEW: &'static str = "Scene view";
    pub const SONG_SETTINGS: &'static str = "Song settings";
    pub const KEYSWITCH_MAP: &'static str = "Keyswitch map";
    pub const OPEN_PLUGIN: &'static str = "Open";
    pub const MEASURE_LATENCY: &'static str = "Measure Latency";
    pub const NEW_DEVICE: &'static str = "New Device";
    pub const SAVE: &'static str = "Save";
    pub const RESET_PART: &'static str = "Reset part";
    pub const NEXT_TAB: &'static str = "Next tab";
    pub const NEXT_PART: &'static str = "Next part";
    pub const SCROLL: &'static str = "Scroll";
    pub const OCTAVE: &'static str = "Octave";
    pub const NOTE: &'static str = "Note";
    pub const CHOOSE: &'static str = "Choose";
    pub const SECTION: &'static str = "Section";
    pub const INSERT_STEP: &'static str = "Insert step";
    pub const REMOVE_STEP: &'static str = "Remove step";
    pub const CELL_LENGTH: &'static str = "Cell length";
    pub const READY_MADE_BAR: &'static str = "Ready-made bar";
    pub const HEAR_VOICE: &'static str = "Hear voice";
    pub const SIZE: &'static str = "Size";
    pub const MANIPULATE: &'static str = "Manipulate";
    pub const LOAD_OVER: &'static str = "Load over";
    pub const SPLIT: &'static str = "Split";
    pub const SHARP: &'static str = "Sharp";
    pub const FLAT: &'static str = "Flat";
    pub const ADJUST: &'static str = "Adjust";
    pub const CLEAR: &'static str = "Clear";
    pub const DEFAULT: &'static str = "Default";
    pub const GROUP: &'static str = "Group";
    pub const ADD: &'static str = "Add";
    pub const APPLY: &'static str = "Apply";
    pub const HELP: &'static str = "Help";
    pub const OK: &'static str = "OK";
    pub const CANCEL: &'static str = "Cancel";
    pub const POWER: &'static str = "Power";
    pub const OPEN_OR_CLOSE_SECTION: &'static str = "Open/close";
    pub const RENAME: &'static str = "Rename";
    pub const MOVE_ROW: &'static str = "Move";
    pub const ADD_GROUP: &'static str = "Add Group";
    pub const RENAME_GROUP: &'static str = "Rename group";
    pub const DELETE_GROUP: &'static str = "Delete group";
    pub const TOGGLE: &'static str = "Toggle";
    pub const ADD_CLIP: &'static str = "Add clip";
    pub const ADD_PATTERN: &'static str = "Add pattern";
    pub const ADD_TRACK: &'static str = "Add track";
    pub const ADD_SCENE: &'static str = "Add scene";
    pub const MUTE: &'static str = "Mute";
    pub const SOLO: &'static str = "Solo";
    pub const RENAME_TRACK: &'static str = "Rename track";
    pub const RENAME_SCENE: &'static str = "Rename scene";
    pub const RENAME_CLIP: &'static str = "Rename clip";
    pub const RENAME_SONG: &'static str = "Rename song";
    pub const BACK_TO_ARRANGE: &'static str = "Back to Arrange";
    /// The letter in the square that shows and hides the legend.
    pub const LEGEND: &'static str = "L";
    pub const GLASS_COLOR: &'static str = "Glass color";
    pub const LARGER_TYPE: &'static str = "Larger Type";
    pub const SMALLER_TYPE: &'static str = "Smaller Type";
}

/// What Arrange's places that add show: the `+` column after each group of tracks, the `+` row under the scenes, and
/// an empty cell, where a clip would be added.
pub const MSG_WINDOW_ARRANGE_ADD: &str = "+";
/// What the sidebar's filter box shows, dim, while it is empty.
pub const MSG_WINDOW_FILTER_PLACEHOLDER: &str = "search";
/// The names of a pattern's drawing, a kit's grid or the piano roll, which its page of one tab does not show.
pub const MSG_WINDOW_KIT_TAB: &str = "Kit";
pub const MSG_WINDOW_ROLL_TAB: &str = "Roll";
/// The headings of F1's keys list: the window's own keys, which work everywhere, and the keys of the page shown.
pub const MSG_WINDOW_KEYS_GLOBAL: &str = "GLOBAL";
pub const MSG_WINDOW_KEYS_THIS_SCREEN: &str = "THIS SCREEN";
/// The keys list's title for ENTER where Arrange or the sidebar takes it: it opens what the cursor is on.
pub const MSG_WINDOW_KEYS_OPEN: &str = "Open";
/// The title of ENTER where another page takes it, and of Space and ENTER on a drawing or a row of steps: it edits the
/// field or the cell the cursor is on.
pub const MSG_WINDOW_KEYS_EDIT: &str = "Edit";
/// What the status says where an item of a sidebar's list is dropped on a place that names nothing of its kind, such
/// as a scale on a drum track's header.
pub const MSG_WINDOW_TAKES_NO_ITEM: &str = "nothing here takes a {what}";
