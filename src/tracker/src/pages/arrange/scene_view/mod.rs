// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scene View: what one scene of Arrange
//! plays, every track's notes laid over each other in one read-only piano roll, inside an Inset Window over the page.
//!
//! Its first line says which view shows, as written or as played, which V switches, and the window's band says it too,
//! purple for written and blue for played; then what the scene plays with and where each value comes from; a legend of
//! the tracks in their colors; the chord heard on each beat and its numeral; the roll, a row for every key and the drums
//! in lanes at its foot; a sidebar of each track's details; and a line naming the notes under the cursor.
//!
//! The scene roll widget draws the roll; the view says what each column shows.

mod roll;
mod sidebar;

use std::cell::RefCell;

use llamatron_math::Rational;
use llamatron_names::midi::{MAX_MIDI_NUMBER, MIDDLE_C};
use llamatron_strings::texts::visualizers;

use self::roll::body_width;
use crate::keybindings::ArrangePage as ArrangeKeys;
use crate::keys::stepping::{stepped_place, Direction, Step};
use crate::music::scene_notes::{scene_notes, SceneNote, SceneNotes};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyTable};
use crate::widgets::geometry::Size;
use crate::widgets::panels::inset_window::InsetWindow;
use crate::widgets::viewport::ScrollingList;

/// What a cell shows where more tracks share it than one digit counts.
const MANY_TRACKS_MARK: char = '+';

/// Each column of the roll is a sixteenth, drawn as many cells wide as the zoom, from FEWEST_CELLS to MOST_CELLS.
const COLUMNS_PER_WHOLE: i128 = 16;
const START_CELLS: usize = 3;
const FEWEST_CELLS: usize = 1;
const MOST_CELLS: usize = 5;

/// The labels at the left: an octave's name along its C, and a played key's name from NOTE_LABEL_COLUMN.
const LABEL_COLUMNS: usize = 8;
const NOTE_LABEL_COLUMN: usize = 4;

/// The lines above the roll's body, the chord lines at the top of the body, and the line under it.
const LINES_ABOVE: usize = 3;
const CHORD_LINES: usize = 2;
const LINES_BELOW: usize = 1;

/// The sidebar of the tracks' details, and how far [ and ] scroll it.
const SIDEBAR_COLUMNS: usize = 28;
const SIDEBAR_SCROLL: i64 = 6;

/// The keys shown beyond the highest and lowest notes, and the fewest shown.
const MARGIN_KEYS: i64 = 2;
const FEWEST_KEYS: i64 = 24;
const LOWEST_PITCH: i64 = 0;

/// The views a scene is shown in, as written and as played.
const VIEWS: usize = 2;

/// What the cells are drawn with.
const NOTE_CHARACTER: char = '█';
const OVERLAP_CHARACTER: char = 'X';
const READING_CHARACTER: char = '░';

/// The colors: a count of three tracks or more in black, the lines and labels dim, and the band purple while the view is
/// as written and the splash's blue while it is as played.
const COUNT_COLOR: (u8, u8, u8) = (0, 0, 0);
const LINE_COLOR: (u8, u8, u8) = (80, 80, 100);
const LABEL_COLOR: (u8, u8, u8) = (150, 150, 170);
const NOTE_LABEL_COLOR: (u8, u8, u8) = (210, 210, 225);
const WRITTEN_COLOR: (u8, u8, u8) = (150, 80, 230);
const PLAYED_COLOR: (u8, u8, u8) = (60, 120, 255);

/// The tracks' colors: the drum tracks take the warm ones and the others the cool ones.
const WARM_COLORS: [(u8, u8, u8); 10] = [
    (255, 0, 0),
    (255, 128, 0),
    (255, 255, 0),
    (255, 255, 255),
    (255, 64, 64),
    (255, 192, 0),
    (255, 0, 128),
    (140, 0, 0),
    (140, 70, 0),
    (140, 140, 0),
];

const COOL_COLORS: [(u8, u8, u8); 11] = [
    (0, 255, 0),
    (170, 0, 255),
    (0, 128, 255),
    (0, 255, 255),
    (255, 0, 255),
    (90, 90, 255),
    (0, 140, 140),
    (95, 0, 140),
    (0, 255, 128),
    (128, 255, 0),
    (0, 140, 0),
];

