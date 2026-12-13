// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scene View, a window over Arrange that shows every track's notes in one scene, as written or as played.

mod roll;
mod sidebar;

use std::cell::RefCell;

use llamatron_math::Rational;
use llamatron_midi::{MAX_MIDI_NUMBER, MIDDLE_C};
use llamatron_session::music::scene_notes::{
    scene_notes, SceneNote, SceneNotes, SceneNotesRequest,
};
use llamatron_strings::text::visualizers;

use self::roll::body_width;
use crate::keybindings::ArrangePage as ArrangeKeys;
use crate::keys::stepping::{stepped_place, ArrowDirection, StepWay};
use crate::page_core::key_table::{always, KeyEntry, KeyTable};
use crate::prelude::*;
use crate::widgets::geometry::Size;
use crate::widgets::panels::inset_window::InsetWindow;
use crate::widgets::viewport::ScrollingList;

const MANY_TRACKS_MARK: char = '+';

/// Each column is a sixteenth note.
const COLUMNS_PER_WHOLE: i128 = 16;
const START_CELLS: usize = 3;
const MIN_CELLS: usize = 1;
const MAX_CELLS: usize = 5;

const LABEL_COLUMNS: usize = 8;
const NOTE_LABEL_COLUMN: usize = 4;

const LINES_ABOVE: usize = 3;
const CHORD_LINES: usize = 2;
const LINES_BELOW: usize = 1;

const SIDEBAR_COLUMNS: usize = 28;
const SIDEBAR_SCROLL: i64 = 6;

const MARGIN_KEYS: i64 = 2;
const MIN_KEYS: i64 = 24;
const LOWEST_PITCH: i64 = 0;

const VIEWS: usize = 2;

const NOTE_CHARACTER: char = '█';
const OVERLAP_CHARACTER: char = 'X';
const READING_CHARACTER: char = '░';

const COUNT_COLOR: (u8, u8, u8) = (0, 0, 0);
const LINE_COLOR: (u8, u8, u8) = (80, 80, 100);
const LABEL_COLOR: (u8, u8, u8) = (150, 150, 170);
const NOTE_LABEL_COLOR: (u8, u8, u8) = (210, 210, 225);
const WRITTEN_COLOR: (u8, u8, u8) = (150, 80, 230);
const PLAYED_COLOR: (u8, u8, u8) = (60, 120, 255);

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

/// The lane of each General MIDI drum note, counted from the bottom.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SceneRollRow {
    Key(i64),
    Lane(usize),
}

fn drum_lane(pitch: i64) -> usize {
    DRUM_LANES.iter().find(|(found, _)| *found == pitch).map_or(OTHER_LANE, |(_, lane)| *lane)
}

fn row_of(note: &SceneNote) -> SceneRollRow {
    if note.drum {
        SceneRollRow::Lane(drum_lane(note.pitch))
    } else {
        SceneRollRow::Key(note.pitch)
    }
}

fn sixteenth(time: Rational) -> i64 {
    (time * Rational::whole(COLUMNS_PER_WHOLE)).floor() as i64
}

type SceneNotesResult = Result<std::rc::Rc<SceneNotes>, String>;

#[derive(Clone, Copy)]
struct RollSize {
    columns: i64,
    rows: usize,
}

#[derive(Clone, Copy)]
struct SceneRollCell {
    key: SceneRollRow,
    column: i64,
    bar_columns: i64,
    on_cursor_row: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct InsetFrame<'a> {
    pub(crate) size: Size,
    pub(crate) title: &'a str,
    pub(crate) closing: &'a str,
}

