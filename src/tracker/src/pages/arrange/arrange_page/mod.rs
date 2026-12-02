// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange: the current song's scenes down and tracks
//! across, each clip with its pattern and a bar as long as it plays, the cursor's cell in a double-lined frame, and the
//! keys of what the cursor is on; its details view, Move mode, and Scene View (scene_view.rs) over the page.
//!
//! The Arrange grid widget draws the grid; the page says what each line's pieces hold.

mod clip_cells;
mod clipboard;
mod cursor;
mod drawing;
mod edits;
mod fitting;
mod headings;
mod key_table;
mod mute_solo;
mod picking;
mod playing;
mod scene_edits;
mod track_edits;
mod visualizer;

pub use edits::new_pattern_steps;
use llamatron_model::objects::song::{ClipSlot, Scene, Song};
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::{file_format, fill, page_names, problem_keys};
use llamatron_strings::{labels, marks, messages, named, names};
pub use playing::play_through;

use crate::fields::field_page::FieldPage;
use crate::keybindings::{ArrangePage as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::music::lengths::Lengths;
use crate::page_core::app::App;
use crate::page_core::key_table::KeyPress;
use crate::page_core::page::{body_room, Animated, Drawn, Duration, Identity, Keyed, Named, Page};
use crate::pages::arrange::clip_page::ClipPage;
use crate::pages::arrange::details::{details_layout, CellPlace, DetailsLayout, Rooms};
use crate::pages::arrange::scene_view::{self, InsetDrawn, SceneView};
use crate::pages::arrange::track_editor::TrackEditor;
use crate::screen::text::{cell_width, Text};
use crate::screen::themes::Color;
use crate::visualizers::showing::Showing;
use crate::visualizers::{self};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;

const HEADER_ROW: i64 = -1;
const SCENE_COLUMN: usize = 0;
const FIRST_TRACK_COLUMN: usize = 1;

/// What a column of Arrange after the scene names holds: a track, or the + that adds a track of its kind at the end of its
/// group.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Place {
    Track(String),
    Add { drum: bool },
}

const SCENE_WIDTH: usize = 25;
const CELL_WIDTH: usize = 13;
const SCENE_FRAME_RIGHT: usize = SCENE_WIDTH - 2;
const SCENE_LABEL_COLUMN: usize = 1;
const SCENE_LABEL_WIDTH: usize = SCENE_WIDTH - 3;
const SCENE_BAR_COLUMN: usize = 3;
const PLAY_BUTTON_WIDTH: usize = 2;
const SOUNDING_MARK_WIDTH: usize = 2;

/// The room a muted or soloed track's M or S takes at the end of its heading, the letter and a space before the next.
const MARK_ROOM: usize = 2;
const HEADER_LINES: usize = 4;
const SCENE_LINES: usize = 5;
const LINES_UNDER_A_SCENE: usize = 2;

/// A frame's two sides; the line of a cell its bar and play button stand on; a track's heading's first details line and
/// the lines under its details; and the lines under the track names in the header.
const FRAME_SIDES: usize = 2;
const BAR_LINE: usize = 2;
const FIRST_TRACK_DETAIL_LINE: usize = 2;
const LINES_UNDER_A_TRACK: usize = 2;
const LINES_UNDER_THE_NAMES: usize = 3;
const FRAME_ROOM: usize = 2;
const COLUMN_EXTRA: usize = 2 * FRAME_ROOM + 1;

/// In the details view, the room a column keeps beside its text: a space before a clip's name and one after; the indent of a
/// detail under its bar and one after; and a space before a track's name, the sounding light and one after. And where each kind
/// of line is written.
const ROOMS: Rooms = Rooms {
    least_width: CELL_WIDTH,
    name_room: 2,
    detail_room: 2 + PLAY_BUTTON_WIDTH,
    track_name_room: 2 + SOUNDING_MARK_WIDTH,
};

const DETAIL_INDENT: usize = 1 + PLAY_BUTTON_WIDTH;
const TRACK_DETAIL_INDENT: usize = 1;

/// The lines of a scene before its details: the frame's room, the name and the bar.
const FIRST_DETAIL_LINE: usize = 3;

/// How long a scene's detail may be under its bar, leaving room for a pick's brackets before the scene column's divider.
const SCENE_DETAIL_ROOM: usize = SCENE_WIDTH - SCENE_BAR_COLUMN - 3;

/// What T cut: the cursor's scene, track or clip.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CutTarget {
    Scene,
    Track,
    Clip,
}

/// What T cut: a scene, track or clip, the row it stood on and the track whose column it was in.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Cut {
    what: CutTarget,
    row: usize,
    track: String,
}

