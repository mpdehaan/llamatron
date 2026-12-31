// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the moments of a scene are across its drawing: the bars and the beats, their lines and their numbers.

use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::fundamentals::heard_chords::SoundingNote;

use crate::drawn::{
    Dot, DotArea, NameSide, Primitive, Role, DOTS_ACROSS, DOTS_DOWN, PARTS_OF_A_DOT,
};
use crate::scene::names::NAME_LEFT;
use crate::scene::SceneSounds;
use crate::text::cell_width;

/// The most characters of a name that show, and those beside the names: the name of an octave with a blank on each side
/// of it, and the square of a track's color with its gaps.
const MOST_NAME_COLUMNS: usize = 16;
const COLUMNS_BESIDE_NAMES: usize = 8;
/// The fewest columns that the bars take, however narrow the room.
const LEAST_BAR_COLUMNS: usize = 20;
/// The dots that the frame is inside the drawing's edges.
pub(super) const FRAME_INSET: u32 = 1;
/// The fewest dots between two beats whose lines are drawn, and the dots that a bar's number has around it.
const LEAST_BEAT_DOTS: u32 = 4;
const NUMBER_GAP: u32 = 2;
/// The parts of a dot that a note ends early, so that two notes of one pitch that touch read as two, and the least it is
/// drawn.
const NOTE_GAP: u32 = PARTS_OF_A_DOT / PAIR as u32;
const LEAST_NOTE: u32 = PARTS_OF_A_DOT;

/// The dots across that the bars start at and take, and the lengths they are measured by, in whole notes.
pub(super) struct SceneColumns {
    pub(super) left: u32,
    pub(super) width: u32,
    pub(super) name_columns: usize,
    length: Rational,
    beat: Rational,
    bar: Rational,
}

impl SceneColumns {
    pub(super) fn new(scene: &SceneSounds, room: usize) -> SceneColumns {
        let of_track = |name: &String| cell_width(name);
        let names = scene.tracks.iter().map(|track| of_track(&track.name));
        let drums = scene.tracks.iter().flat_map(|track| &track.drums);
        let longest = names.chain(drums.map(|drum| of_track(&drum.name))).max().unwrap_or(0);
        let name_columns = longest.min(MOST_NAME_COLUMNS);
        let before = name_columns + COLUMNS_BESIDE_NAMES;
        let bars = room.saturating_sub(before).max(LEAST_BAR_COLUMNS);
        SceneColumns {
            left: before as u32 * DOTS_ACROSS,
            width: bars as u32 * DOTS_ACROSS - FRAME_INSET,
            name_columns,
            length: scene.length,
            beat: scene.beat,
            bar: scene.bar,
        }
    }

    /// How far across the bars a moment is, of a width in any measure.
    fn across(&self, moment: Rational, width: u32) -> u32 {
        let share = moment / self.length * Rational::whole(i128::from(width));
        share.floor().clamp(0, i128::from(width)) as u32
    }

    fn dot(&self, moment: Rational) -> u32 {
        self.left + self.across(moment, self.width)
    }

    /// The parts of a dot, from the left of the bars, that a note is drawn from and to.
    pub(super) fn parts(&self, note: &SoundingNote) -> (u32, u32) {
        let width = self.width * PARTS_OF_A_DOT;
        let from = self.across(note.start, width).min(width - LEAST_NOTE);
        let to = self.across(note.end, width).saturating_sub(NOTE_GAP);
        (from, to.max(from + LEAST_NOTE))
    }

    /// The moments that start every one of some equal lengths before the scene ends.
    fn starts(&self, length: Rational) -> impl Iterator<Item = Rational> {
        let count = (self.length / length).ceil();
        (0..count).map(move |place| length * Rational::whole(place))
    }

    /// How many bars there are from one number to the next, twice as many as long as the numbers do not fit.
    fn bars_a_number(&self) -> i128 {
        let count = (self.length / self.bar).ceil();
        let widest = cell_width(&count.to_string()) as u32 * DOTS_ACROSS + PAIR as u32 * NUMBER_GAP;
        let mut bars = 1;
        while bars < count && self.across(self.bar * Rational::whole(bars), self.width) < widest {
            bars *= PAIR as i128;
        }
        bars
    }

    /// The number of each bar, from 0, at the right of its line, on the line of text over the bars.
    pub(super) fn bar_numbers(&self) -> Vec<Primitive> {
        let apart = self.bars_a_number();
        let numbered = (0..).zip(self.starts(self.bar)).filter(|(bar, _)| bar % apart == 0);
        let number = |(bar, start): (i128, Rational)| Primitive::Name {
            at: Dot { x: self.dot(start) + NUMBER_GAP, y: DOTS_DOWN / PAIR as u32 },
            side: NameSide::Right,
            text: bar.to_string(),
            role: Role::OverSteps,
            color: None,
        };
        numbered.map(number).collect()
    }

    /// The lines of the beats down between two dots, where they are far enough apart, and over them those of the bars,
    /// which start at a dot of their own.
    pub(super) fn lines(&self, (top, bottom): (u32, u32), bars_top: u32) -> Vec<Primitive> {
        let line = |role: Role, top: u32| {
            move |moment: Rational| {
                let x = self.dot(moment);
                Primitive::Line { from: Dot { x, y: top }, to: Dot { x, y: bottom }, role }
            }
        };
        let has_beats = self.across(self.beat, self.width) >= LEAST_BEAT_DOTS;
        let beats = self.starts(self.beat).filter(|_| has_beats).map(line(Role::BeatLine, top));
        beats.chain(self.starts(self.bar).map(line(Role::BarLine, bars_top))).collect()
    }

    /// The box of a role from the left of the names to the end of the bars, down between two dots.
    pub(super) fn whole_row(&self, (top, bottom): (u32, u32), role: Role) -> Primitive {
        let width = self.right() - FRAME_INSET;
        Primitive::Box {
            area: DotArea { left: FRAME_INSET, top, width, height: bottom - top },
            role,
        }
    }

    /// The line of a role from the left of the names to the end of the bars.
    pub(super) fn whole_line(&self, y: u32, role: Role) -> Primitive {
        Primitive::Line { from: Dot { x: FRAME_INSET, y }, to: Dot { x: self.right(), y }, role }
    }

    /// The area of the bars down between two dots.
    pub(super) fn bars_area(&self, (top, bottom): (u32, u32)) -> DotArea {
        DotArea { left: self.left, top, width: self.width, height: bottom - top }
    }

    fn right(&self) -> u32 {
        self.left + self.width
    }

    /// The columns of the name of a drum of a kit, which starts where the name of its track does.
    pub(super) fn drum_name_columns(&self) -> usize {
        (self.left - NAME_LEFT) as usize / DOTS_ACROSS as usize - 1
    }
}
