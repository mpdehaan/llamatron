// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the tests find things by on the tests' set.

use llamatron_session::input::key::Key;
use llamatron_strings::text::labels::{
    MSG_GENRE_LABEL, MSG_KIND_LABEL, MSG_SUBGENRE_LABEL, MSG_WIZARD_APPLY_TAB,
    MSG_WIZARD_BAND_HEADING, MSG_WIZARD_BAND_TAB, MSG_WIZARD_CAPTION, MSG_WIZARD_DRUMS_NODE,
    MSG_WIZARD_FORM_TAB, MSG_WIZARD_GENRE_TAB, MSG_WIZARD_KEY_LABEL, MSG_WIZARD_KICK_LABEL,
    MSG_WIZARD_NOTE_DENSITY_LABEL, MSG_WIZARD_PEAK_PART_LABEL, MSG_WIZARD_SONG_NODE,
    MSG_WIZARD_STRONG_PART_LABEL,
};
use llamatron_strings::text::song_wizard::{MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK};
use llamatron_strings::text::synths::{
    MSG_ARPEGGIO_LABEL, MSG_ENGINE_LABEL, MSG_MATRIX_TAB, MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL,
    MSG_PRESET_LABEL,
};
use llamatron_strings::text::window::MSG_WINDOW_GLOBAL_FILE_SETTINGS_CAPTION;

/// The set the window's tests open: an example of four tracks with clips, patterns, draws, mixers and generators.
pub const TEST_SET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/by_genre/video_game/duck_blur.yml");
/// The name a test gives a slot of a Keyswitch Map.
pub const KEYSWITCH_NAME: &str = "sustain";
/// A track's and a scene's names on the tests' set's Arrange, which the tests put the cursor on.
pub const TEST_TRACK: &str = "chords";
pub const TEST_SCENE: &str = "intro";
/// The name the set's own page shows: its caption.
pub const SET_PAGE: &str = MSG_WINDOW_GLOBAL_FILE_SETTINGS_CAPTION;
/// The words the song wizard's page starts its caption with.
pub const WIZARD_PAGE: &str = MSG_WIZARD_CAPTION;
/// The song wizard's Genre tab and its Apply tab, a field of many choices and one of few; the fields that choose the
/// style, its Form tab, the song and a section every style's song lists there, its Band tab, the whole band and players
/// in the tab's list, and rows of a player's panel and of the drums'.
pub const GENRE_TAB: &str = MSG_WIZARD_GENRE_TAB;
pub const APPLY_TAB: &str = MSG_WIZARD_APPLY_TAB;
pub const KEY_FIELD: &str = MSG_WIZARD_KEY_LABEL;
pub const NOTE_DENSITY_FIELD: &str = MSG_WIZARD_NOTE_DENSITY_LABEL;
pub const GENRE_FIELD: &str = MSG_GENRE_LABEL;
pub const SUBGENRE_FIELD: &str = MSG_SUBGENRE_LABEL;
pub const FORM_TAB: &str = MSG_WIZARD_FORM_TAB;
pub const SONG_ITEM: &str = MSG_WIZARD_SONG_NODE;
pub const SECTION_ITEM: &str = "verse 2";
pub const BAND_TAB: &str = MSG_WIZARD_BAND_TAB;
pub const BAND_ITEM: &str = MSG_WIZARD_BAND_HEADING;
pub const DRUMS_ITEM: &str = MSG_WIZARD_DRUMS_NODE;
pub const GUITAR_ITEM: &str = MSG_WIZARD_GUITAR_TRACK;
pub const HORNS_ITEM: &str = MSG_WIZARD_HORNS_TRACK;
pub const STRONG_PART_FIELD: &str = MSG_WIZARD_STRONG_PART_LABEL;
pub const PEAK_PART_FIELD: &str = MSG_WIZARD_PEAK_PART_LABEL;
pub const KICK_FIELD: &str = MSG_WIZARD_KICK_LABEL;

