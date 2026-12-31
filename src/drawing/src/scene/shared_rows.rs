// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes of one row that several tracks of a scene play: while they sound together, a stripe for each of the tracks
//! as high as the others, or, where the stripes would be too thin to see, one box that is no track's.

use std::collections::BTreeMap;

use crate::clip_picture::PictureBox;
use crate::drawn::{DotArea, Primitive, TrackColor, PARTS_OF_A_DOT};

/// The least height of a stripe, in dots: a dot is two pixels high at the first type size.
const LEAST_STRIPE_DOTS: u32 = 1;

/// A note of a row by the place of its track, in the order of the stripes, from and to a part of a dot across.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RowNote {
    pub(super) track: usize,
    pub(super) from: u32,
    pub(super) to: u32,
}

/// Where a row is down its area, in dots.
#[derive(Clone, Copy)]
pub(super) struct RowPlace {
    pub(super) top: u32,
    pub(super) height: u32,
}

/// The boxes of the notes of an area's rows: those of each track, by its place, and those that too many tracks share.
pub(super) struct NoteBoxes {
    of_tracks: Vec<Vec<PictureBox>>,
    of_many: Vec<PictureBox>,
}

/// A box across from a part to a part and down from a part to a part.
fn part_box((left, right): (u32, u32), (top, bottom): (u32, u32)) -> PictureBox {
    let part = |value: u32| u16::try_from(value).unwrap_or(u16::MAX);
    let (width, height) = (part(right - left), part(bottom - top));
    PictureBox { left: part(left), top: part(top), width, height }
}

impl NoteBoxes {
    pub(super) fn new(tracks: usize) -> NoteBoxes {
        NoteBoxes { of_tracks: vec![Vec::new(); tracks], of_many: Vec::new() }
    }

    /// The boxes of the notes of a row, cut wherever a track starts to play it or stops.
    pub(super) fn add_row(&mut self, notes: &[RowNote], place: RowPlace) {
        let starts = notes.iter().map(|note| (note.from, note.track, 1));
        let ends = notes.iter().map(|note| (note.to, note.track, -1));
        let mut changes: Vec<(u32, usize, i32)> = starts.chain(ends).collect();
        changes.sort_unstable();
        let mut playing: BTreeMap<usize, i32> = BTreeMap::new();
        let mut from = 0;
        for (at, track, change) in changes {
            if at > from {
                let tracks: Vec<usize> = playing.keys().copied().collect();
                self.add_span(&tracks, (from, at), place);
                from = at;
            }
            let count = playing.entry(track).or_insert(0);
            *count += change;
            if *count == 0 {
                playing.remove(&track);
            }
        }
    }

    /// The boxes of a span that some tracks play together.
    fn add_span(&mut self, tracks: &[usize], across: (u32, u32), place: RowPlace) {
        let (top, height) = (place.top * PARTS_OF_A_DOT, place.height * PARTS_OF_A_DOT);
        let count = tracks.len() as u32;
        if count * LEAST_STRIPE_DOTS > place.height {
            self.of_many.push(part_box(across, (top, top + height)));
            return;
        }
        for (stripe, track) in (0..).zip(tracks) {
            let down = (top + stripe * height / count, top + (stripe + 1) * height / count);
            self.of_tracks[*track].push(part_box(across, down));
        }
    }

    /// The shapes of the boxes in their area, each track's in its color.
    pub(super) fn into_shapes(self, area: DotArea, colors: &[TrackColor]) -> Vec<Primitive> {
        let of_tracks = self.of_tracks.into_iter().zip(colors);
        let mut shapes: Vec<Primitive> = of_tracks
            .filter(|(boxes, _)| !boxes.is_empty())
            .map(|(boxes, color)| Primitive::TrackNotes { area, boxes, color: *color })
            .collect();
        if !self.of_many.is_empty() {
            shapes.push(Primitive::ManyTracks { area, boxes: self.of_many });
        }
        shapes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A track's note, by its first part and the part after its last.
    type Played = (usize, u32, u32);
    /// A box as its left, its top, its width and its height.
    type Drawn = (u16, u16, u16, u16);
    /// The notes of a row three dots high, the boxes of each track, and those of many tracks.
    type SharedRow = (&'static [Played], [&'static [Drawn]; TRACKS], &'static [Drawn]);

    const TRACKS: usize = 4;
    const ROW_DOTS: u32 = 3;
    const WHOLE_ROW: u16 = (ROW_DOTS * PARTS_OF_A_DOT) as u16;
    const HALF_ROW: u16 = WHOLE_ROW / 2;
    const THIRD_OF_ROW: u16 = WHOLE_ROW / 3;
    const SHARED_ROWS: &[SharedRow] = &[
        (&[(1, 10, 50)], [&[], &[(10, 0, 40, WHOLE_ROW)], &[], &[]], &[]),
        (
            &[(2, 0, 60), (0, 20, 40)],
            [
                &[(20, 0, 20, HALF_ROW)],
                &[],
                &[(0, 0, 20, WHOLE_ROW), (20, HALF_ROW, 20, HALF_ROW), (40, 0, 20, WHOLE_ROW)],
                &[],
            ],
            &[],
        ),
        (
            &[(0, 0, 30), (1, 0, 30), (3, 0, 30)],
            [
                &[(0, 0, 30, THIRD_OF_ROW)],
                &[(0, THIRD_OF_ROW, 30, THIRD_OF_ROW)],
                &[],
                &[(0, 2 * THIRD_OF_ROW, 30, THIRD_OF_ROW)],
            ],
            &[],
        ),
        (
            &[(0, 0, 30), (1, 0, 20), (2, 0, 20), (3, 0, 20)],
            [&[(20, 0, 10, WHOLE_ROW)], &[], &[], &[]],
            &[(0, 0, 20, WHOLE_ROW)],
        ),
    ];

    /// Each track's note is as high as the row alone, a stripe of it in the order of the tracks while others play it too,
    /// and in one box of no track's while more tracks play it than the row has dots.
    #[test]
    fn tracks_that_play_one_note_together_share_its_row_in_stripes_or_are_one_box_where_too_many() {
        for (played, of_tracks, of_many) in SHARED_ROWS {
            let note = |(track, from, to): &Played| RowNote { track: *track, from: *from, to: *to };
            let notes: Vec<RowNote> = played.iter().map(note).collect();
            let mut boxes = NoteBoxes::new(TRACKS);
            boxes.add_row(&notes, RowPlace { top: 0, height: ROW_DOTS });
            let numbers = |it: &PictureBox| (it.left, it.top, it.width, it.height);
            let drawn = |boxes: &[PictureBox]| boxes.iter().map(numbers).collect();
            let shown: Vec<Vec<Drawn>> = boxes.of_tracks.iter().map(|it| drawn(it)).collect();
            assert_eq!(shown, of_tracks, "{played:?}");
            assert_eq!(drawn(&boxes.of_many), *of_many, "{played:?}");
        }
    }
}
