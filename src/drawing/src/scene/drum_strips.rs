// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The strips of a scene's drum tracks under its piano roll, over the same bars: one row for a track of one drum, and
//! for a kit a line with its name and a row for each drum that it plays.

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::pattern::kit_rows::rows_from_highest;

use crate::drawn::{Dot, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::fit;
use crate::scene::columns::SceneColumns;
use crate::scene::names::{drum_track_name, plain_name, NAME_LEFT};
use crate::scene::shared_rows::{NoteBoxes, RowNote, RowPlace};
use crate::scene::SceneTrack;

/// The dots of a drum's row and of the line of a kit's name, and those over each strip.
const ROW_DOTS: u32 = DOTS_DOWN;
const STRIP_GAP: u32 = 2;
/// The dots of a row left blank over and under its hits.
const HIT_INSET: u32 = 1;

pub(super) struct DrumStrips<'a> {
    pub(super) tracks: Vec<&'a SceneTrack>,
    pub(super) columns: &'a SceneColumns,
}

/// The height of the line of a kit's name over its rows; none for a track of one drum, whose name is on its row.
fn name_line_dots(track: &SceneTrack) -> u32 {
    match track.drums.is_empty() {
        true => 0,
        false => ROW_DOTS,
    }
}

/// The height of a track's strip, without the gap over it.
fn strip_dots(track: &SceneTrack) -> u32 {
    name_line_dots(track) + (track.drums.len().max(1) as u32) * ROW_DOTS
}

impl DrumStrips<'_> {
    /// The height of the strips with the gap over each.
    pub(super) fn height(&self) -> u32 {
        self.tracks.iter().map(|track| STRIP_GAP + strip_dots(track)).sum()
    }

    /// The strips one under the other from a dot down.
    pub(super) fn shapes(&self, from: u32) -> Vec<Primitive> {
        let mut shapes = Vec::new();
        let mut top = from;
        for track in &self.tracks {
            top += STRIP_GAP;
            shapes.extend(self.strip(track, top));
            top += strip_dots(track);
        }
        shapes
    }

    fn strip(&self, track: &SceneTrack, top: u32) -> Vec<Primitive> {
        let down = (top, top + strip_dots(track));
        let mut shapes = self.columns.lines(down, top);
        shapes.extend(self.hits(track, down));
        shapes.push(self.columns.whole_row(down, Role::GridFrame));
        shapes.extend(drum_track_name(track, self.columns, top + ROW_DOTS / PAIR as u32));
        let first_row = top + name_line_dots(track) + ROW_DOTS / PAIR as u32;
        let left = NAME_LEFT + DOTS_ACROSS;
        shapes.extend((0..).zip(rows_from_highest(&track.drums)).map(|(row, (_, drum))| {
            let name = fit(&drum.name, self.columns.drum_name_columns());
            plain_name(name.trim_end(), Dot { x: left, y: first_row + row * ROW_DOTS })
        }));
        shapes
    }

    /// The hits of a track, each on the row of its drum.
    fn hits(&self, track: &SceneTrack, down: (u32, u32)) -> Vec<Primitive> {
        let mut boxes = NoteBoxes::new(1);
        let rows: Vec<Option<i64>> = match track.drums.is_empty() {
            true => vec![None],
            false => rows_from_highest(&track.drums).map(|(_, drum)| Some(drum.sound)).collect(),
        };
        for (row, sound) in (0..).zip(rows) {
            let is_on_row = |pitch: i64| sound.is_none_or(|sound| sound == pitch);
            let hits = track.notes.iter().filter(|note| is_on_row(note.pitch)).map(|note| {
                let (from, to) = self.columns.parts(note);
                RowNote { track: 0, from, to }
            });
            let top = name_line_dots(track) + row * ROW_DOTS + HIT_INSET;
            let height = ROW_DOTS - PAIR as u32 * HIT_INSET;
            boxes.add_row(&hits.collect::<Vec<_>>(), RowPlace { top, height });
        }
        boxes.into_shapes(self.columns.bars_area(down), &[track.color])
    }
}
