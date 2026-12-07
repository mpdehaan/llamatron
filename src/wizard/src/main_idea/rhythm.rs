// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main idea's rhythm, written first (WIZ-28.24): six families of two-bar rows, each note a start and a length
//! in eighths, every row ending on a long note. Each family has two rows, and each row is also tried with one of its
//! shorter notes split in two, the note drawn by the song's seed: four rows a family, twenty-four in all.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::tune::eighths;

/// A row of notes, each its start and its length in ticks from the row's start; the families' templates are written
/// in eighths and read as ticks.
pub type Row = Vec<(usize, usize)>;

/// The shortest note that can be split in two: two eighths.
const SPLITTABLE: usize = eighths(2);

/// A family of hook rhythms (HOOKS, "Building a Sung Hook").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RhythmFamily {
    /// On the beat, with long notes.
    OnTheBeat,
    /// Pushed an eighth ahead of beats 3 and 1.
    Pushed,
    /// Starting on short notes that lead into beat 3.
    PickedUp,
    /// Starting just after beat 1.
    AfterTheDownbeat,
    /// Three, three and two eighths.
    ThreeThreeTwo,
    /// Even eighths with one gap.
    EvenWithAGap,
}

pub const RHYTHM_FAMILIES: [RhythmFamily; 6] = [
    RhythmFamily::OnTheBeat,
    RhythmFamily::Pushed,
    RhythmFamily::PickedUp,
    RhythmFamily::AfterTheDownbeat,
    RhythmFamily::ThreeThreeTwo,
    RhythmFamily::EvenWithAGap,
];

/// The rows each family has as written.
const ROWS_A_FAMILY: usize = 2;
/// Each family's rows, each note its start and its length in eighths.
type Templates = [&'static [(usize, usize)]; ROWS_A_FAMILY];

#[rustfmt::skip]
static ON_THE_BEAT: Templates = [
    &[(0, 2), (2, 2), (4, 4), (8, 2), (10, 2), (12, 4)],
    &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 8)],
];
#[rustfmt::skip]
static PUSHED: Templates = [
    &[(0, 2), (2, 1), (3, 5), (8, 2), (10, 1), (11, 5)],
    &[(0, 1), (1, 2), (3, 4), (7, 1), (8, 8)],
];
#[rustfmt::skip]
static PICKED_UP: Templates = [
    &[(2, 1), (3, 1), (4, 4), (10, 1), (11, 1), (12, 4)],
    &[(1, 1), (2, 1), (3, 1), (4, 4), (8, 8)],
];
#[rustfmt::skip]
static AFTER_THE_DOWNBEAT: Templates = [
    &[(1, 1), (2, 2), (4, 4), (9, 1), (10, 2), (12, 4)],
    &[(1, 1), (2, 1), (3, 1), (4, 2), (6, 2), (9, 7)],
];
#[rustfmt::skip]
static THREE_THREE_TWO: Templates = [
    &[(0, 3), (3, 3), (6, 2), (8, 8)],
    &[(0, 3), (3, 3), (6, 2), (8, 3), (11, 5)],
];
#[rustfmt::skip]
static EVEN_WITH_A_GAP: Templates = [
    &[(0, 1), (1, 1), (2, 1), (4, 1), (5, 1), (6, 2), (8, 8)],
    &[(0, 1), (1, 1), (2, 1), (3, 1), (5, 1), (6, 1), (7, 1), (8, 8)],
];

impl RhythmFamily {
    /// The family's two rows.
    fn templates(self) -> &'static Templates {
        match self {
            RhythmFamily::OnTheBeat => &ON_THE_BEAT,
            RhythmFamily::Pushed => &PUSHED,
            RhythmFamily::PickedUp => &PICKED_UP,
            RhythmFamily::AfterTheDownbeat => &AFTER_THE_DOWNBEAT,
            RhythmFamily::ThreeThreeTwo => &THREE_THREE_TWO,
            RhythmFamily::EvenWithAGap => &EVEN_WITH_A_GAP,
        }
    }

    /// The family's four rows: each of its two, as written and with one shorter note split in two.
    pub fn rows(self, generator: &mut MersenneTwister) -> Vec<Row> {
        let mut rows = Vec::new();
        for template in self.templates() {
            let row: Row = template
                .iter()
                .map(|(start, length)| (eighths(*start), eighths(*length)))
                .collect();
            rows.push(split_one(&row, generator));
            rows.push(row);
        }
        rows
    }
}

/// A row with one of its notes before the last, of two eighths or more, split into two halves; the row itself where
/// none can be split.
fn split_one(row: &Row, generator: &mut MersenneTwister) -> Row {
    let last = row.len().saturating_sub(1);
    let splittable: Vec<usize> = (0..last)
        .filter(|place| row[*place].1 >= SPLITTABLE)
        .collect();
    if splittable.is_empty() {
        return row.clone();
    }
    let place = *generator.choice(&splittable);
    let (start, length) = row[place];
    let first = length / 2;
    let mut split = row.clone();
    split.splice(
        place..=place,
        [(start, first), (start + first, length - first)],
    );
    split
}
