// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange, the grid of a song's scenes and tracks.

mod clip_cells;
mod clipboard;
mod cursor;
mod drawing;
mod edits;
mod fitting;
mod grid_cursor;
mod headings;
mod key_table;
mod mute_solo;
mod picking;
mod playing;
mod scene_edits;
mod track_edits;
mod visualizer;

pub use edits::new_pattern_steps;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::scene;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_strings::{messages, names};
pub use playing::play_through;

use self::grid_cursor::ArrangeGridCursor;
use crate::constants::pages;
use crate::dialogs::{PickerDialog, PickerOption};
use crate::fields::field_page::FieldPage;
use crate::keybindings::{ArrangePage as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::music::lengths::Lengths;
use crate::page_core::key_table::KeyPress;
use crate::page_core::page::{
    body_room, Animated, HasKeyClass, Identity, Keyed, Page, PageImage, ReportedTime,
};
use crate::pages::arrange::clip_page::ClipPage;
use crate::pages::arrange::details::{details_layout, CellPadding, CellPlace, DetailsLayout};
use crate::pages::arrange::scene_view::{self, InsetFrame, SceneView};
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::pages::pattern::open_clip_pattern;
use crate::prelude::*;
use crate::screen::text::cell_width;
use crate::screen::themes::Color;
use crate::visualizers;
use crate::visualizers::showing::RunningVisualizer;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;

/// A column after the scene names: a track, or the + that ends the main tracks or the drum tracks.
#[derive(Clone, PartialEq, Eq, Debug)]
enum ArrangeColumn {
    Track(String),
    Add { drum: bool },
}

const SCENE_WIDTH: usize = 25;
const CELL_WIDTH: usize = 13;
const ADD_WIDTH: usize = 1;
const SCENE_FRAME_RIGHT: usize = SCENE_WIDTH - 2;
const SCENE_LABEL_COLUMN: usize = 1;
const SCENE_LABEL_WIDTH: usize = SCENE_WIDTH - 3;
const SCENE_BAR_COLUMN: usize = 3;
const PLAY_BUTTON_WIDTH: usize = 2;
const SOUNDING_MARK_WIDTH: usize = 2;

const MARK_WIDTH: usize = 2;
const HEADER_LINES: usize = 4;
const SCENE_LINES: usize = 5;
const LINES_UNDER_A_SCENE: usize = 2;

const FRAME_SIDES: usize = 2;
const BAR_LINE: usize = 2;
const FIRST_TRACK_DETAIL_LINE: usize = 2;
const LINES_UNDER_A_TRACK: usize = 2;
const LINES_UNDER_THE_NAMES: usize = 3;
const FRAME_MARGIN: usize = 2;
const COLUMN_EXTRA: usize = 2 * FRAME_MARGIN + 1;

const CELL_PADDING: CellPadding = CellPadding {
    min_width: CELL_WIDTH,
    name_padding: 2,
    detail_padding: 2 + PLAY_BUTTON_WIDTH,
    track_name_padding: 2 + SOUNDING_MARK_WIDTH,
};

const DETAIL_INDENT: usize = 1 + PLAY_BUTTON_WIDTH;
const TRACK_DETAIL_INDENT: usize = 1;

const FIRST_DETAIL_LINE: usize = 3;

const SCENE_DETAIL_WIDTH: usize = SCENE_WIDTH - SCENE_BAR_COLUMN - 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CutTarget {
    Scene,
    Track,
    Clip,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CutClipboard {
    what: CutTarget,
    row: usize,
    track: String,
}

#[derive(Clone, Copy)]
struct ArrangeGridDrawing<'a> {
    app: &'a App,
    layout: Option<&'a DetailsLayout>,
    lengths: &'a Lengths,
    window: (usize, usize),
}

pub struct ArrangePage {
    inset: Option<SceneView>,
    copied: Option<ClipSlot>,
    locked: bool,
    picked: Option<usize>,
    opened: Option<CellPlace>,
    cut: Option<CutClipboard>,
    cursor: ArrangeGridCursor,
    top: usize,
    left: usize,
    visualizer: std::cell::RefCell<Option<RunningVisualizer>>,
}

const CLIP_AREA_LEFT: usize = SCENE_WIDTH + 1;

impl Default for ArrangePage {
    fn default() -> Self {
        ArrangePage::new()
    }
}

/// Cuts a name that is too long, and ends it with an ellipsis.
pub fn shown_name(name: &str) -> String {
    let most = MAX_NAME_LENGTH as usize;
    if cell_width(name) <= most {
        return name.to_string();
    }
    let cut: String = name.chars().take(most - 1).collect();
    format!("{cut}{}", marks::MSG_NAME_CUT)
}

pub fn scene_name(scene: &Scene, index: usize) -> String {
    scene
        .own(&scene::NAME)
        .unwrap_or_else(|| named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, (index + 1).into())]))
}