/// What every part of Arrange's grid is drawn from: the app, the details' layout where any show, the song's lengths,
/// and the first and the last place of the columns in sight.
#[derive(Clone, Copy)]
struct GridDrawing<'a> {
    app: &'a App,
    layout: Option<&'a DetailsLayout>,
    lengths: &'a Lengths,
    window: (usize, usize),
}

pub struct ArrangePage {
    /// Scene View, an Inset Window over the page, while it shows.
    inset: Option<SceneView>,
    /// The clip copied with C, which V pastes.
    copied: Option<ClipSlot>,
    /// Whether Tab has locked into the cursor's cell, the place among its lines that name something of the one picked, and
    /// in the usual view the cell Tab opened, which alone shows its details until Tab again.
    locked: bool,
    picked: Option<usize>,
    opened: Option<CellPlace>,
    /// What T cut, and from where, which P pastes where the cursor then is, or ESC lets go of.
    cut: Option<Cut>,
    row: i64,
    column: usize,
    top: usize,
    left: usize,
    /// The visualizer over the clip area while it shows, which draws a frame every time the page is drawn.
    visualizer: std::cell::RefCell<Option<Showing>>,
}

/// Where the clip area starts, right of the scene names and their bar, which a visualizer's frame covers.
const CLIP_AREA_LEFT: usize = SCENE_WIDTH + 1;

impl Default for ArrangePage {
    fn default() -> Self {
        ArrangePage::new()
    }
}

/// A clip's name as its cell shows it, with the marks of what it does beyond playing its pattern.
/// A name as a page shows it: whole, or cut to the most characters a name is shown with and ended with an ellipsis.
pub fn shown_name(name: &str) -> String {
    let most = MAX_NAME_LENGTH as usize;
    if cell_width(name) <= most {
        return name.to_string();
    }
    let cut: String = name.chars().take(most - 1).collect();
    format!("{cut}{}", marks::MSG_NAME_CUT)
}

pub fn scene_name(scene: &Scene, index: usize) -> String {
    scene.get_name().unwrap_or_else(|| {
        named(
            names::MSG_NEW_SCENE_NAME,
            &[(fill::NUMBER, (index + 1).into())],
        )
    })
}

impl ArrangePage {
    /// The part of the grid the cursor is on: the corner, a track's name, the + after the tracks, a scene's name, the + row, a
    /// clip or an empty cell.
    fn cursor_place(&self, app: &App) -> String {
        let kind = if self.on_corner() {
            page_names::CORNER
        } else if self.plus_here(app) == Some(false) {
            "track plus"
        } else if self.plus_here(app) == Some(true) {
            "drum track plus"
        } else if self.on_header() {
            file_format::FileLayout::TRACK
        } else if self.on_scene_name() {
            problem_keys::SCENE
        } else {
            let has_clip = self
                .cursor_track(app)
                .and_then(|track| {
                    app.document
                        .song()
                        .scenes()
                        .get(self.row as usize)?
                        .get_clip_slot(&track)
                        .cloned()
                })
                .is_some();
            if has_clip {
                problem_keys::CLIP
            } else {
                page_names::EMPTY
            }
        };
        kind.to_string()
    }

    /// Open the cursor's track's settings.
    fn open_track_settings(&self, app: &mut App) {
        let Some(name) = self.cursor_track(app) else {
            return;
        };
        let editor = TrackEditor { name };
        app.show_page(Box::new(FieldPage::new(editor)));
    }

    /// The scene the cursor is on, or the first from the header.
    fn scene_index(&self) -> usize {
        self.row.max(0) as usize
    }

    /// `P`: the first pattern of the cursor's clip opened in the pattern editor.
    fn open_clip_pattern(&self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        let Some(clip) = Self::clip(app, self.row as usize, &track) else {
            return;
        };
        let name = clip.first_pattern_name();
        let crumbs = self.crumbs(app);
        app.show_page(crate::pages::pattern::open_clip_pattern(
            &name, crumbs, &track,
        ));
    }

    /// `D`: the details view shown or hidden, the other view starting from the top left, as its rows and columns are
    /// other sizes.
    fn switch_details(&mut self, app: &mut App) {
        app.session.shows_arrange_details = !app.session.shows_arrange_details;
        self.stop_picking();
        self.top = 0;
        self.left = 0;
    }

    /// `C`: the cursor's clip kept to paste.
    fn copy_clip(&mut self, app: &mut App) {
        let Some(track) = self.cursor_track(app) else {
            return;
        };
        self.copied = Self::clip(app, self.row as usize, &track).cloned();
        app.say(messages::MSG_COPIED_CLIP);
    }

