// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Short melodic figures counted across the corpus: each half bar and each bar of a phrase, as its notes' degrees of the
//! key with their accidentals, each note's role in the chord under it, and their starts in sixteenths from the span's
//! start, kept apart by major and minor and by the figure's place in its phrase. A figure is kept only when it is found
//! in enough pieces by enough composers that it cannot replay a passage; only counts are kept.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use llamatron_math::Rational;

use crate::figures::Figure;
use crate::kern::Score;
use crate::motion::melody::{Melody, MelodyNote};
use crate::texts::{
    MSG_BAR_SPAN, MSG_CLOSER, MSG_FIFTH_ROLE, MSG_HALF_BAR_SPAN, MSG_MAJOR, MSG_MIDDLE, MSG_MINOR,
    MSG_NOT_IN_CHORD, MSG_NO_CHORD, MSG_OPENER, MSG_ROOT_ROLE, MSG_SEVENTH_ROLE, MSG_THIRD_ROLE,
};

/// The least pieces and composers a figure is found in to be kept.
pub(crate) const LEAST_PIECES: usize = 5;
pub(crate) const LEAST_COMPOSERS: usize = 2;
/// The fewest notes a figure has.
const LEAST_NOTES: usize = 2;
const SIXTEENTHS_A_WHOLE: i128 = 16;
/// A bar is split into halves for the half-bar figures only when its beats are an even count.
const HALVES_A_BAR: i128 = 2;
/// The half steps above a chord's root of its third, fifth and seventh.
const THIRDS: [i64; 2] = [3, 4];
const FIFTH: i64 = 7;
const SEVENTHS: [i64; 2] = [10, 11];

/// The mode of a figure's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Mode {
    Major,
    Minor,
}

pub(crate) const MODES: [Mode; 2] = [Mode::Major, Mode::Minor];

impl Mode {
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Mode::Major => MSG_MAJOR,
            Mode::Minor => MSG_MINOR,
        }
    }
}

/// How long a figure is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Span {
    HalfBar,
    Bar,
}

pub(crate) const SPANS: [Span; 2] = [Span::HalfBar, Span::Bar];

impl Span {
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Span::HalfBar => MSG_HALF_BAR_SPAN,
            Span::Bar => MSG_BAR_SPAN,
        }
    }
}

/// Where in its phrase a figure stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Place {
    Opener,
    Middle,
    Closer,
}

pub(crate) const PLACES: [Place; 3] = [Place::Opener, Place::Middle, Place::Closer];

impl Place {
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Place::Opener => MSG_OPENER,
            Place::Middle => MSG_MIDDLE,
            Place::Closer => MSG_CLOSER,
        }
    }
}

/// A note's role in the chord under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Role {
    Root,
    Third,
    Fifth,
    Seventh,
    NotInChord,
    NoChord,
}

impl Role {
    pub(crate) fn shown(self) -> &'static str {
        match self {
            Role::Root => MSG_ROOT_ROLE,
            Role::Third => MSG_THIRD_ROLE,
            Role::Fifth => MSG_FIFTH_ROLE,
            Role::Seventh => MSG_SEVENTH_ROLE,
            Role::NotInChord => MSG_NOT_IN_CHORD,
            Role::NoChord => MSG_NO_CHORD,
        }
    }

    fn of(chord_steps: Option<i64>) -> Role {
        match chord_steps {
            None => Role::NoChord,
            Some(0) => Role::Root,
            Some(steps) if THIRDS.contains(&steps) => Role::Third,
            Some(FIFTH) => Role::Fifth,
            Some(steps) if SEVENTHS.contains(&steps) => Role::Seventh,
            Some(_) => Role::NotInChord,
        }
    }
}

/// One note of a figure: its start in sixteenths from the span's start, its degree with any accidental, and its role.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct FigureNote {
    pub(crate) start: i128,
    pub(crate) degree: String,
    pub(crate) role: Role,
}

/// What a figure is counted by: its key's mode, its span, its place, and its notes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct FigureKey {
    pub(crate) mode: Mode,
    pub(crate) span: Span,
    pub(crate) place: Place,
    pub(crate) notes: Vec<FigureNote>,
}

/// How often a figure was found, and in which pieces and collections.
#[derive(Clone, Debug, Default)]
pub(crate) struct FigureTally {
    pub(crate) count: u64,
    pub(crate) pieces: BTreeSet<usize>,
    pub(crate) collections: BTreeSet<usize>,
}

/// Where a piece's figures come from: its score, its figures from the chain builder, its melody, and which piece and
/// collection it is.
pub(crate) struct PieceFigures<'a> {
    pub(crate) score: &'a Score,
    pub(crate) figures: &'a [Figure],
    pub(crate) melody: &'a Melody,
    pub(crate) piece: usize,
    pub(crate) collection: usize,
}