impl ArrangePage {
    fn cursor_place(&self, app: &App) -> String {
        let kind = if self.on_corner() {
            pages::CORNER
        } else if self.plus_under_cursor(app) == Some(false) {
            "track plus"
        } else if self.plus_under_cursor(app) == Some(true) {
            "drum track plus"
        } else if self.on_header() {
            file_format::FileLayout::TRACK
        } else if self.on_scene_name() {
            problem_keys::SCENE
        } else if self.cursor_clip(app).is_some() {
            problem_keys::CLIP
        } else {
            pages::EMPTY
        };
        kind.to_string()
    }

    fn open_track_settings(&self, app: &mut App) {
        let Some(name) = self.cursor_track(app) else {
            return;
        };
        let side = app.session.track_side;
        let page = track_page(app, &name, side, SideCursor::InSide);
        app.show_page(page);
    }

    fn scene_index(&self) -> usize {
        self.cursor.scene().unwrap_or(0)
    }

    fn open_clip_pattern(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let Some(clip) = self.cursor_clip(app) else {
            return;
        };
        let mut names = Vec::new();
        for name in clip.get(&clip::PATTERNS) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let crumbs = self.crumbs(app);
        if let [name] = &names[..] {
            app.show_page(open_clip_pattern(name, crumbs, &track));
            return;
        }
        let first = 0;
        let dialog = PickerDialog::running(
            messages::MSG_JUMP_TO_PATTERN_TITLE,
            PickerOption::names(&names),
            first,
            move |app: &mut App, name: &String| {
                app.show_page(open_clip_pattern(name, crumbs.clone(), &track));
            },
        );
        app.show_dialog(Box::new(dialog));
    }

    fn toggle_details(&mut self, app: &mut App) {
        app.session.shows_arrange_details = !app.session.shows_arrange_details;
        self.stop_picking();
        self.top = 0;
        self.left = 0;
    }

    fn copy_clip(&mut self, app: &mut App) {
        self.copied = self.cursor_clip(app).cloned();
        app.say(messages::MSG_COPIED_CLIP);
    }

    fn open_clip_settings(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let page = ClipPage::new(self.scene_index(), track);
        app.show_page(Box::new(FieldPage::new(page)));
    }

    pub fn new() -> ArrangePage {
        ArrangePage {
            inset: None,
            copied: None,
            locked: false,
            picked: None,
            opened: None,
            cut: None,
            cursor: ArrangeGridCursor::on_name_of_scene(0),
            top: 0,
            left: 0,
            visualizer: std::cell::RefCell::new(None),
        }
    }

    fn real_time_on(app: &App) -> bool {
        app.document.song().plays_in_real_time()
    }

    fn change_song(app: &mut App, change: impl FnOnce(&mut Song)) {
        let name = app.document.current_song_name().to_string();
        app.document.change_set(|setlist| {
            if let Some(song) = setlist.song_mut(&name) {
                change(song);
            }
        });
    }

    fn shows_details(app: &App) -> bool {
        app.session.shows_arrange_details
    }

    fn shows_any_details(&self, app: &App) -> bool {
        Self::shows_details(app) || self.opened.is_some()
    }

