// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's cell in the Arrange grid: its patterns, its marks and its length against its scene's.

use llamatron_model::objects::song::ClipSlot;
use llamatron_model::schema::tables::defaults::DEFAULT_REPEAT;
use llamatron_model::schema::tables::file_format::ClipSlotSetting;
use llamatron_names::fill;
use llamatron_strings::{marks, named};

use super::{
    ArrangePage, GridDrawing, BAR_LINE, CELL_WIDTH, DETAIL_INDENT, FIRST_DETAIL_LINE, FRAME_ROOM,
    FRAME_SIDES, LINES_UNDER_A_SCENE, PLAY_BUTTON_WIDTH,
};
use crate::pages::arrange::arrange_page::drawing::DetailsDrawn;
use crate::pages::arrange::details::{detailed_clip_text, CellPlace};
use crate::ui::drawing::fit;
use crate::ui::text::cell_width;
use crate::widgets::grids::arrange_grid::{Kind, LengthBar, Piece};

/// A clip's cell as drawn: its scene's index, its column's place, its track, and the clip.
#[derive(Clone, Copy)]
pub(super) struct ClipAt<'a> {
    pub(super) index: usize,
    pub(super) place: usize,
    pub(super) track: &'a String,
    pub(super) clip: &'a ClipSlot,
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

impl ArrangePage {
    /// A clip's cell: its name, dim where its track is silenced, its length bar filling as it plays, its play button
    /// while the song plays in real time, and its details where its cell is open.
    pub(super) fn draw_clip(
        &self,
        grid: GridDrawing<'_>,
        lines: &mut [Vec<Piece>],
        at: ClipAt<'_>,
    ) {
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
}