/// Every figure found, with its tally.
#[derive(Default)]
pub(crate) struct FigureCounts {
    pub(crate) tallies: BTreeMap<FigureKey, FigureTally>,
}

impl FigureCounts {
    /// Count a piece's figures: each half bar, where its bar has an even count of beats, and each bar of each phrase.
    pub(crate) fn add_piece(&mut self, piece: &PieceFigures<'_>) {
        let beats = piece.score.bar / piece.score.beat;
        let halves = beats.is_whole() && beats.numerator() % HALVES_A_BAR == 0;
        for phrase in &piece.melody.phrases {
            self.add_spans(piece, phrase, Span::Bar);
            if halves {
                self.add_spans(piece, phrase, Span::HalfBar);
            }
        }
    }

    /// The figures kept, found in enough pieces and collections, most found first, for one mode, span and place.
    pub(crate) fn kept(
        &self,
        mode: Mode,
        span: Span,
        place: Place,
    ) -> Vec<(&FigureKey, &FigureTally)> {
        let mut kept: Vec<(&FigureKey, &FigureTally)> = self
            .tallies
            .iter()
            .filter(|(key, tally)| {
                key.mode == mode && key.span == span && key.place == place && is_kept(tally)
            })
            .collect();
        kept.sort_by_key(|(_, tally)| Reverse(tally.count));
        kept
    }

    fn add_spans(&mut self, piece: &PieceFigures<'_>, phrase: &[MelodyNote], span: Span) {
        let length = span_length(piece.score, span);
        let mut groups: BTreeMap<i128, Vec<&MelodyNote>> = BTreeMap::new();
        for note in phrase {
            let start = start_of(piece, note);
            groups
                .entry((start / length).floor())
                .or_default()
                .push(note);
        }
        let (Some(first), Some(last)) = (phrase.first(), phrase.last()) else {
            return;
        };
        for (number, notes) in &groups {
            let place = place_of(notes, first.moment, last.moment);
            let span_start = length * Rational::whole(*number);
            self.add_figure(
                piece,
                &FigureSpan {
                    span,
                    place,
                    span_start,
                    notes,
                },
            );
        }
    }

    fn add_figure(&mut self, piece: &PieceFigures<'_>, found: &FigureSpan<'_>) {
        let Some(first) = found.notes.first() else {
            return;
        };
        if found.notes.len() < LEAST_NOTES {
            return;
        }
        let notes = found
            .notes
            .iter()
            .map(|note| figure_note(piece, note, found.span_start))
            .collect();
        let key = FigureKey {
            mode: if first.is_minor {
                Mode::Minor
            } else {
                Mode::Major
            },
            span: found.span,
            place: found.place,
            notes,
        };
        let tally = self.tallies.entry(key).or_default();
        tally.count += 1;
        tally.pieces.insert(piece.piece);
        tally.collections.insert(piece.collection);
    }
}

/// One span of a phrase found: its length, its place in the phrase, its start, and its notes.
struct FigureSpan<'a> {
    span: Span,
    place: Place,
    span_start: Rational,
    notes: &'a [&'a MelodyNote],
}

fn is_kept(tally: &FigureTally) -> bool {
    tally.pieces.len() >= LEAST_PIECES && tally.collections.len() >= LEAST_COMPOSERS
}

/// A span's length in whole notes.
fn span_length(score: &Score, span: Span) -> Rational {
    match span {
        Span::Bar => score.bar,
        Span::HalfBar => score.bar / Rational::whole(HALVES_A_BAR),
    }
}

/// A note's start, in whole notes from the first bar line.
fn start_of(piece: &PieceFigures<'_>, note: &MelodyNote) -> Rational {
    piece
        .figures
        .get(note.moment)
        .map_or(Rational::whole(0), |figure| {
            piece.score.bar * Rational::whole(figure.bar - 1)
                + figure.step / Rational::whole(SIXTEENTHS_A_WHOLE)
        })
}

/// Opener where the span holds the phrase's first note, closer where it holds its last, and middle otherwise.
fn place_of(notes: &[&MelodyNote], first: usize, last: usize) -> Place {
    if notes.iter().any(|note| note.moment == last) {
        return Place::Closer;
    }
    if notes.iter().any(|note| note.moment == first) {
        return Place::Opener;
    }
    Place::Middle
}

fn figure_note(piece: &PieceFigures<'_>, note: &MelodyNote, span_start: Rational) -> FigureNote {
    let figure = piece.figures.get(note.moment);
    let from_span = start_of(piece, note) - span_start;
    FigureNote {
        start: (from_span * Rational::whole(SIXTEENTHS_A_WHOLE)).floor(),
        degree: figure
            .map(|figure| figure.key_degree.clone())
            .unwrap_or_default(),
        role: Role::of(figure.and_then(|figure| figure.chord_steps)),
    }
}