    fn layout(&self, app: &App) -> Option<DetailsLayout> {
        self.shows_any_details(app).then(|| details_layout(app, &CELL_PADDING))
    }

    fn is_cell_open(&self, app: &App, cell: &CellPlace) -> bool {
        Self::shows_details(app) || self.opened.as_ref() == Some(cell)
    }

    fn cursor_cell(&self, app: &App) -> Option<CellPlace> {
        let Some(row) = self.cursor.scene() else {
            return if self.on_corner() {
                None
            } else {
                self.cursor_track(app).map(CellPlace::Track)
            };
        };
        if self.on_scene_name() {
            return Some(CellPlace::Scene(row));
        }
        let track = self.cursor_track(app)?;
        Self::clip(app, row, &track).map(|_| CellPlace::Clip(row, track.clone()))
    }
}

impl HasKeyClass for ArrangePage {
    fn name(&self) -> &'static str {
        "ArrangePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for ArrangePage {
    fn lay_out(&mut self, app: &App, screen: Size) {
        self.clamp(app);
        let held = self.layout(app);
        let layout = held.as_ref();
        let room = body_room(&*self, app, screen.width, screen.height);
        self.scroll_tracks(app, layout, screen.width);
        self.scroll_scenes(app, layout, room);
        if let Some(view) = &mut self.inset {
            view.lay_out(app, screen);
        }
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if let Some(view) = &self.inset {
            return scene_view::KEYS.keys(view, app);
        }
        self.key_table(app).keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(view) = &mut self.inset {
            press_in_scene_view(view, app, item, key);
            self.inset.take_if(|view| !view.is_open());
            return;
        }
        if let Some(act) = self.key_table(app).action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Identity for ArrangePage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::ARRANGE.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        None
    }

    fn duration(&self, app: &App) -> ReportedTime {
        if let Some(playing) = app.transport.playing_clock() {
            return ReportedTime::Clock(playing);
        }
        ReportedTime::Seconds(
            Lengths::estimate(app.document.setlist(), app.document.song()).song_seconds(),
        )
    }
}

impl Animated for ArrangePage {
    fn frame_interval(&self) -> Option<std::time::Duration> {
        self.shows_visualizer().then_some(visualizers::showing::FRAME_INTERVAL)
    }

    fn launch_visualizer(&self, app: &App, mode: &str) {
        self.show_visualizer(app, mode);
    }
}

impl Page for ArrangePage {
    fn go_to_row(&mut self, _app: &App, row: &str) {
        self.put_cursor_at(row);
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> PageImage {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        PageImage { lines: self.body_lines(app, width, height), map }
    }

    fn animated(&self) -> Option<&dyn Animated> {
        Some(self)
    }

    fn over_screen(&self, app: &App, screen: Vec<Text>, size: Size) -> Vec<Text> {
        if let Some(frame) = self.take_frame(app, size) {
            return frame;
        }
        let Some(inset) = &self.inset else {
            return screen;
        };
        let index = inset.index();
        let title = named(
            marks::MSG_SCENE_VIEW_TITLE,
            &[(
                fill::SCENE,
                scene_name(&app.document.song().scenes()[index], index).as_str().into(),
            )],
        );
        let closing = named(
            marks::MSG_SCENE_VIEW_CLOSING,
            &[
                (fill::KEY, Keys::ESCAPE_INSET.name.into()),
                (fill::WHAT, Keys::ESCAPE_INSET.what.into()),
            ],
        );
        let drawn = InsetFrame { size, title: &title, closing: &closing };
        inset.drawn_over(app, screen, &drawn)
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}

fn press_in_scene_view(view: &mut SceneView, app: &mut App, item: &KeyItem, key: &str) {
    if let Some(act) = scene_view::KEYS.action_for(item) {
        act(view, app, &KeyPress { item, key });
    }
}

fn move_scene_to(song: &mut Song, from: usize, to: usize) {
    let mut at = from;
    while at != to {
        let step = if to > at { 1 } else { -1 };
        song.move_scene(at, step);
        at = (at as i64 + step) as usize;
    }
}

#[cfg(test)]
mod tests;
