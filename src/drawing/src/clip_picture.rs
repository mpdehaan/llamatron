// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of a pattern a clip shows on Arrange: the notes of its first bars as they are written, or a drum's
//! strikes on its steps, each a box at a share of the picture's width and height.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::kit_hits::{HitStrength, KitHit, PLAIN_HIT};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::playing_clips::PlayingClips;
use llamatron_model::objects::pattern::roll::{Roll, RollContext};
use llamatron_model::objects::pattern::rows::DEFAULT_STEP_VELOCITY;
use llamatron_model::objects::pattern::{Pattern, TIME_SIGNATURE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The parts a picture's width and height are counted in, as many across as a step of any usual bar divides whole.
pub const PICTURE_ACROSS: u16 = 4800;
pub const PICTURE_DOWN: u16 = 240;
/// The most bars of a pattern a picture shows.
const MOST_BARS: i128 = 4;
/// The most rows two pitches one after the other are apart by, so that notes far apart still leave each row tall
/// enough to see.
const MOST_ROWS_APART: i64 = 3;
/// The shortest notes drawn apart, so many to a bar: shorter ones of a row that touch are one box.
const MOST_NOTES_APART: i128 = 32;
/// How much of a note's own length and of a strike's step its box leaves blank before the next, so that two notes of one
/// pitch that touch still read as two, and the most of the picture's width that takes.
const NOTE_PARTING: (i128, u16) = (3, 84);
const STRIKE_PARTING: (i128, u16) = (5, 28);
/// The parts a row is divided into, and how many of them a box fills, the rest parting it from the next.
const PARTS_OF_A_ROW: u16 = 20;
const ROW_PARTS_FILLED: u16 = 17;
/// The fewest rows a melody's picture has.
const LEAST_NOTE_ROWS: u16 = 5;
/// The least height of a note's box, and how much of its row a strike fills by how hard it is.
const LEAST_NOTE_HEIGHT: u16 = 20;
const SOFT_STRIKE_PARTS: u16 = 8;
const MEDIUM_STRIKE_PARTS: u16 = 12;

/// What a picture shows: a melody's notes, or the strikes of a drum or a kit over a ground of their steps.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipPictureKind {
    Notes,
    Strikes,
}

/// The numbers a box is written as: its left, its top, its width and its height.
const NUMBERS_OF_A_BOX: usize = 4;

/// A box of a picture, a note or a strike, in the picture's parts from its left and its top; written as four numbers.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(into = "[u16; NUMBERS_OF_A_BOX]", from = "[u16; NUMBERS_OF_A_BOX]")]
#[ts(type = "[left: number, top: number, width: number, height: number]")]
pub struct PictureBox {
    pub left: u16,
    pub top: u16,
    pub width: u16,
    pub height: u16,
}

impl From<PictureBox> for [u16; NUMBERS_OF_A_BOX] {
    fn from(shown: PictureBox) -> [u16; NUMBERS_OF_A_BOX] {
        [shown.left, shown.top, shown.width, shown.height]
    }
}

impl From<[u16; NUMBERS_OF_A_BOX]> for PictureBox {
    fn from([left, top, width, height]: [u16; NUMBERS_OF_A_BOX]) -> PictureBox {
        PictureBox { left, top, width, height }
    }
}

/// A pattern's picture: the steps across it and the rows down it, how wide a beat is in its parts, and its boxes, row
/// by row from the lowest pitch or sound, each row's from its left.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct ClipPicture {
    pub kind: ClipPictureKind,
    pub steps: u16,
    pub rows: u16,
    pub beat: u16,
    pub boxes: Vec<PictureBox>,
}

/// What a picture is made from: its pattern, the time signature of its bars, and what its notes take from the set
/// around it.
pub struct PictureSource<'a> {
    setlist: &'a Setlist,
    pattern: &'a Pattern,
    context: RollContext,
}

impl<'a> PictureSource<'a> {
    /// What the picture of a pattern is made from in the song of a scope, the clips that play it given; None where the
    /// set has none of its name.
    pub fn of(scope: ReadScope<'a>, clips: &PlayingClips<'_>) -> Option<PictureSource<'a>> {
        let setlist = scope.setlist();
        let pattern = setlist.pattern(clips.pattern())?;
        let context = RollContext::of(scope, clips, pattern);
        Some(PictureSource { setlist, pattern, context })
    }
}

/// A picture beside a copy of what it was made from, so that it is made again only where that changed.
pub struct DrawnPicture {
    pattern: Pattern,
    context: RollContext,
    picture: ClipPicture,
}

impl DrawnPicture {
    pub fn new(source: &PictureSource<'_>) -> DrawnPicture {
        DrawnPicture {
            pattern: source.pattern.clone(),
            context: source.context.clone(),
            picture: ClipPicture::of(source),
        }
    }

