// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's drawing: the header of track names, each scene's heading and clips, the details under them, the rules
//! between, and the frame of the cursor's cell, as pieces the Arrange grid widget draws.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::ClipSlot;
use llamatron_model::schema::tables::defaults::DEFAULT_REPEAT;
use llamatron_model::schema::tables::file_format::{ClipSlotSetting, SceneSetting, TrackSetting};
use llamatron_names::{characters, fill};
use llamatron_strings::{legends, marks, named};

use super::visualizer::PageRoom;
use super::{
    scene_name, ArrangePage, GridDrawing, Place, BAR_LINE, CELL_WIDTH, DETAIL_INDENT,
    FIRST_DETAIL_LINE, FIRST_TRACK_DETAIL_LINE, FRAME_ROOM, FRAME_SIDES, LINES_UNDER_A_SCENE,
    LINES_UNDER_A_TRACK, LINES_UNDER_THE_NAMES, MARK_ROOM, PLAY_BUTTON_WIDTH, SCENE_BAR_COLUMN,
    SCENE_DETAIL_ROOM, SCENE_FRAME_RIGHT, SCENE_LABEL_COLUMN, SCENE_LABEL_WIDTH, SCENE_WIDTH,
    SOUNDING_MARK_WIDTH, TRACK_DETAIL_INDENT,
};
use crate::music::lengths::Lengths;
use crate::pages::arrange::details::{detailed_clip_text, CellPlace, DetailLine, DETAIL_WIDTH};
use crate::ui::app::App;
use crate::ui::drawing::{fit, fit_aligned, Align, Style};
use crate::ui::page::clock;
use crate::ui::text::{cell_width, Text};
use crate::ui::themes::text_style;
use crate::widgets::grids::arrange_grid::{ArrangeGrid, CellFrame, Kind, LengthBar, Piece};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// A track's heading as drawn: its column's place and its name.
#[derive(Clone, Copy)]
struct TrackAt<'a> {
    place: usize,
    name: &'a String,
}

/// A clip's cell as drawn: its scene's index, its column's place, its track, and the clip.
#[derive(Clone, Copy)]
struct ClipAt<'a> {
    index: usize,
    place: usize,
    track: &'a String,
    clip: &'a ClipSlot,
}

/// A cell's lines of details as drawn: the lines, the column they start at, whether the cursor is on the cell, which
/// brackets the picked line, and the room each is cut to, where they have one.
#[derive(Clone, Copy)]
struct DetailsDrawn<'a> {
    details: &'a [DetailLine],
    column: usize,
    cursor_here: bool,
    room: Option<usize>,
}

fn clip_text(clip: &ClipSlot, repeats_left: Option<i64>) -> String {
    let name = clip.display_name();
    let mut shown = String::new();
    if clip.get_direction().is_some() {
        shown.push_str(marks::MSG_DIRECTION_MARK);
    }
    if clip
        .get_written(ClipSlotSetting::GRAB_TRACK)
        .is_some_and(|value| !value.is_null())
    {
        shown.push_str(marks::MSG_GRAB_MARK);
    }
    if clip
        .get_written(ClipSlotSetting::MORPH_TO)
        .is_some_and(|value| !value.is_null())
    {
        shown.push_str(marks::MSG_MORPH_MARK);
    }
    if clip.loops() {
        shown.push_str(marks::MSG_LOOP_MARK);
    }
    if clip.get_repeat() > DEFAULT_REPEAT {
        shown.push_str(&named(
            marks::MSG_REPEAT_MARK,
            &[(
                fill::REPEAT,
                repeats_left.unwrap_or_else(|| clip.get_repeat()).into(),
            )],
        ));
    }
    if shown.is_empty() {
        return name;
    }
    let room = (CELL_WIDTH as i64 - cell_width(&shown) as i64 - FRAME_SIDES as i64).max(1) as usize;
    named(
        marks::MSG_CLIP_WITH_MARKS,
        &[
            (fill::NAME, fit(&name, room).trim_end().into()),
            (fill::MARKS, shown.as_str().into()),
        ],
    )
}

