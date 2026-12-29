// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of llamatron's window.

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

/// What a button says under the pointer: the action, and the key it is pressed with.
pub const MSG_WINDOW_ACTION_HINT: &str = "{action} ({key})";
/// What a button says under the pointer, and the status when it is pressed, where its action does nothing yet.
pub const MSG_WINDOW_NOT_BUILT: &str = "{action}: not built yet";
/// The patterns in no group, wherever they are named: their heading in the sidebar's list (in capitals there), and the
/// first row of Group's dialog, which takes a pattern out of its group (3393 A).
pub const MSG_WINDOW_UNGROUPED: &str = "ungrouped";
/// The last row of every list of the window that adds to it, the sidebar's, a clip's patterns' and the top bar's
/// dropdown of songs: ENTER on it adds as Add does.
pub const MSG_WINDOW_ADD_ROW: &str = "+ Add";
/// Help's tabs: the keys list, and About.
pub const MSG_WINDOW_HELP_KEYS: &str = "Keyboard Navigation";
pub const MSG_WINDOW_HELP_ABOUT: &str = "About";
/// Arrange's part of the path over every page, its first, and what parts each part of the path from the next.
pub const MSG_WINDOW_ARRANGE_CAPTION: &str = "ARRANGE";
pub const MSG_WINDOW_PATH_SEPARATOR: &str = ">";
/// What parts the path from a message close beside it.
pub const MSG_WINDOW_STATUS_SEPARATOR: &str = "|";
/// The words before a scene's name in its page's part of the path.
pub const MSG_WINDOW_SCENE_CAPTION: &str = "SCENE:";
/// The caption of the page of the global settings and the set's own, which the top bar's gear opens.
pub const MSG_WINDOW_GLOBAL_FILE_SETTINGS_CAPTION: &str = "GLOBAL/FILE SETTINGS";
/// What parts an action's keys where it has more than one, as the keys list shows them.
pub const MSG_WINDOW_KEYS_JOINED: &str = "/";
/// The words before a track's name in its page's part of the path, on its Track side.
pub const MSG_WINDOW_TRACK_CAPTION: &str = "TRACK:";
/// A clip's page's part of the path: the words before the clip's track and scene, which name it.
pub const MSG_WINDOW_CLIP_CAPTION: &str = "Clip for";
pub const MSG_WINDOW_CLIP_NAME: &str = "(Track: {track}, Scene: {scene})";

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
    pub const CHOOSE: &'static str = "Choose";
    pub const PREVIOUS_MODE: &'static str = "Previous mode";
    pub const NEXT_MODE: &'static str = "Next mode";
    pub const JUMP: &'static str = "Jump";
    pub const HOME: &'static str = "Home";
    pub const PREVIEW_PATTERN: &'static str = "Preview pattern";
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
    pub const SCROLL: &'static str = "Scroll";
    pub const OCTAVE: &'static str = "Octave";
    pub const SECTION: &'static str = "Section";
    pub const INSERT_STEP: &'static str = "Insert step";
    pub const REMOVE_STEP: &'static str = "Remove step";
    pub const CELL_LENGTH: &'static str = "Cell length";
    pub const READY_MADE_BAR: &'static str = "Ready-made bar";
    pub const PICK_PROGRESSION: &'static str = "Pick progression";
    pub const HEAR_VOICE: &'static str = "Hear voice";
    pub const INSTRUMENT: &'static str = "Instrument";
    pub const SIZE: &'static str = "Size";
    pub const MANIPULATE: &'static str = "Manipulate";
    pub const LOAD_OVER: &'static str = "Load over";
    pub const CHORD: &'static str = "Chord";
    pub const KEYSWITCH: &'static str = "Keyswitch";
    pub const GRAB: &'static str = "Grab";
    pub const SPLIT: &'static str = "Split";
    pub const SHARP_OR_FLAT: &'static str = "sharp/flat";
    pub const ENTRY_SIZE: &'static str = "Entry size";
    pub const ADJUST: &'static str = "adjust";
    pub const CLEAR: &'static str = "clear";
    pub const GROUP: &'static str = "Group";
    pub const ADD: &'static str = "Add";
    pub const SONG_WIZARD: &'static str = "Song wizard";
    pub const APPLY: &'static str = "Apply";
    pub const FILE_SETTINGS: &'static str = "File settings";
    pub const HELP: &'static str = "Help";
    pub const OK: &'static str = "OK";
    pub const CANCEL: &'static str = "Cancel";
    pub const POWER: &'static str = "Power";
    pub const OPEN_OR_CLOSE_SECTION: &'static str = "open/close";
    pub const RENAME: &'static str = "Rename";
    pub const MOVE_ROW: &'static str = "move";
    pub const ADD_GROUP: &'static str = "Add Group";
    pub const RENAME_GROUP: &'static str = "Rename group";
    pub const DELETE_GROUP: &'static str = "Delete group";
    pub const TOGGLE: &'static str = "toggle";
    pub const ADD_CLIP: &'static str = "Add clip";
    pub const ADD_PATTERN: &'static str = "Add pattern";
    pub const ADD_TRACK: &'static str = "Add track";
    pub const ADD_SCENE: &'static str = "Add scene";
    pub const MUTE: &'static str = "Mute";
    pub const SOLO: &'static str = "Solo";
    pub const RENAME_TRACK: &'static str = "Rename track";
    pub const RENAME_SCENE: &'static str = "Rename scene";
    pub const BACK_TO_ARRANGE: &'static str = "Back to Arrange";
    pub const GLASS_COLOR: &'static str = "Glass color";
    pub const LARGER_TYPE: &'static str = "Larger Type";
    pub const SMALLER_TYPE: &'static str = "Smaller Type";
}

