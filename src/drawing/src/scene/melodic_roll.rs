// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll of a scene's melodic tracks under the numbers of its bars: a row a pitch, as high as fits, with the
//! name of each octave at its left and each track's name beside where its notes start.

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::pattern::keyswitches::note_name;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::labels::MSG_BAR_HEADING;

use crate::drawn::{Dot, Primitive, Role, TrackColor, DOTS_DOWN};
use crate::keyboard::is_black_key;
use crate::scene::columns::{SceneColumns, FRAME_INSET};
use crate::scene::names::{melodic_name, places_apart, plain_name};
use crate::scene::shared_rows::{NoteBoxes, RowNote, RowPlace};
use crate::scene::SceneTrack;

/// The least and the most dots of a pitch's row.
const LEAST_ROW_DOTS: u32 = 2;
const MOST_ROW_DOTS: u32 = 8;
/// The dots down to under the numbers of the bars, where the rows start.
const ROWS_TOP: u32 = DOTS_DOWN + FRAME_INSET;
/// The dots across to the names at the left of the rows.
const OCTAVE_NAME_LEFT: u32 = 3;

pub(super) struct MelodicRoll<'a> {
    tracks: Vec<&'a SceneTrack>,
    columns: &'a SceneColumns,
    lowest: i64,
    rows: u32,
    row_dots: u32,
}

impl<'a> MelodicRoll<'a> {
    /// The rows from the lowest pitch played to the highest, in a height in dots: at least an octave of them, and as
    /// many as the names of the tracks need lines; none where no melodic track plays.
    pub(super) fn new(
        tracks: Vec<&'a SceneTrack>,
        columns: &'a SceneColumns,
        height: u32,
    ) -> MelodicRoll<'a> {
        let pitches = || tracks.iter().flat_map(|track| &track.notes).map(|note| note.pitch);
        let (Some(lowest), Some(highest)) = (pitches().min(), pitches().max()) else {
            return MelodicRoll { tracks, columns, lowest: 0, rows: 0, row_dots: LEAST_ROW_DOTS };
        };
        let played = (highest - lowest + 1) as u32;
        let least = played.max(HALF_STEPS_PER_OCTAVE as u32);
        let room = height.saturating_sub(ROWS_TOP + FRAME_INSET);
        let row_dots = (room / least).clamp(LEAST_ROW_DOTS, MOST_ROW_DOTS);
        let named = (tracks.len() as u32 * DOTS_DOWN).div_ceil(row_dots);
        let rows = least.max(named);
        let under = i64::from((rows - played) / PAIR as u32).min(lowest);
        MelodicRoll { tracks, columns, lowest: lowest - under, rows, row_dots }
    }

    pub(super) fn bottom(&self) -> u32 {
        ROWS_TOP + self.rows * self.row_dots
    }

    fn pitches(&self) -> impl Iterator<Item = i64> {
        self.lowest..self.lowest + i64::from(self.rows)
    }

    /// The dots that the row of a pitch reaches down from and to.
    fn row(&self, pitch: i64) -> (u32, u32) {
        let under = (pitch - self.lowest) as u32 * self.row_dots;
        let bottom = self.bottom() - under;
        (bottom - self.row_dots, bottom)
    }

    fn row_middle(&self, pitch: i64) -> u32 {
        let (top, bottom) = self.row(pitch);
        (top + bottom) / PAIR as u32
    }

    pub(super) fn shapes(&self) -> Vec<Primitive> {
        let frame = (FRAME_INSET, self.bottom());
        let under_names = self.columns.whole_line(ROWS_TOP, Role::GridFrame);
        let bar = plain_name(MSG_BAR_HEADING, Dot { x: FRAME_INSET, y: ROWS_TOP / PAIR as u32 });
        let mut shapes = self.key_rows();
        shapes.extend(self.columns.lines((ROWS_TOP, self.bottom()), FRAME_INSET));
        shapes.push(under_names);
        shapes.extend(self.notes());
        shapes.push(self.columns.whole_row(frame, Role::GridFrame));
        shapes.push(bar);
        shapes.extend(self.columns.bar_numbers());
        shapes.extend(self.track_names());
        shapes
    }

    /// The rows of the black keys shaded, and a line under each octave with the name of its lowest pitch over it.
    fn key_rows(&self) -> Vec<Primitive> {
        let black = self.pitches().filter(|pitch| is_black_key(*pitch));
        let shades = black.map(|pitch| Primitive::Box {
            area: self.columns.bars_area(self.row(pitch)),
            role: Role::BlackKeyRow,
        });
        let octaves = self.pitches().filter(|pitch| pitch % HALF_STEPS_PER_OCTAVE == 0);
        let named = octaves.flat_map(|pitch| {
            let (_, bottom) = self.row(pitch);
            let line = self.columns.whole_line(bottom, Role::PitchLine);
            let middle = bottom.saturating_sub(DOTS_DOWN / PAIR as u32);
            let at = Dot { x: OCTAVE_NAME_LEFT, y: middle.max(ROWS_TOP + DOTS_DOWN / PAIR as u32) };
            [line, plain_name(&note_name(pitch), at)]
        });
        shades.chain(named).collect()
    }

    fn notes(&self) -> Vec<Primitive> {
        let mut boxes = NoteBoxes::new(self.tracks.len());
        for pitch in self.pitches() {
            let of_track = |(track, played): (usize, &&'a SceneTrack)| {
                let notes = played.notes.iter().filter(move |note| note.pitch == pitch);
                notes.map(move |note| {
                    let (from, to) = self.columns.parts(note);
                    RowNote { track, from, to }
                })
            };
            let notes: Vec<RowNote> = self.tracks.iter().enumerate().flat_map(of_track).collect();
            let (top, _) = self.row(pitch);
            boxes.add_row(&notes, RowPlace { top: top - ROWS_TOP, height: self.row_dots });
        }
        let colors: Vec<TrackColor> = self.tracks.iter().map(|track| track.color).collect();
        boxes.into_shapes(self.columns.bars_area((ROWS_TOP, self.bottom())), &colors)
    }

    /// The middle of the notes that a track starts with.
    fn first_notes_middle(&self, track: &SceneTrack) -> u32 {
        let first = track.notes.iter().map(|note| note.start).min().unwrap_or_default();
        let starting = track.notes.iter().filter(|note| note.start == first);
        let middles: Vec<u32> = starting.map(|note| self.row_middle(note.pitch)).collect();
        middles.iter().sum::<u32>() / (middles.len() as u32).max(1)
    }

    /// Each track's name beside the notes that it starts with, moved up or down where names would cover each other.
    fn track_names(&self) -> Vec<Primitive> {
        let mut wanted: Vec<(u32, &SceneTrack)> =
            self.tracks.iter().map(|track| (self.first_notes_middle(track), *track)).collect();
        wanted.sort_by_key(|(middle, _)| *middle);
        let middles: Vec<u32> = wanted.iter().map(|(middle, _)| *middle).collect();
        let places = places_apart(&middles, (ROWS_TOP, self.bottom()));
        let name = |((_, track), middle): (&(u32, &SceneTrack), u32)| {
            melodic_name(track, self.columns, middle)
        };
        wanted.iter().zip(places).flat_map(name).collect()
    }
}
