// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arrange grid's headings: each track's over its column and each scene's beside its row.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::defaults::DEFAULT_REPEAT;
use llamatron_names::file_format::{SceneSetting, TrackSetting};
use llamatron_names::{characters, fill};
use llamatron_strings::{marks, named, shown};

use super::grid_cursor::GridCursor;
use super::{
    scene_name, ArrangePage, GridDrawing, Place, BAR_LINE, FIRST_DETAIL_LINE,
    FIRST_TRACK_DETAIL_LINE, FRAME_ROOM, FRAME_SIDES, LINES_UNDER_A_SCENE, LINES_UNDER_A_TRACK,
    MARK_ROOM, SCENE_BAR_COLUMN, SCENE_DETAIL_ROOM, SCENE_LABEL_COLUMN, SCENE_LABEL_WIDTH,
    SCENE_WIDTH, SOUNDING_MARK_WIDTH, TRACK_DETAIL_INDENT,
};
use crate::music::lengths::Lengths;
use crate::page_core::app::App;
use crate::page_core::page::clock;
use crate::pages::arrange::arrange_page::drawing::DetailsDrawn;
use crate::pages::arrange::details::{CellPlace, DETAIL_WIDTH};
use crate::screen::drawing::{fit, fit_aligned, Align};
use crate::screen::text::cell_width;
use crate::widgets::grids::arrange_grid::{AboveRule, LengthBar, Piece, TextKind};

/// A track's heading as drawn: its column's place and its name.
#[derive(Clone, Copy)]
struct TrackAt<'a> {
    place: usize,
    name: &'a String,
}

impl ArrangePage {
    fn scene_label(&self, app: &App, lengths: &Lengths, index: usize) -> String {
        let scene = &app.document.song().scenes()[index];
        let mut name = scene_name(scene, index);
        if scene.repeat() > DEFAULT_REPEAT {
            name.push(characters::SPACE);
            name.push_str(&shown::repeat_mark(scene.repeat()));
        }
        if matches!(
            scene.stored_value(SceneSetting::LAUNCH_TOGETHER),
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
            Some((marks::MSG_SOLOED_MARK, TextKind::Soloed))
        } else if Self::track_flag(app, name, TrackSetting::MUTE) {
            Some((marks::MSG_MUTED_MARK, TextKind::Muted))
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
                TextKind::Faint
            } else {
                TextKind::Name
            },
        });
        if Self::real_time_on(app) && app.transport.is_track_sounding(name) {
            lines[1].push(Piece::Text {
                column: column + width - 1,
                text: marks::MSG_SOUNDING_MARK.to_string(),
                kind: TextKind::Sounding,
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
            max_width: None,
        };
        self.draw_details(app, &mut lines[FIRST_TRACK_DETAIL_LINE..end], drawn);
    }

    /// The header's lines: the play button over the scenes where the song plays in real time, each track's heading with
    /// its mute, solo and sounding marks, its details where its cell is open, and the + column.
    pub(super) fn draw_header(&self, grid: GridDrawing<'_>, lines: &mut [Vec<Piece>]) {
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
                kind: if playing {
                    TextKind::Playing
                } else {
                    TextKind::Faint
                },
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
                    kind: TextKind::Faint,
                });
            }
        }
        if last < places.len() {
            lines[1].push(Piece::More {
                column: self.cell_column(app, layout, last),
            });
        }
        // The rule under the headings is the frame's.
        lines[count - 1].push(self.grid_rule(grid, AboveRule::Headings));
    }

    /// A scene's heading: its name, its length bar, and its play button while the song plays in real time; and its
    /// details, where its cell is open.
    pub(super) fn draw_scene_heading(
        &self,
        grid: GridDrawing<'_>,
        lines: &mut [Vec<Piece>],
        index: usize,
    ) {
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
            kind: TextKind::Name,
        });
        let open = self.cell_open(app, &CellPlace::Scene(index));
        if let Some(layout) = layout.filter(|_| open) {
            let here = self.cursor == GridCursor::on_name_of_scene(index);
            let end = count - LINES_UNDER_A_SCENE;
            let drawn = DetailsDrawn {
                details: &layout.scene_details[index],
                column: SCENE_BAR_COLUMN,
                cursor_here: here,
                max_width: Some(SCENE_DETAIL_ROOM),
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
            kind: TextKind::Plain,
        });
        if Self::real_time_on(app) {
            lines[BAR_LINE].push(Piece::PlayButton {
                column: SCENE_LABEL_COLUMN,
                playing: app.transport.playing_scenes().contains(&index),
            });
        }
    }
}