const CAPTION_STYLE: &str = "bold reverse";
const CURSOR_STYLE: &str = "bold reverse";

/// Which drum lane each General MIDI drum note goes in, counted from the bottom: kick, snare, hats, toms, cymbal, other.
const DRUM_LANES: [(i64, usize); 22] = [
    (35, 0),
    (36, 0),
    (37, 1),
    (38, 1),
    (39, 1),
    (40, 1),
    (42, 2),
    (44, 2),
    (46, 2),
    (41, 3),
    (43, 3),
    (45, 3),
    (47, 3),
    (48, 3),
    (50, 3),
    (49, 4),
    (51, 4),
    (52, 4),
    (53, 4),
    (55, 4),
    (57, 4),
    (59, 4),
];

const OTHER_LANE: usize = 5;

/// A row of the roll: a key by its MIDI pitch, or a drum lane by its place from the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SceneRollRow {
    Key(i64),
    Lane(usize),
}

/// The lane of the drum lanes a drum note goes in, counted from the bottom.
fn drum_lane(pitch: i64) -> usize {
    DRUM_LANES
        .iter()
        .find(|(found, _)| *found == pitch)
        .map_or(OTHER_LANE, |(_, lane)| *lane)
}

/// The row a note is drawn on.
fn row_of(note: &SceneNote) -> SceneRollRow {
    if note.drum {
        SceneRollRow::Lane(drum_lane(note.pitch))
    } else {
        SceneRollRow::Key(note.pitch)
    }
}

/// The sixteenth a time falls in, counted from the scene's start.
fn sixteenth(time: Rational) -> i64 {
    (time * Rational::whole(COLUMNS_PER_WHOLE)).floor() as i64
}

/// A scene's notes worked out, or why the scene cannot be played.
type SceneNotesResult = Result<std::rc::Rc<SceneNotes>, String>;

/// The room the roll is drawn in: the sixteenths across, and the rows down, the drum lanes among them.
#[derive(Clone, Copy)]
struct RollRoom {
    columns: i64,
    rows: usize,
}

/// One column of one row of the roll: the row, the sixteenth, how many sixteenths a bar takes, and whether the row
/// holds the cursor.
#[derive(Clone, Copy)]
struct SceneRollCell {
    key: SceneRollRow,
    column: i64,
    bar_columns: i64,
    on_cursor_row: bool,
}

/// One scene's notes in a read-only roll inside an Inset Window, as written or as played, with a cursor the arrows move,
/// How Scene View's Inset Window is laid over the screen: the screen's size, the window's title, and the closing key's
/// name shown in its bottom corner.
#[derive(Clone, Copy)]
pub struct InsetDrawn<'a> {
    pub size: Size,
    pub title: &'a str,
    pub closing: &'a str,
}

/// a zoom and a sidebar of each track's details.
pub struct SceneView {
    index: usize,
    written: bool,
    /// The scene's notes, as written and as played, worked out the first time each view shows, since nothing changes
    /// while the window is open.
    cached: RefCell<[Option<SceneNotesResult>; VIEWS]>,
    column: i64,
    row: usize,
    left: i64,
    top: usize,
    zoom: usize,
    side_top: usize,
    /// Whether the window stays open: its ESC closes it, and Arrange lets it go.
    open: bool,
}