/// The `+` and `add` an empty cell under the cursor shows, ENTER adding a clip there.
fn draw_add_mark(lines: &mut [Vec<Piece>], column: usize, width: usize) {
    lines[1].push(Piece::Text {
        column,
        text: fit_aligned(marks::MSG_ADD_ROW_MARK, width, Align::Center),
        kind: Kind::Plain,
    });
    lines[BAR_LINE].push(Piece::Text {
        column,
        text: fit_aligned(legends::What::ADD, width, Align::Center),
        kind: Kind::Plain,
    });
}

impl ArrangePage {
    /// The lines between the columns in sight, down a line of the grid.
    fn dividers(&self, grid: GridDrawing<'_>) -> Piece {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let mut columns = Vec::new();
        for place in first + 1..=last {
            columns.push(self.cell_column(app, layout, place));
        }
        Piece::Dividers {
            double_at: SCENE_WIDTH,
            columns,
            drums_at: self.drums_column(grid),
            faint: false,
        }
    }

    /// The rule under the headings, in the frame's green, or under a scene.
    fn grid_rule(&self, grid: GridDrawing<'_>, framing: bool) -> Piece {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let mut crosses = Vec::new();
        for place in first + 1..last {
            crosses.push(self.cell_column(app, layout, place));
        }
        Piece::Rule {
            end: self.cell_column(app, layout, last),
            double_at: SCENE_WIDTH,
            crosses,
            drums_at: self.drums_column(grid),
            framing,
        }
    }

    /// Where the double line between the main tracks and the drum tracks falls, the left of the first drum column, when it
    /// is on screen.
    fn drums_column(&self, grid: GridDrawing<'_>) -> Option<usize> {
        let (first, last) = grid.window;
        let place = Self::drum_start(grid.app);
        let in_sight = first < place && place <= last;
        in_sight.then(|| self.cell_column(grid.app, grid.layout, place))
    }

    /// Lay a cell's lines of details from its column, each cut to its room when given, the picked one in brackets where
    /// the cursor is on the cell.
    fn draw_details(&self, app: &App, lines: &mut [Vec<Piece>], drawn: DetailsDrawn<'_>) {
        let DetailsDrawn {
            details,
            column,
            cursor_here,
            room,
        } = drawn;
        let picked = if cursor_here {
            self.picked_line(app)
        } else {
            None
        };
        for (place, (line, detail)) in lines.iter_mut().zip(details).enumerate() {
            let style = detail
                .color()
                .map_or_else(|| detail.kind.style().to_string(), text_style);
            line.push(Piece::Detail {
                column,
                text: detail.text.clone(),
                style,
                picked: picked == Some(place),
                room,
            });
        }
    }

    fn scene_label(&self, app: &App, lengths: &Lengths, index: usize) -> String {
        let scene = &app.document.song().scenes()[index];
        let mut name = scene_name(scene, index);
        if scene.get_repeat() > DEFAULT_REPEAT {
            name.push(characters::SPACE);
            name.push_str(&named(
                marks::MSG_REPEAT_MARK,
                &[(fill::REPEAT, scene.get_repeat().into())],
            ));
        }
        if matches!(
            scene.get_written(SceneSetting::LAUNCH_TOGETHER),
            Some(Data::Bool(false))
        ) {
            name.push(characters::SPACE);
            name.push_str(marks::MSG_LAUNCH_APART_MARK);
        }
        let length = clock(lengths.scene_seconds(index));
        let row = named(
            marks::MSG_SCENE_ROW,
            &[
                (fill::NUMBER, (index + 1).into()),
                (fill::NAME, name.as_str().into()),
            ],
        );
        format!(
            "{}{length}",
            fit(&row, SCENE_LABEL_WIDTH - cell_width(&length) - 1)
        )
    }