    /// Whether a source is the same as the one it was made from.
    pub fn is_of(&self, source: &PictureSource<'_>) -> bool {
        self.context == source.context && self.pattern == *source.pattern
    }

    pub fn picture(&self) -> &ClipPicture {
        &self.picture
    }
}

/// The notes a picture shows, before they are placed on it.
pub(crate) struct PictureNotes {
    kind: ClipPictureKind,
    notes: Vec<PictureNote>,
}

impl PictureNotes {
    /// The notes of a roll: a melody's as long as they last, and a drum's strikes on their steps.
    pub(crate) fn of_roll(roll: &Roll<'_>) -> PictureNotes {
        match roll.pattern.is_drum() {
            true => PictureNotes { kind: ClipPictureKind::Strikes, notes: drum_strikes(roll) },
            false => PictureNotes { kind: ClipPictureKind::Notes, notes: melody_notes(roll) },
        }
    }

    /// The strikes on the first steps of a kit's pattern.
    pub(crate) fn of_kit(pattern: &Pattern, steps: usize) -> PictureNotes {
        PictureNotes { kind: ClipPictureKind::Strikes, notes: kit_strikes(pattern, steps) }
    }

    fn rows(&self, steps: i128) -> PictureRows {
        PictureRows::of(&self.notes, steps, self.kind)
    }

    /// The boxes of the notes on so many steps, with so many steps to a bar, row by row from the lowest.
    pub(crate) fn whole_pattern_boxes(&self, count: i128, bar: Rational) -> Vec<PictureBox> {
        PictureSteps { count, bar }.boxes(&self.notes, &self.rows(count), self.kind)
    }
}

impl ClipPicture {
    /// The picture made from a source.
    fn of(source: &PictureSource<'_>) -> ClipPicture {
        let PictureSource { setlist, pattern, context } = source;
        let signature = pattern.get(&TIME_SIGNATURE);
        let beat = Rational::new(1, signature.unit().into()) / context.step_size;
        let bar = beat * Rational::whole(signature.beats().into());
        let steps = pattern.step_count().min((bar * Rational::whole(MOST_BARS)).ceil()).max(1);
        let across = PictureSteps { count: steps, bar };
        let shown = match pattern.get(&TRACK_TYPE) {
            TrackType::Kit => PictureNotes::of_kit(pattern, steps as usize),
            TrackType::Drum | TrackType::Normal => {
                PictureNotes::of_roll(&Roll::within(setlist, pattern, context.clone()))
            }
        };
        let (kind, rows) = (shown.kind, shown.rows(steps));
        let boxes = across.boxes(&shown.notes, &rows, kind);
        let beat = across.parts(beat);
        ClipPicture { kind, steps: steps as u16, rows: rows.count, beat, boxes }
    }
}

/// A note or a strike before it is placed: its pitch or its sound, where it starts and ends in steps, and how many
/// parts of its row it fills.
struct PictureNote {
    pitch: i64,
    start: Rational,
    end: Rational,
    row_parts: u16,
}

impl PictureNote {
    fn length(&self) -> Rational {
        self.end - self.start
    }

    /// A strike on a step, as tall as it is hard.
    fn strike(sound: i64, step: usize, hit: KitHit) -> PictureNote {
        let row_parts = match hit.strength() {
            HitStrength::Soft => SOFT_STRIKE_PARTS,
            HitStrength::Medium => MEDIUM_STRIKE_PARTS,
            HitStrength::Hard => ROW_PARTS_FILLED,
        };
        let start = Rational::whole(step as i128);
        PictureNote { pitch: sound, start, end: start + Rational::whole(1), row_parts }
    }
}

/// A melody's notes as the piano roll draws them, a chord's all.
fn melody_notes(roll: &Roll<'_>) -> Vec<PictureNote> {
    roll.notes()
        .map(|note| PictureNote {
            pitch: note.pitch(),
            start: Rational::whole(note.first_step() as i128),
            end: note.end(),
            row_parts: ROW_PARTS_FILLED,
        })
        .collect()
}

/// A drum's strikes, on a row for each note it is played at.
fn drum_strikes(roll: &Roll<'_>) -> Vec<PictureNote> {
    let velocity = |step| {
        let own = value(roll.pattern, PatternRowWords::VELOCITY, step).and_then(Data::as_i64);
        own.unwrap_or(DEFAULT_STEP_VELOCITY)
    };
    roll.notes()
        .map(|note| {
            let step = note.first_step();
            let hit = KitHit { velocity: velocity(step), ..PLAIN_HIT };
            PictureNote::strike(note.pitch(), step, hit)
        })
        .collect()
}

/// A kit's strikes on its first steps, on a row for each sound struck anywhere in the pattern.
fn kit_strikes(pattern: &Pattern, steps: usize) -> Vec<PictureNote> {
    let hits = pattern.hits();
    let mut sounds = hits.sounds();
    sounds.sort_unstable();
    let strikes_of = |sound: i64| {
        (0..steps).filter_map(move |step| {
            hits.at(sound, step).map(|hit| PictureNote::strike(sound, step, hit))
        })
    };
    sounds.into_iter().flat_map(strikes_of).collect()
}

