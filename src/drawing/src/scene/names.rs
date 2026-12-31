// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names beside a scene's bars: a track's with a square of its color, a drum's, and the places down of names that
//! would cover each other.

use llamatron_math::constants::units::PAIR;

use crate::clip_picture::PictureBox;
use crate::drawn::{
    Dot, DotArea, NameSide, Primitive, Role, TrackColor, DOTS_DOWN, PARTS_OF_A_DOT,
};
use crate::fit;
use crate::scene::columns::SceneColumns;
use crate::scene::SceneTrack;

/// The side of the square of a track's color, and the dots between it and what is beside it.
const SQUARE_SIDE: u32 = 5;
const SQUARE_GAP: u32 = 2;
/// The dots across to the square of a drum track, and to its name.
const SQUARE_LEFT: u32 = 4;
pub(super) const NAME_LEFT: u32 = SQUARE_LEFT + SQUARE_SIDE + SQUARE_GAP;
const HALF_LINE: u32 = DOTS_DOWN / PAIR as u32;

fn color_square(left: u32, middle: u32, color: TrackColor) -> Primitive {
    let top = middle - SQUARE_SIDE.div_ceil(PAIR as u32);
    let area = DotArea { left, top, width: SQUARE_SIDE, height: SQUARE_SIDE };
    let side = (SQUARE_SIDE * PARTS_OF_A_DOT) as u16;
    let whole = PictureBox { left: 0, top: 0, width: side, height: side };
    Primitive::TrackNotes { area, boxes: vec![whole], color }
}

/// The square and the name of a melodic track, right before its notes.
pub(super) fn melodic_name(
    track: &SceneTrack,
    columns: &SceneColumns,
    middle: u32,
) -> [Primitive; PAIR] {
    let left = columns.left - SQUARE_GAP - SQUARE_SIDE;
    let name = Primitive::Name {
        at: Dot { x: left - SQUARE_GAP, y: middle },
        side: NameSide::Left,
        text: fit(&track.name, columns.name_columns).trim_end().to_string(),
        role: Role::TrackName,
        color: Some(track.color),
    };
    [color_square(left, middle, track.color), name]
}

/// The square and the name of a drum track, at the left of its strip.
pub(super) fn drum_track_name(
    track: &SceneTrack,
    columns: &SceneColumns,
    middle: u32,
) -> [Primitive; PAIR] {
    let name = Primitive::Name {
        at: Dot { x: NAME_LEFT, y: middle },
        side: NameSide::Right,
        text: fit(&track.name, columns.name_columns).trim_end().to_string(),
        role: Role::TrackName,
        color: Some(track.color),
    };
    [color_square(SQUARE_LEFT, middle, track.color), name]
}

/// A name in the ink of the glass, from a dot across.
pub(super) fn plain_name(text: &str, at: Dot) -> Primitive {
    let text = text.to_string();
    Primitive::Name { at, side: NameSide::Right, text, role: Role::Label, color: None }
}

/// Some names one under the other: the sum of where each would have the first of them, and how many there are.
#[derive(Clone, Copy)]
struct NameStack {
    firsts: i64,
    count: i64,
}

impl NameStack {
    fn height(self) -> i64 {
        self.count * i64::from(DOTS_DOWN)
    }

    /// The middle of its first name, as near as can be to where its names are wanted, between the middles of the first
    /// and the last line there are.
    fn first(self, (top, bottom): (i64, i64)) -> i64 {
        let last_first = bottom - self.height() + i64::from(DOTS_DOWN);
        (self.firsts / self.count).min(last_first).max(top)
    }

    fn with_stack_under(self, under: NameStack) -> NameStack {
        let firsts = self.firsts + under.firsts - self.height() * under.count;
        NameStack { firsts, count: self.count + under.count }
    }
}

/// The middles of names wanted at some dots down, in order from the top, inside a height from a dot to a dot: each
/// where it is wanted, but those that would cover each other moved up and down as little as sets them apart.
pub(super) fn places_apart(wanted: &[u32], (top, bottom): (u32, u32)) -> Vec<u32> {
    let limits = (i64::from(top + HALF_LINE), i64::from(bottom) - i64::from(HALF_LINE));
    let mut stacks: Vec<NameStack> = Vec::new();
    for place in wanted {
        let mut stack = NameStack { firsts: i64::from(*place), count: 1 };
        while let Some(over) = stacks.pop() {
            if over.first(limits) + over.height() <= stack.first(limits) {
                stacks.push(over);
                break;
            }
            stack = over.with_stack_under(stack);
        }
        stacks.push(stack);
    }
    let of_stack = |stack: NameStack| {
        let first = stack.first(limits);
        (0..stack.count).map(move |place| (first + place * i64::from(DOTS_DOWN)) as u32)
    };
    stacks.into_iter().flat_map(of_stack).collect()
}