    /// A track's heading: its name, dim where it is silenced and cut to its room, its solo or mute mark, its sounding
    /// mark while it sounds in real time, and its details where its cell is open.
    fn draw_track_heading(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>], at: TrackAt<'_>) {
        let GridDrawing { app, layout, .. } = grid;
        let TrackAt { place, name } = at;
        let count = lines.len();
        let column = self.cell_column(app, layout, place) + FRAME_ROOM + 1;
        let width = self.track_width(app, layout, place);
        let shown = if layout.is_some() && cell_width(name) > DETAIL_WIDTH {
            fit(name, DETAIL_WIDTH).trim_end().to_string()
        } else {
            name.clone()
        };
        let mut room = if Self::real_time_on(app) {
            width - SOUNDING_MARK_WIDTH
        } else {
            width
        };
        // A muted or soloed track says so with an M or an S at the end of its heading, and a silent track's heading is
        // dim.
        let mark = if Self::track_flag(app, name, TrackSetting::SOLO) {
            Some((marks::MSG_SOLOED_MARK, Kind::Soloed))
        } else if Self::track_flag(app, name, TrackSetting::MUTE) {
            Some((marks::MSG_MUTED_MARK, Kind::Muted))
        } else {
            None
        };
        if let Some((text, kind)) = mark {
            room -= MARK_ROOM;
            lines[1].push(Piece::Text {
                column: column + room,
                text: text.to_string(),
                kind,
            });
        }
        lines[1].push(Piece::Text {
            column,
            text: fit(&format!(" {shown}"), room),
            kind: if Self::is_silenced(app, name) {
                Kind::Faint
            } else {
                Kind::Name
            },
        });
        if Self::real_time_on(app) && app.transport.is_track_sounding(name) {
            lines[1].push(Piece::Text {
                column: column + width - 1,
                text: marks::MSG_SOUNDING_MARK.to_string(),
                kind: Kind::Sounding,
            });
        }
        let open = self.cell_open(app, &CellPlace::Track(name.clone()));
        let Some(layout) = layout.filter(|_| open) else {
            return;
        };
        let here = self.on_header() && !self.on_corner() && self.track_place() == place;
        let end = count - LINES_UNDER_A_TRACK;
        let shown_tracks = Self::tracks(app);
        let shown = shown_tracks
            .iter()
            .position(|track| track == name)
            .unwrap_or(0);
        let drawn = DetailsDrawn {
            details: &layout.track_details[shown],
            column: column + TRACK_DETAIL_INDENT,
            cursor_here: here,
            room: None,
        };
        self.draw_details(app, &mut lines[FIRST_TRACK_DETAIL_LINE..end], drawn);
    }

    /// The header's lines: the play button over the scenes where the song plays in real time, each track's heading with
    /// its mute, solo and sounding marks, its details where its cell is open, and the + column.
    fn draw_header(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>]) {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let places = Self::places(app);
        let count = lines.len();
        let dividers = self.dividers(grid);
        for line in lines[..count - 1].iter_mut() {
            line.push(dividers.clone());
        }
        if Self::real_time_on(app) {
            let playing = app.transport.is_playing();
            let mark = if playing {
                marks::MSG_STOP_MARK
            } else {
                marks::MSG_PLAY_MARK
            };
            let button = named(marks::MSG_SONG_BUTTON, &[(fill::MARK, mark.into())]);
            lines[1].push(Piece::Text {
                column: SCENE_LABEL_COLUMN,
                text: button,
                kind: if playing { Kind::Playing } else { Kind::Faint },
            });
        }
        for place in first..last {
            if let Some(Place::Track(name)) = places.get(place) {
                self.draw_track_heading(grid, lines, TrackAt { place, name });
            } else {
                let column = self.cell_column(app, layout, place) + FRAME_ROOM + 1;
                let width = self.track_width(app, layout, place);
                lines[1].push(Piece::Text {
                    column,
                    text: fit_aligned(marks::MSG_ADD_ROW_MARK, width, Align::Center),
                    kind: Kind::Faint,
                });
            }
        }
        if last < places.len() {
            lines[1].push(Piece::More {
                column: self.cell_column(app, layout, last),
            });
        }
        // The rule under the headings is the frame's.
        let framing = true;
        lines[count - 1].push(self.grid_rule(grid, framing));
    }

    /// A scene's lines: the dividers, the rule under it, its heading, and each track's clip, or the + mark where the
    /// cursor stands on an empty cell.
    fn draw_scene(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>], index: usize) {
        let GridDrawing {
            app,
            layout,
            window: (first, last),
            ..
        } = grid;
        let places = Self::places(app);
        let count = lines.len();
        let dividers = self.dividers(grid);
        for line in lines[..count - 1].iter_mut() {
            line.push(dividers.clone());
        }
        let framing = false;
        lines[count - 1].push(self.grid_rule(grid, framing));
        self.draw_scene_heading(grid, lines, index);
        for (place, held) in places.iter().enumerate().take(last).skip(first) {
            // A + column holds nothing under the header.
            let Place::Track(track) = held else { continue };
            match Self::clip(app, index, track) {
                Some(clip) => {
                    let at = ClipAt {
                        index,
                        place,
                        track,
                        clip,
                    };
                    self.draw_clip(grid, lines, at);
                }
                None if self.row == index as i64
                    && self.in_a_track_column()
                    && !self.on_header()
                    && self.track_place() == place =>
                {
                    let column = self.cell_column(app, layout, place) + FRAME_ROOM + 1;
                    draw_add_mark(lines, column, self.track_width(app, layout, place));
                }
                None => {}
            }
        }
    }

    /// A scene's heading: its name, its length bar, and its play button while the song plays in real time; and its
    /// details, where its cell is open.
    fn draw_scene_heading(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>], index: usize) {
        let GridDrawing {
            app,
            layout,
            lengths,
            ..
        } = grid;
        let count = lines.len();
        lines[1].push(Piece::Text {
            column: SCENE_LABEL_COLUMN,
            text: self.scene_label(app, lengths, index),
            kind: Kind::Name,
        });
        let open = self.cell_open(app, &CellPlace::Scene(index));
        if let Some(layout) = layout.filter(|_| open) {
            let here = self.on_scene_name() && self.row == index as i64;
            let end = count - LINES_UNDER_A_SCENE;
            let drawn = DetailsDrawn {
                details: &layout.scene_details[index],
                column: SCENE_BAR_COLUMN,
                cursor_here: here,
                room: Some(SCENE_DETAIL_ROOM),
            };
            self.draw_details(app, &mut lines[FIRST_DETAIL_LINE..end], drawn);
        }
        let scene_bar = LengthBar {
            width: SCENE_WIDTH - SCENE_BAR_COLUMN - FRAME_SIDES,
            hatched: true,
        };
        lines[BAR_LINE].push(Piece::Text {
            column: SCENE_BAR_COLUMN,
            text: scene_bar.draw_played(
                lengths.scene_seconds(index),
                lengths.longest_scene_seconds(),
                if Self::real_time_on(app) {
                    app.transport.scene_elapsed(index)
                } else {
                    None
                },
            ),
            kind: Kind::Plain,
        });
        if Self::real_time_on(app) {
            lines[BAR_LINE].push(Piece::PlayButton {
                column: SCENE_LABEL_COLUMN,
                playing: app.transport.playing_scenes().contains(&index),
            });
        }
    }

    /// A clip's cell: its name, dim where its track is silenced, its length bar filling as it plays, its play button
    /// while the song plays in real time, and its details where its cell is open.
    fn draw_clip(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>], at: ClipAt<'_>) {
        let GridDrawing {
            app,
            layout,
            lengths,
            ..
        } = grid;
        let ClipAt {
            index,
            place,
            track,
            clip,
        } = at;
        let count = lines.len();
        let real_time = Self::real_time_on(app);
        let column = self.cell_column(app, layout, place) + FRAME_ROOM + 1;
        let width = self.track_width(app, layout, place);
        let cell = CellPlace::Clip(index, track.clone());
        let open = layout.is_some() && self.cell_open(app, &cell);
        let playing = real_time && app.transport.is_clip_playing(index, track);
        let repeats_left = if playing {
            app.transport.repeats_left(index, track)
        } else {
            None
        };
        let clip_played = if playing {
            app.transport.clip_elapsed(index, track)
        } else {
            None
        };
        let shown = if open {
            detailed_clip_text(clip)
        } else {
            clip_text(clip, repeats_left)
        };
        // A silent track's clips are dim: muted, or another track soloed.
        let ink = if Self::is_silenced(app, track) {
            Kind::Faint
        } else {
            Kind::Plain
        };
        lines[1].push(Piece::Text {
            column,
            text: fit(&format!(" {shown}"), width),
            kind: ink,
        });
        let total = lengths.scene_play_seconds(index);
        let (bar, bar_column) = if real_time {
            lines[BAR_LINE].push(Piece::PlayButton { column, playing });
            (
                LengthBar {
                    width: width - FRAME_SIDES - PLAY_BUTTON_WIDTH,
                    hatched: false,
                },
                column + 1 + PLAY_BUTTON_WIDTH,
            )
        } else {
            (
                LengthBar {
                    width: width - FRAME_SIDES,
                    hatched: false,
                },
                column + 1,
            )
        };
        let text = if clip.loops() {
            match clip_played {
                None => bar.full(),
                Some(_) => bar.draw_played(total, total, clip_played),
            }
        } else {
            bar.draw_played(lengths.clip_seconds(index, track), total, clip_played)
        };
        lines[BAR_LINE].push(Piece::Text {
            column: bar_column,
            text,
            kind: ink,
        });
        if let Some(layout) = layout.filter(|_| open) {
            let indent = if real_time { DETAIL_INDENT } else { 1 };
            let here = !self.on_header()
                && !self.on_scene_name()
                && self.row == index as i64
                && self.track_place() == place;
            let details = layout
                .clip_details
                .get(&(index, track.clone()))
                .cloned()
                .unwrap_or_default();
            let end = count - LINES_UNDER_A_SCENE;
            let drawn = DetailsDrawn {
                details: &details,
                column: column + indent,
                cursor_here: here,
                room: None,
            };
            self.draw_details(app, &mut lines[FIRST_DETAIL_LINE..end], drawn);
        }
    }

    /// The frame round the cell the cursor is on, where that cell is among the scenes and the columns in sight.
    fn frame(&self, grid: GridDrawing<'_>, shown: &std::ops::Range<usize>) -> Option<CellFrame> {
        let GridDrawing { app, layout, .. } = grid;
        let (first, last) = grid.window;
        let header = self.header_lines(app, layout);
        let names = header - LINES_UNDER_THE_NAMES;
        let style = if self.picking(app) || self.cut.is_some() {
            Style::DETAILS_LOCKED
        } else {
            Style::SELECTED_EDGE
        };
        let around = |place: usize, top: usize, inside: usize| {
            let left = self.cell_column(app, layout, place) + FRAME_ROOM;
            CellFrame {
                left,
                right: left + self.track_width(app, layout, place) + 1,
                top,
                inside,
                style,
            }
        };
        if self.on_corner() {
            return Some(CellFrame {
                left: 0,
                right: SCENE_FRAME_RIGHT,
                top: 0,
                inside: names,
                style,
            });
        }
        if self.on_header() {
            let place = self.track_place();
            return (first <= place && place < last).then(|| around(place, 0, names));
        }
        let row = self.row as usize;
        if !shown.contains(&row) {
            return None;
        }
        let line = header
            + (shown.start..row)
                .map(|index| self.scene_lines(app, layout, index))
                .sum::<usize>();
        let inside = self.scene_lines(app, layout, row) - 1 - LINES_UNDER_A_SCENE;
        if self.on_scene_name() {
            return Some(CellFrame {
                left: 0,
                right: SCENE_FRAME_RIGHT,
                top: line,
                inside,
                style,
            });
        }
        Some(around(self.track_place(), line, inside))
    }

    /// The lines between the header and the status line.
    pub(super) fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
        let held = self.layout(app);
        let layout = held.as_ref();
        let window = self.visible_tracks(app, layout, width);
        let shown = self.visible_scenes(app, layout, height);
        let header = self.header_lines(app, layout);
        let scenes: usize = shown
            .clone()
            .map(|index| self.scene_lines(app, layout, index))
            .sum();
        let total = header + scenes;
        let mut lines: Vec<Vec<Piece>> = (0..total).map(|_| Vec::new()).collect();
        let grid_drawing = GridDrawing {
            app,
            layout,
            lengths: &lengths,
            window,
        };
        self.draw_header(grid_drawing, &mut lines[..header]);
        let mut start = header;
        for index in shown.clone() {
            let rows = self.scene_lines(app, layout, index);
            self.draw_scene(grid_drawing, &mut lines[start..start + rows], index);
            start += rows;
        }
        // Under a visualizer the cursor has no frame, since the clips it would box are covered.
        let frames: Vec<CellFrame> = if self.shows_visualizer() {
            Vec::new()
        } else {
            self.frame(grid_drawing, &shown).into_iter().collect()
        };
        let grid = ArrangeGrid {
            lines: &lines,
            frames: &frames,
        };
        let drawn = grid.draw(width, &mut Map::default());
        let page = PageRoom {
            header,
            width,
            height,
        };
        self.visualized(app, drawn, page)
    }
}
