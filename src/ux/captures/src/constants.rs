// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set the captures are made from, the screen they are read on, the keys that reach each page, and the marks the
//! tracker draws with that the reading looks for.

use llamatron_ux::description::sidebar::UiModeId;
use llamatron_ux::keys::constants::{DOWN, RIGHT, UP};

use crate::screens::UiScreenSize;

/// The set, from this crate's folder, and the screen it is drawn on: wide enough that no tab box hides a column, tall
/// enough that none hides a row.
/// What a page's captures say where the thread working them out stopped.
pub const THREAD_STOPPED: &str = "a thread working out a page's captures stopped";
pub const SCREEN: UiScreenSize = UiScreenSize { width: 240, height: 90 };
/// A pattern's screen: as many cells as its drawing has room for on the window's glass at 1280 by 800, so that its
/// piano roll and steps fit the glass, the tracker keeping the cursor in view in them as on its own screen.
pub const PATTERN_SCREEN: UiScreenSize = UiScreenSize { width: 100, height: 30 };
/// A pattern's steps: as wide as its screen, tall enough that the tracker draws every row of every section open, so
/// that none is cut off; the glass scrolls them.
pub const STEPS_SCREEN: UiScreenSize = UiScreenSize { width: PATTERN_SCREEN.width, height: 200 };
/// The splash's screen: narrower than the title card's letters drawn twice as wide, so that it draws each block of a
/// letter once, a dot of the glass to a block, and tall enough for their wave.
pub const SPLASH_SCREEN: UiScreenSize = UiScreenSize { width: 60, height: 15 };
/// The folder the set is copied into before it is opened, so that the example is never written, under the output.
pub const COPY_FOLDER: &str = "set";
/// The output's folder of pages and its file of the sidebar's lists, beside the extension of a written file.
pub const PAGES: &str = "pages";
pub const SIDEBAR: &str = "sidebar.json";
pub const JSON_EXTENSION: &str = "json";
/// The extension of a file being written, beside the file it then replaces whole.
pub const WRITING_EXTENSION: &str = "writing";

/// The main screen's keys of Arrange, the list pages and the set's page, by the tracker's own names.
pub const ARRANGE: &str = "a";
pub const PATTERNS: &str = "p";
pub const SONGS: &str = "s";
pub const SCALES: &str = "z";
pub const GROOVES: &str = "v";
pub const MIXERS: &str = "m";
pub const GENERATORS: &str = "g";
pub const DRAWS: &str = "d";
pub const SET_FILE: &str = "f";
/// Up to the sides, right to the Instrument side, down to its tabs: the Instrument side from a track's tabs.
pub const TO_INSTRUMENT: [&str; 3] = [UP, RIGHT, DOWN];
/// The most tabs a page is read for, past which its tabs are taken to go round.
pub const MOST_TABS: usize = 30;
/// The most presses a walk over a tab's fields, or over a picker's choices, makes before it stops.
pub const MOST_WALK_PRESSES: usize = 2000;

/// The line of a screen its caption stands on, and the first line under it.
pub const CAPTION_LINE: usize = 2;
pub const BODY_LINE: usize = 3;
/// The lines a page's sides may stand on.
pub const SIDES_LINES: std::ops::Range<usize> = 3..8;
/// The legend's rule: a line that starts with this many of the light rule's character.
pub const RULE_LENGTH: usize = 20;