/// The field of a track's Instrument page that chooses what makes its sound.
pub const ENGINE_FIELD: &str = MSG_ENGINE_LABEL;
/// The tab of an instrument's oscillators, the field of one that chooses its type, and the field of one type that opens
/// its arpeggio.
pub const OSCILLATORS_TAB: &str = MSG_OSCILLATORS_TAB;
pub const OSCILLATOR_TYPE_FIELD: &str = MSG_PART_TYPE_LABEL;
pub const ARPEGGIO_FIELD: &str = MSG_ARPEGGIO_LABEL;
/// The tab of an instrument's table of fields.
pub const MATRIX_TAB: &str = MSG_MATRIX_TAB;
/// A track's field that chooses whether it plays notes, one drum or a kit, which chooses the oscillators it takes.
pub const KIND_FIELD: &str = MSG_KIND_LABEL;
/// The field above an instrument's tiles that chooses the type of its synth.
pub const TYPE_FIELD: &str = MSG_PART_TYPE_LABEL;
/// The field above an instrument's tiles that chooses the preset.
pub const PRESET_FIELD: &str = MSG_PRESET_LABEL;
/// Where the window's tests save the sets they open, in the top folder's scratch folder, which git ignores; the wizard
/// song's file there, and the seed it is written from.
pub const WINDOW_TESTS_FOLDER: &str = "../../scratch/window_tests";
pub const WIZARD_SET: &str = "wizard_song.yml";
/// The folder under it the window's tests export into.
pub const EXPORTS_FOLDER: &str = "exports";
/// The folders under the exports' that the command line's export and the Export dialog's go to, apart so that their
/// tests, run at once, never empty each other's.
pub const COMMAND_LINE_FOLDER: &str = "command_line";
pub const DIALOG_FOLDER: &str = "dialog";
/// The file in the Export dialog's folder of the short set its test exports.
pub const SHORT_SET: &str = "short_set.yml";
/// The folders under the exports' that the tests of an export's progress go to, by what each does: one watched to its
/// end, one left going, one cancelled as the window closes, by its button and by ESC, and one started after another was
/// cancelled.
pub const WATCHED_FOLDER: &str = "watched";
pub const LEFT_GOING_FOLDER: &str = "left_going";
pub const QUITTING_FOLDER: &str = "quitting";
pub const BUTTON_FOLDER: &str = "button";
pub const ESC_FOLDER: &str = "esc";
pub const AGAIN_FOLDER: &str = "again";
/// The folders under the exports' that an export in a terminal goes to, one to its end and one Ctrl+C cancels.
pub const TERMINAL_FOLDER: &str = "terminal";
pub const INTERRUPTED_FOLDER: &str = "interrupted";
/// The folders under the exports' that two windows exporting at once go to, one each.
pub const AT_ONCE_FOLDERS: [&str; 2] = ["at_once_first", "at_once_second"];
/// The folders under the exports' that two WAV exports of one song, one after the other, go to, one each.
pub const FRESH_FOLDERS: [&str; 2] = ["fresh_first", "fresh_second"];
/// The folder under the exports' that the WAV of a mix far too loud would go to.
pub const SILENCED_FOLDER: &str = "silenced";
/// The folder under the exports' that the clips of scenes without a name go to.
pub const SCENE_NAMES_FOLDER: &str = "scene_names";
/// The folder under it the MIDI files Import MIDI's tests import are written to, one a test.
pub const IMPORT_FOLDER: &str = "import_midi";
/// The folders under that one the song wizard's test, the closing question's and the undo tests write their MIDI files
/// to, one a test.
pub const SONG_WIZARD_FOLDER: &str = "song_wizard";
pub const CLOSING_FOLDER: &str = "closing_question";
pub const UNDO_FOLDER: &str = "undo";
pub const EVERY_DIALOG_FOLDER: &str = "every_dialog";
/// The keys of Undo, Redo, Insert step and Remove step.
pub const UNDO_KEY: Key = Key::Control('z');
pub const REDO_KEY: Key = Key::Control('y');
/// The keys that add to what the cursor is on, that copy a list's item from its row or its page, and that copy what
/// Arrange's cursor is on.
pub const ADD_KEY: Key = Key::Control('n');
pub const COPY_ITEM_KEY: Key = Key::Control('c');
pub const COPY_KEY: Key = Key::Character('c');
pub const INSERT_STEP_KEY: Key = Key::Character('i');
pub const REMOVE_STEP_KEY: Key = Key::Character('d');
/// The key that shows the Grooves mode's list.
pub const GROOVES_MODE_KEY: Key = Key::Control('r');
/// The keys that jump from a clip to its pattern and that ask how to munge it.
pub const JUMP_KEY: Key = Key::Character('j');
pub const MUNGE_KEY: Key = Key::Character('m');
/// A text no picker's choice holds in its name.
pub const NO_CHOICE: &str = "zzz";
/// The key that picks up a row of a clip's patterns.
pub const MOVE_KEY: Key = Key::Character('m');
pub const WIZARD_SEED: i64 = 1;
/// The words after each kind's name that name the generator of it a walk of every page adds.
pub const ADDED_GENERATOR: &str = "added";
/// The names Arrange's tests rename a track and a scene to.
pub const RENAMED_TRACK: &str = "renamed";
pub const RENAMED_SCENE: &str = "opening";
/// Where a pattern's page's tests put the cursor, the number they type where a munge asks one, the steps they size a
/// pattern to.
pub const MUNGED_STEP: usize = 2;
pub const MUNGE_NUMBER: i64 = 2;
pub const SIZED_STEPS: i64 = 3;
/// Texts of at most a name's characters that a person may type or paste, each with marks that a set's file, a page, a
/// template or a path gives a meaning.
pub const MARKED_TEXTS: [&str; 13] = [
    "}",
    "a; b",
    "\"said\" 'so'",
    "{name}",
    "<script>alert(1)",
    "key: value",
    "# one",
    "- one",
    "[1, 2]",
    "null",
    "12",
    "&a *b | > % @ `c` \\n",
    "..",
];
/// A text pasted with a null character, a line break, a space of no width and a mark that turns a text's direction in
/// it, what a box of one line holds of it, and what a box of several lines does.
pub const INVISIBLE_TEXT: &str = "a\0b\nc\u{200b}d\u{202e}e";
pub const VISIBLE_TEXT: &str = "abcde";
pub const VISIBLE_LINES: &str = "ab\ncde";
/// How a record's line of a description, of the names of the pictures an instrument's parts ask for and of the engine's
/// requests start, the file of a thread with no name, and the record's kind of file (`llamatron-helper record-window`).
pub const DESCRIPTION_ENTRY: &str = "described";
pub const PICTURE_NAMES_ENTRY: &str = "part_picture_names";
pub const REQUESTS_ENTRY: &str = "asked";
pub const UNNAMED: &str = "unnamed";
pub const RECORD_EXTENSION: &str = "jsonl";
/// A new song's name, which the tests' set has no song of.
pub const NEW_SONG: &str = "b side";
/// The file a new set is saved to, named without its suffix, which Save adds.
pub const NEW_SET_FILE: &str = "saved_new_set";
/// The file the test of Save's dim look saves a new set to, named without its suffix.
pub const DIM_SAVE_FILE: &str = "saved_while_dim";
/// The tests' set's track that plays a kit, the voice of it the tests choose, by its number from 1, and the name they
/// rename it to.
pub const KIT_TRACK: &str = "drums";
/// What the status says where a drum kit's pattern is put on a melodic track, and a melodic pattern on a drum voice's.
pub const KIT_ON_MELODIC_REFUSED: &str = "drum kit patterns cannot be applied to melodic tracks";
pub const MELODIC_ON_DRUM_VOICE_REFUSED: &str =
    "melodic patterns cannot be applied to drum voice tracks";
pub const CHOSEN_VOICE: usize = 3;
pub const RENAMED_VOICE: &str = "deep snare";
/// The tests' set's track whose instrument's Mod Matrix routes a lane, and the lane, by its place from 0, whose Source
/// the tests step onto a MIDI CC.
pub const MATRIX_TRACK: &str = "lead";
pub const MATRIX_LANE: usize = 1;
/// The scale types that the tests' step of a Roll borrows.
pub const BORROWED_SCALES: [&str; 4] = ["major", "minor", "harmonic_minor", "phrygian"];
/// The patterns of the clip's Patterns the user found a fault with (2026-12-19), "pattern-9, pattern-1, pattern-9,
/// foo": the pattern named twice, the one between and the one after.
pub const REPEATED_PATTERN: &str = "pattern-9";
pub const BETWEEN_PATTERN: &str = "pattern-1";
pub const AFTER_PATTERN: &str = "foo";