/// The words before a groove's name in its page's part of the path.
pub const MSG_WINDOW_GROOVE_CAPTION: &str = "GROOVE:";
/// The words before a mixer's name in its page's part of the path.
pub const MSG_WINDOW_MIXER_CAPTION: &str = "MIXER:";
/// The words before a scale's name in its page's part of the path.
pub const MSG_WINDOW_SCALE_CAPTION: &str = "SCALE:";
/// A column of the sidebar's row under its cursor, as the status shows it: its heading in the text UI's list, then
/// its value; the columns are joined as a list is.
pub const MSG_WINDOW_ROW_COLUMN: &str = "{label} {value}";
/// The words before a draw's name in its page's part of the path.
pub const MSG_WINDOW_DRAW_CAPTION: &str = "DRAW:";
/// The words before a pattern's name in its page's part of the path, a kit pattern's, and the count of a kit pattern's
/// voices after its name.
pub const MSG_WINDOW_PATTERN_CAPTION: &str = "PATTERN:";
pub const MSG_WINDOW_DRUM_KIT_PATTERN_CAPTION: &str = "DRUM KIT PATTERN:";
pub const MSG_WINDOW_KIT_VOICES: &str = "{count} VOICES";
/// What Arrange's places that add show: the `+` column after each group of tracks, the `+` row under the scenes, and
/// an empty cell, where a clip would be added.
pub const MSG_WINDOW_ARRANGE_ADD: &str = "+";
/// What the sidebar's filter box shows, dim, while it is empty.
pub const MSG_WINDOW_FILTER_PLACEHOLDER: &str = "search";
/// The words before a track's name in its page's part of the path, on its Instrument side.
pub const MSG_WINDOW_INSTRUMENT_CAPTION: &str = "INSTRUMENT:";
/// The words before a named generator's name in its page's part of the path: its kind's label in capitals.
pub const MSG_WINDOW_GENERATOR_CAPTION: &str = "{kind}:";
/// The last row of the set's page's choice of the current song, which adds a song.
pub const MSG_WINDOW_NEW_SONG_ROW: &str = "+ New Song";
/// The tabs of a pattern's page before its Details, each where it applies: a kit's grid, the piano roll and the steps.
pub const MSG_WINDOW_KIT_TAB: &str = "Kit";
pub const MSG_WINDOW_ROLL_TAB: &str = "Roll";
pub const MSG_WINDOW_GRID_TAB: &str = "Grid";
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