/// The marks the tracker draws: its cursor, a value's picker, its toggles, its gauges' characters, its boxes'
/// characters (the light rule apart, which a column of a tab may draw), and the words before a value from above.
pub const CURSOR: char = '❯';
pub const DIALOG_EDGE: char = '┃';
pub const PICKER: char = '▾';
pub const TOGGLE_OFF: char = '□';
pub const TOGGLES_ON: [char; 2] = ['▣', '■'];
pub const GAUGE: &str = "▕▏░█▐▌";
pub const GAUGE_START: char = '▕';
pub const GAUGE_END: char = '▏';
pub const GAUGE_FULL: char = '█';
pub const GAUGE_CENTER: [char; 2] = ['▐', '▌'];
pub const BOXES: &str = "┌┐└┘├┤┬┴┼│╔╗╚╝║═╠╣╦╩╬╥╨╫╞╡╪";
pub const LIGHT_RULE: char = '─';
pub const TAB_EDGE: char = '│';
pub const CHOSEN_EDGE: char = '║';
pub const BOX_TOP: char = '┌';
pub const BOX_BOTTOM: char = '└';
pub const BOX_LEFT_EDGES: [char; 2] = ['│', '├'];
pub const FROM_ABOVE: &str = " (from ";
pub const OWN_EDITOR: (char, char) = ('[', ']');
pub const CAPTION_PARTS: &str = ": ";
/// A blank cell, as a character and as text; the space that joins a gauge to its reading, so that no gap is seen
/// between them; the run of blanks that parts a list page's columns; and what begins the mark of what uses a scale.
pub const BLANK: char = ' ';
pub const BLANK_TEXT: &str = " ";
pub const JOINING_BLANK: char = '\u{a0}';
pub const LIST_COLUMN_GAP: &str = "  ";
pub const USE_MARK: &str = " (";
/// A label's two edges, and the lines from a row of tabs to the first inside its box: the row and the box's top edge.
pub const EDGES: usize = 2;
pub const TAB_ROW_LINES: usize = 2;
/// The spaces that part a label from its value and a column from the next; fewer part words.
pub const GAP: usize = 3;
pub const COLUMN_GAP: usize = 4;
/// The cells a field's cursor mark stands in, before its label.
pub const MARK_CELLS: usize = 2;
/// How finely a gauge's place is kept: thousandths.
pub const GAUGE_GRAIN: f64 = 1000.0;
pub const HALF: f64 = 0.5;

/// A clip's tab of patterns: its title, its target past every other of the page's, and the rows its box shows.
pub const CLIP_PATTERNS_TAB: u32 = 9000;
pub const CLIP_BOX_ROWS: u32 = 4;
pub const PATTERNS_TITLE: &str = "Patterns";
pub const NEW_ROW: &str = "+ (New)";
/// The headings of the list pages' first columns, under which their rows stand.
pub const PATTERNS_HEADING: &str = "SELECT PATTERN";
pub const SONGS_HEADING: &str = "SELECT SONG";
pub const SCALES_HEADING: &str = "SELECT SCALE";
pub const GROOVES_HEADING: &str = "SELECT GROOVE";
pub const GENERATORS_HEADING: &str = "SELECT GENERATOR";
/// The Patterns page's tab that adds a group, which is no group.
pub const NEW_GROUP: &str = "+ New";
/// A draw section's row: its open or closed mark, a space, and its name of two letters ending in D.
pub const DRAW_MARKS: [char; 2] = ['+', '-'];
/// The mark of an open section, a draw section's or a pattern's steps'.
pub const OPEN_MARK: char = '-';
pub const DRAW_END: char = 'D';
pub const DRAW_NAME_CELLS: usize = 2;
/// The sidebar's modes, each its key on the tracker's main screen, its title and its name, in the sidebar's order;
/// their targets count from the first, the box their list is filtered by takes the one past the group's, and the
/// Patterns mode is shown first.
pub const MODES: [(&str, &str, UiModeId); 6] = [
    ("Z", "Scales", UiModeId::Scales),
    ("P", "Patterns", UiModeId::Patterns),
    ("D", "Draws", UiModeId::Draws),
    ("M", "Mixers", UiModeId::Mixers),
    ("G", "Generators", UiModeId::Generators),
    ("V", "Grooves", UiModeId::Grooves),
];
pub const FIRST_SHOWN_MODE: UiModeId = UiModeId::Patterns;
pub const FIRST_MODE_TARGET: u32 = 900;
pub const FILTER_TARGET: u32 = 929;
/// The page files' names: their kinds' words, and the mark that stands for anything but a letter or digit.
pub const TRACK_FILE: &str = "track";
pub const SCENE_FILE: &str = "scene";
pub const CLIP_FILE: &str = "clip";
pub const PATTERN_FILE: &str = "pattern";
pub const SONG_FILE: &str = "song";
pub const SCALE_FILE: &str = "scale";
pub const GROOVE_FILE: &str = "groove";
pub const MIXER_FILE: &str = "mixer";
pub const DRAW_FILE: &str = "draw";
pub const SET_FILE_NAME: &str = "set";
pub const NAME_JOIN: char = '_';
/// What parts the titles of a page's tabs where one is of no kind known, in the refusal that names them.
pub const TITLES_JOINED: &str = ", ";
pub const NAME_MARK: char = '-';