/// The rows down a picture: the row of each pitch shown, from the lowest, and how many there are.
struct PictureRows {
    of_pitches: Vec<(i64, u16)>,
    count: u16,
}

impl PictureRows {
    /// The rows of the notes that start in the first so many steps, two pitches far apart drawn a few rows apart; a
    /// melody of a few pitches in the middle of rows enough that a note still looks like one.
    fn of(notes: &[PictureNote], steps: i128, kind: ClipPictureKind) -> PictureRows {
        let shown = notes.iter().filter(|note| note.start < Rational::whole(steps));
        let pitches: BTreeSet<i64> = shown.map(|note| note.pitch).collect();
        let mut of_pitches: Vec<(i64, u16)> = Vec::with_capacity(pitches.len());
        for pitch in pitches {
            let row = of_pitches
                .last()
                .map_or(0, |(below, row)| row + (pitch - below).clamp(1, MOST_ROWS_APART) as u16);
            of_pitches.push((pitch, row));
        }
        let filled = of_pitches.last().map_or(1, |(_, row)| row + 1);
        let count = match kind {
            ClipPictureKind::Notes => filled.max(LEAST_NOTE_ROWS),
            ClipPictureKind::Strikes => filled,
        };
        for (_, row) in &mut of_pitches {
            *row += (count - filled) / 2;
        }
        PictureRows { of_pitches, count }
    }

    fn row(&self, pitch: i64) -> Option<u16> {
        let at = self.of_pitches.binary_search_by_key(&pitch, |(shown, _)| *shown).ok()?;
        Some(self.of_pitches[at].1)
    }

    /// The top and the height of what fills so many parts of a row, from the row's foot up, a note at least tall
    /// enough to see; the rows of notes taller than a row are spread evenly from the picture's foot to its top all the same.
    fn span(&self, row: u16, row_parts: u16, kind: ClipPictureKind) -> (u16, u16) {
        let filled = PICTURE_DOWN * row_parts / (self.count * PARTS_OF_A_ROW);
        let height = match kind {
            ClipPictureKind::Notes => filled.max(LEAST_NOTE_HEIGHT),
            ClipPictureKind::Strikes => filled.max(1),
        };
        let highest_foot = height.max(PICTURE_DOWN / self.count);
        let foot = PICTURE_DOWN - row * (PICTURE_DOWN - highest_foot) / (self.count - 1).max(1);
        (foot - height, height)
    }
}

/// The steps across a picture, and how many of them a bar has.
struct PictureSteps {
    count: i128,
    bar: Rational,
}

impl PictureSteps {
    /// So many steps in the picture's parts, no more than its width.
    fn parts(&self, steps: Rational) -> u16 {
        let across = steps * Rational::whole(PICTURE_ACROSS.into()) / Rational::whole(self.count);
        across.round().clamp(0, PICTURE_ACROSS.into()) as u16
    }

    /// Whether a note is too short to tell from the next, so that those of a row that touch are drawn as one.
    fn is_joined(&self, note: &PictureNote) -> bool {
        note.length() * Rational::whole(MOST_NOTES_APART) < self.bar
    }

    /// What a note's box leaves blank before the next.
    fn parting(&self, note: &PictureNote, kind: ClipPictureKind) -> u16 {
        if self.is_joined(note) {
            return 0;
        }
        let (share, most) = match kind {
            ClipPictureKind::Notes => NOTE_PARTING,
            ClipPictureKind::Strikes => STRIKE_PARTING,
        };
        self.parts(note.length() / Rational::whole(share)).min(most)
    }

    /// The boxes of the notes that start on the picture, row by row, those too short to tell apart joined.
    fn boxes(
        &self,
        notes: &[PictureNote],
        rows: &PictureRows,
        kind: ClipPictureKind,
    ) -> Vec<PictureBox> {
        let mut boxes: Vec<PictureBox> = Vec::with_capacity(notes.len());
        for note in notes.iter().filter(|note| note.start < Rational::whole(self.count)) {
            let Some(row) = rows.row(note.pitch) else { continue };
            let (top, height) = rows.span(row, note.row_parts, kind);
            let left = self.parts(note.start);
            let parting = self.parting(note, kind);
            let width = (self.parts(note.end) - left).saturating_sub(parting).max(1);
            match boxes.last_mut() {
                Some(last)
                    if self.is_joined(note)
                        && (last.top, last.height) == (top, height)
                        && last.left + last.width >= left =>
                {
                    last.width = left + width - last.left;
                }
                _ => boxes.push(PictureBox { left, top, width, height }),
            }
        }
        boxes
    }
}