pub(crate) struct SceneView {
    index: usize,
    written: bool,
    cached: RefCell<[Option<SceneNotesResult>; VIEWS]>,
    column: i64,
    row: usize,
    left: i64,
    top: usize,
    zoom: usize,
    sidebar_top: usize,
    open: bool,
}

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
    pub(crate) fn new(app: &App, index: usize) -> SceneView {
        let mut view = SceneView {
            index,
            written: true,
            cached: RefCell::new([None, None]),
            column: 0,
            row: 0,
            left: 0,
            top: 0,
            zoom: START_CELLS,
            sidebar_top: 0,
            open: true,
        };
        view.place_cursor(app);
        view
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn index(&self) -> usize {
        self.index
    }

    pub(crate) fn switch(&mut self, app: &App) {
        self.written = !self.written;
        let count = self.rows(app).len();
        self.row = self.row.min(count.saturating_sub(1));
    }

    pub(crate) fn jump_bar(&mut self, app: &App, step: StepWay) {
        let bar = self
            .notes(app)
            .ok()
            .map_or(COLUMNS_PER_WHOLE as i64, |notes| sixteenth(notes.bar).max(1));
        if step == StepWay::Forward {
            self.column = ((self.column / bar + 1) * bar).min(self.columns(app) - 1);
        } else {
            let within = self.column % bar;
            self.column = (self.column - if within != 0 { within } else { bar }).max(0);
        }
    }

    pub(crate) fn zoom_by(&mut self, step: StepWay) {
        let zoom = self.zoom as i64 + step.offset();
        self.zoom = zoom.clamp(MIN_CELLS as i64, MAX_CELLS as i64) as usize;
    }

    pub(crate) fn scroll_sidebar(&mut self, step: StepWay) {
        let top = self.sidebar_top as i64 + step.offset() * SIDEBAR_SCROLL;
        self.sidebar_top = top.max(0) as usize;
    }

    pub(crate) fn move_cursor(&mut self, app: &App, key: &str) {
        let Some(direction) = ArrowDirection::of_key(key) else {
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

    fn notes(&self, app: &App) -> Result<std::rc::Rc<SceneNotes>, String> {
        let place = usize::from(!self.written);
        if let Some(found) = &self.cached.borrow()[place] {
            return found.clone();
        }
        let request = SceneNotesRequest {
            song_name: app.session.document.current_song_name(),
            index: self.index,
            written: self.written,
            seed: None,
        };
        let found = scene_notes(app.session.document.setlist(), request).map(std::rc::Rc::new);
        self.cached.borrow_mut()[place] = Some(found.clone());
        found
    }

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
        while high - low + 1 < MIN_KEYS {
            high = (high + 1).min(MAX_MIDI_NUMBER);
            low = (low - 1).max(LOWEST_PITCH);
        }
        let mut rows: Vec<SceneRollRow> = (low..=high).rev().map(SceneRollRow::Key).collect();
        rows.extend(self.lanes(app));
        rows
    }

    fn lanes(&self, app: &App) -> Vec<SceneRollRow> {
        let drums =
            self.notes(app).ok().is_some_and(|notes| notes.notes.iter().any(|note| note.drum));
        if !drums {
            return Vec::new();
        }
        (0..visualizers::MSG_PIANO_ROLL_DRUM_LANES.len()).rev().map(SceneRollRow::Lane).collect()
    }

    fn columns(&self, app: &App) -> i64 {
        self.notes(app).ok().map_or(1, |notes| sixteenth(notes.length).max(1))
    }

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

    fn roll_size(&self, view: Size) -> RollSize {
        let body_height =
            view.height.saturating_sub(LINES_ABOVE + LINES_BELOW).max(CHORD_LINES + 1);
        RollSize {
            columns: ((body_width(view.width) - LABEL_COLUMNS) / self.zoom).max(1) as i64,
            rows: body_height.saturating_sub(CHORD_LINES).max(1),
        }
    }

    pub(crate) fn lay_out(&mut self, app: &App, screen: Size) {
        if let Some(view) = InsetWindow::inner_size(screen) {
            let room = self.roll_size(view);
            self.scroll(app, room.columns, room.rows);
            let hidden = self.sidebar_lines(app).len();
            let hidden = hidden.saturating_sub(self.body_height(app, room));
            self.sidebar_top = self.sidebar_top.min(hidden);
        }
    }

    fn body_height(&self, app: &App, room: RollSize) -> usize {
        let lanes = self.lanes(app).len();
        let keys = self.rows(app).len() - lanes;
        let key_rows = room.rows.saturating_sub(lanes).max(1);
        CHORD_LINES + keys.saturating_sub(self.top).min(key_rows) + lanes
    }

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