    /// ENTER on a clip: its settings opened.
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
            row: 0,
            column: SCENE_COLUMN,
            top: 0,
            left: 0,
            visualizer: std::cell::RefCell::new(None),
        }
    }

    /// Whether the song plays in real time, which the play marks show: whether a track plays through an instrument that
    /// can sound.
    fn real_time_on(app: &App) -> bool {
        app.document
            .song()
            .plays_in_real_time(app.document.get_setlist())
    }

    /// Change the current song, as one edit of the set.
    fn change_song(app: &mut App, change: impl FnOnce(&mut Song)) {
        let name = app.document.get_current_song_name().to_string();
        app.document.change_set(|setlist| {
            if let Some(song) = setlist.get_song_mut(&name) {
                change(song);
            }
        });
    }

    fn shows_details(app: &App) -> bool {
        app.session.shows_arrange_details
    }

    /// Whether any details show: every cell's in the details view, or the one Tab opened, so that columns and rows take
    /// their own sizes.
    fn widened(&self, app: &App) -> bool {
        Self::shows_details(app) || self.opened.is_some()
    }

    /// The current song's details and the room they need, where any show.
    fn layout(&self, app: &App) -> Option<DetailsLayout> {
        self.widened(app).then(|| details_layout(app, &ROOMS))
    }

    /// Whether a cell shows its details: every cell in the details view, and otherwise the one Tab opened.
    fn cell_open(&self, app: &App, cell: &CellPlace) -> bool {
        Self::shows_details(app) || self.opened.as_ref() == Some(cell)
    }

    /// The cell the cursor is on, a track's name, a scene's name or a clip, or None elsewhere.
    fn cursor_cell(&self, app: &App) -> Option<CellPlace> {
        if self.on_header() {
            return if self.on_corner() {
                None
            } else {
                self.cursor_track(app).map(CellPlace::Track)
            };
        }
        let row = self.row as usize;
        if self.on_scene_name() {
            return Some(CellPlace::Scene(row));
        }
        let track = self.cursor_track(app)?;
        Self::clip(app, row, &track).map(|_| CellPlace::Clip(row, track.clone()))
    }
}

impl Named for ArrangePage {
    fn name(&self) -> &'static str {
        "ArrangePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for ArrangePage {
    /// The cursor kept on the grid as the song changes, and the tracks and scenes scrolled to keep it in sight.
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

    /// The keys of the mode Arrange is in, where the cursor is now.
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if let Some(view) = &self.inset {
            return scene_view::KEYS.keys(view, app);
        }
        self.key_table(app).keys(self, app)
    }

    /// Do what the key does in the mode Arrange is in.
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

    fn duration(&self, app: &App) -> Duration {
        if let Some(playing) = app.transport.playing_clock() {
            return Duration::Clock(playing);
        }
        Duration::Seconds(
            Lengths::of(app.document.get_setlist(), app.document.song()).song_seconds(),
        )
    }
}

impl Animated for ArrangePage {
    fn frame_interval(&self) -> Option<std::time::Duration> {
        self.shows_visualizer()
            .then_some(visualizers::showing::FRAME_INTERVAL)
    }

    fn launch_visualizer(&self, app: &App, mode: &str) {
        self.show_visualizer(app, mode);
    }
}

impl Page for ArrangePage {
    fn go_to_row(&mut self, _app: &App, row: &str) {
        self.put_cursor_at(row);
    }

    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        Drawn {
            lines: self.body_lines(app, width, height),
            map,
        }
    }

    fn animated(&self) -> Option<&dyn Animated> {
        Some(self)
    }

    fn over_screen(&self, app: &App, screen: Vec<Text>, size: Size) -> Vec<Text> {
        let Some(inset) = &self.inset else {
            return screen;
        };
        let index = inset.get_index();
        let title = named(
            marks::MSG_SCENE_VIEW_TITLE,
            &[(
                fill::SCENE,
                scene_name(&app.document.song().scenes()[index], index)
                    .as_str()
                    .into(),
            )],
        );
        let closing = named(
            marks::MSG_SCENE_VIEW_CLOSING,
            &[
                (fill::KEY, Keys::ESCAPE_INSET.name.into()),
                (fill::WHAT, Keys::ESCAPE_INSET.what.into()),
            ],
        );
        let drawn = InsetDrawn {
            size,
            title: &title,
            closing: &closing,
        };
        inset.drawn_over(app, screen, &drawn)
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}

/// Play the song from a scene, by its place, saying which.
/// Do what a key of Scene View does to the view.
fn press_in_scene_view(view: &mut SceneView, app: &mut App, item: &KeyItem, key: &str) {
    if let Some(act) = scene_view::KEYS.action_for(item) {
        act(view, app, &KeyPress { item, key });
    }
}

/// Move a song's scene from one place to another, a place at a time, as M carries it.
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