/// Scene View's keys: its close, cursor, bars, played or written view, zoom and sidebar.
pub(crate) static KEYS: KeyTable<SceneView> = KeyTable {
    class: &ArrangeKeys::CLASS,
    table: &[
        KeyEntry {
            binding: &ArrangeKeys::ESCAPE_INSET,
            when: always,
            action: |view, _, _| view.open = false,
        },
        KeyEntry {
            binding: &ArrangeKeys::INSET_MOVE,
            when: always,
            action: |view, app, press| view.move_cursor(app, press.key),
        },
        KeyEntry {
            binding: &ArrangeKeys::INSET_BARS,
            when: always,
            action: |view, app, press| view.jump_bar(app, press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &ArrangeKeys::TO_PLAYED,
            when: |view, _| view.written,
            action: |view, app, _| view.switch(app),
        },
        KeyEntry {
            binding: &ArrangeKeys::TO_WRITTEN,
            when: |view, _| !view.written,
            action: |view, app, _| view.switch(app),
        },
        KeyEntry {
            binding: &ArrangeKeys::INSET_ZOOM,
            when: always,
            action: |view, _, press| view.zoom_by(press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &ArrangeKeys::INSET_SCROLL,
            when: always,
            action: |view, _, press| view.scroll_sidebar(press.item.step_of(press.key)),
        },
    ],
};

impl SceneView {
    /// Scene View on a scene, its cursor on the scene's first note.
    pub fn new(app: &App, index: usize) -> SceneView {
        let mut view = SceneView {
            index,
            written: true,
            cached: RefCell::new([None, None]),
            column: 0,
            row: 0,
            left: 0,
            top: 0,
            zoom: START_CELLS,
            side_top: 0,
            open: true,
        };
        view.place_cursor(app);
        view
    }

    /// Whether the window stays open, which its ESC ends.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The place of the scene it shows.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Show the other view, keeping the cursor where it is in time.
    pub fn switch(&mut self, app: &App) {
        self.written = !self.written;
        let count = self.rows(app).len();
        self.row = self.row.min(count.saturating_sub(1));
    }

    /// Move the cursor to the start of the next bar, or back to the start of its bar or the one before.
    pub fn jump_bar(&mut self, app: &App, step: Step) {
        let bar = self
            .notes(app)
            .ok()
            .map_or(COLUMNS_PER_WHOLE as i64, |notes| {
                sixteenth(notes.bar).max(1)
            });
        if step == Step::Forward {
            self.column = ((self.column / bar + 1) * bar).min(self.columns(app) - 1);
        } else {
            let within = self.column % bar;
            self.column = (self.column - if within != 0 { within } else { bar }).max(0);
        }
    }

    /// Draw each sixteenth a cell narrower or wider.
    pub fn zoom_by(&mut self, step: Step) {
        let zoom = self.zoom as i64 + step.offset();
        self.zoom = zoom.clamp(FEWEST_CELLS as i64, MOST_CELLS as i64) as usize;
    }

    /// Scroll the sidebar of the tracks' details up or down.
    pub fn scroll_sidebar(&mut self, step: Step) {
        let top = self.side_top as i64 + step.offset() * SIDEBAR_SCROLL;
        self.side_top = top.max(0) as usize;
    }

    /// Move the cursor a sixteenth left or right, or a row up or down, stopping at the edges.
    pub fn move_cursor(&mut self, app: &App, key: &str) {
        let Some(direction) = Direction::of_key(key) else {
            return;
        };
        if direction.is_vertical() {
            let count = self.rows(app).len();
            let row = stepped_place(self.row, count, direction.step());
            self.row = row;
        } else {
            let column = self.column + direction.step().offset();
            self.column = column.min(self.columns(app) - 1).max(0);
        }
    }

    /// The scene's notes in the view showing, or why the scene cannot be played.
    fn notes(&self, app: &App) -> Result<std::rc::Rc<SceneNotes>, String> {
        let place = usize::from(!self.written);
        if let Some(found) = &self.cached.borrow()[place] {
            return found.clone();
        }
        let song = app.document.current_song_name();
        let found = scene_notes(app.document.setlist(), song, self.index, self.written, None)
            .map(std::rc::Rc::new);
        self.cached.borrow_mut()[place] = Some(found.clone());
        found
    }

    /// What each row of the roll stands for, top first: every key from above the highest note to below the lowest, then a
    /// lane for each kind of drum when a drum plays.
    fn rows(&self, app: &App) -> Vec<SceneRollRow> {
        let notes = self.notes(app).ok();
        let pitches: Vec<i64> = notes
            .iter()
            .flat_map(|notes| notes.notes.iter())
            .filter(|note| !note.drum)
            .map(|note| note.pitch)
            .collect();
        let mut high =
            (pitches.iter().copied().max().unwrap_or(MIDDLE_C) + MARGIN_KEYS).min(MAX_MIDI_NUMBER);
        let mut low =
            (pitches.iter().copied().min().unwrap_or(MIDDLE_C) - MARGIN_KEYS).max(LOWEST_PITCH);
        while high - low + 1 < FEWEST_KEYS {
            high = (high + 1).min(MAX_MIDI_NUMBER);
            low = (low - 1).max(LOWEST_PITCH);
        }
        let mut rows: Vec<SceneRollRow> = (low..=high).rev().map(SceneRollRow::Key).collect();
        rows.extend(self.lanes(app));
        rows
    }

    /// The drum lanes, top first, when a drum plays in the scene.
    fn lanes(&self, app: &App) -> Vec<SceneRollRow> {
        let drums = self
            .notes(app)
            .ok()
            .is_some_and(|notes| notes.notes.iter().any(|note| note.drum));
        if !drums {
            return Vec::new();
        }
        (0..visualizers::MSG_PIANO_ROLL_DRUM_LANES.len())
            .rev()
            .map(SceneRollRow::Lane)
            .collect()
    }

    /// How many columns of sixteenths the scene lasts.
    fn columns(&self, app: &App) -> i64 {
        self.notes(app)
            .ok()
            .map_or(1, |notes| sixteenth(notes.length).max(1))
    }

    /// Put the cursor on the scene's first note, its row on that note's key.
    fn place_cursor(&mut self, app: &App) {
        let Ok(notes) = self.notes(app) else { return };
        let mut first: Option<&SceneNote> = None;
        for note in notes.notes.iter().filter(|note| !note.drum) {
            if first.is_none_or(|held| note.start < held.start) {
                first = Some(note);
            }
        }
        let Some(first) = first else { return };
        self.column = sixteenth(first.start);
        let row = self
            .rows(app)
            .iter()
            .position(|row| *row == SceneRollRow::Key(first.pitch))
            .unwrap_or(0);
        self.row = row;
    }

    /// The room the roll has inside a window's view: the sixteenths across at the zoom, and the rows under the chords.
    fn roll_room(&self, view: Size) -> RollRoom {
        let body_height = view
            .height
            .saturating_sub(LINES_ABOVE + LINES_BELOW)
            .max(CHORD_LINES + 1);
        RollRoom {
            columns: ((body_width(view.width) - LABEL_COLUMNS) / self.zoom).max(1) as i64,
            rows: body_height.saturating_sub(CHORD_LINES).max(1),
        }
    }

    /// Scroll the roll to keep the cursor in sight in the window a screen of a size gives the view, and keep the
    /// sidebar within its lines.
    pub fn lay_out(&mut self, app: &App, screen: Size) {
        if let Some(view) = InsetWindow::inner_size(screen) {
            let room = self.roll_room(view);
            self.scroll(app, room.columns, room.rows);
            let hidden = self.sidebar_lines(app).len();
            let hidden = hidden.saturating_sub(self.body_height(app, room));
            self.side_top = self.side_top.min(hidden);
        }
    }

    /// The lines the chords and the roll take in a room: the chords, the keys that show, and the drum lanes.
    fn body_height(&self, app: &App, room: RollRoom) -> usize {
        let lanes = self.lanes(app).len();
        let keys = self.rows(app).len() - lanes;
        let key_rows = room.rows.saturating_sub(lanes).max(1);
        CHORD_LINES + keys.saturating_sub(self.top).min(key_rows) + lanes
    }

    /// Keep the cursor's column and row in the window of the roll that shows, the drum lanes always at its foot.
    fn scroll(&mut self, app: &App, sixteenths: i64, roll_height: usize) {
        let first_showing_cursor = self.column - sixteenths + 1;
        self.left = self.left.max(first_showing_cursor).min(self.column);
        let lanes = self.lanes(app).len();
        let keys = self.rows(app).len() - lanes;
        let key_rows = roll_height.saturating_sub(lanes).max(1);
        let cursor_key = if self.row < keys { self.row } else { self.top };
        let window = ScrollingList {
            item_count: keys,
            visible_count: key_rows,
            previous_first: self.top,
            cursor: cursor_key,
        };
        self.top = window.visible_items().start;
    }
}
