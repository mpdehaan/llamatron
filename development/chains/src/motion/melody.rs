// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A score's melody as phrases, for measuring how it moves. Only the top staff is read, and only the highest note at
//! each moment, so that the bass and the chords are left out. A bar where the top staff only accompanies, in block
//! chords or in broken chords, is left out too. A phrase breaks at a rest of a beat or more, after a note of half a bar
//! or more, and at a bar left out. Each note knows its degree of the key, whether it lands on a strong beat, and
//! whether it is in the movement's opening theme.

use std::collections::BTreeSet;

use llamatron_importers::keys::degree_of;
use llamatron_math::Rational;
use llamatron_names::file_format::NamedProgression;

use crate::figures::{key_stretches, KeyStretch};
use crate::kern::Score;

/// The bars from the first bar line that are the movement's opening theme.
const THEME_BARS: i128 = 8;
/// A moment of the top staff with this many notes or more is a chord.
const CHORD_NOTES: usize = 3;
/// A bar is broken chords when it has this many moments or more on this many pitch classes or fewer.
const BROKEN_CHORD_MOMENTS: usize = 6;
const BROKEN_CHORD_CLASSES: usize = 3;
const HALF_STEPS_AN_OCTAVE: i64 = 12;
/// A bar's middle is a strong beat as well as its start when its beats are an even count, a multiple of this.
const EVEN_BEATS: i128 = 2;
/// A bar's halves: a note of one or more ends a phrase, and the second starts on the bar's middle.
const HALVES_A_BAR: i128 = 2;

/// One note of a melody, as its motion is measured.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MelodyNote {
    pub(crate) pitch: i64,
    /// The degree of the key, 1 to 7, or None for a note outside the key.
    pub(crate) degree: Option<i64>,
    pub(crate) is_strong: bool,
    pub(crate) in_theme: bool,
    /// The note's place among the score's moments, in order, which the score's figures share.
    pub(crate) moment: usize,
    /// Whether the note's key is minor.
    pub(crate) is_minor: bool,
}

/// A score's melody: its phrases, its middle pitch, and how many moments were read and left out.
pub(crate) struct Melody {
    pub(crate) phrases: Vec<Vec<MelodyNote>>,
    pub(crate) middle: i64,
    pub(crate) moments_read: u64,
    pub(crate) moments_left_out: u64,
}

/// One moment of the top staff: when its highest note starts and ends, that note's pitch, how many notes start then,
/// and its bar from the first bar line.
struct Moment {
    start: Rational,
    end: Rational,
    pitch: i64,
    notes: usize,
    bar: i128,
}

/// The phrases being gathered, the one open, and the melody's tally.
struct PhraseBuilder<'a> {
    score: &'a Score,
    keys: Vec<KeyStretch>,
    phrases: Vec<Vec<MelodyNote>>,
    open: Vec<MelodyNote>,
    open_end: Option<Rational>,
}

/// A score's melody, as phrases.
pub(crate) fn melody_of(score: &Score) -> Melody {
    let moments = top_moments(score);
    let left_out = accompanying_bars(&moments);
    let mut builder = PhraseBuilder {
        score,
        keys: key_stretches(score),
        phrases: Vec::new(),
        open: Vec::new(),
        open_end: None,
    };
    let mut moments_left_out = 0;
    for (place, moment) in moments.iter().enumerate() {
        if left_out.contains(&moment.bar) {
            moments_left_out += 1;
            builder.close();
            continue;
        }
        builder.add(moment, place);
    }
    builder.close();
    let middle = middle_pitch(&builder.phrases);
    Melody {
        phrases: builder.phrases,
        middle,
        moments_read: moments.len() as u64,
        moments_left_out,
    }
}

/// Each moment of the top staff, in order, with its highest note.
fn top_moments(score: &Score) -> Vec<Moment> {
    let mut top = score.top_staff_notes();
    top.sort_by(|first, second| {
        first
            .start
            .cmp(&second.start)
            .then(second.pitch.cmp(&first.pitch))
    });
    let mut moments: Vec<Moment> = Vec::new();
    for note in top {
        if let Some(last) = moments.last_mut().filter(|last| last.start == note.start) {
            last.notes += 1;
            continue;
        }
        moments.push(Moment {
            start: note.start,
            end: note.end,
            pitch: note.pitch,
            notes: 1,
            bar: bar_of(score, note.start),
        });
    }
    moments
}

fn bar_of(score: &Score, time: Rational) -> i128 {
    ((time - score.downbeat) / score.bar).floor()
}

/// The bars where the top staff only accompanies: most of its moments chords, or many moments on few pitch classes.
fn accompanying_bars(moments: &[Moment]) -> BTreeSet<i128> {
    let bars: BTreeSet<i128> = moments.iter().map(|moment| moment.bar).collect();
    bars.into_iter()
        .filter(|bar| accompanies(moments, *bar))
        .collect()
}

fn accompanies(moments: &[Moment], bar: i128) -> bool {
    let in_bar: Vec<&Moment> = moments.iter().filter(|moment| moment.bar == bar).collect();
    let chords = in_bar
        .iter()
        .filter(|moment| moment.notes >= CHORD_NOTES)
        .count();
    let classes: BTreeSet<i64> = in_bar
        .iter()
        .map(|moment| moment.pitch.rem_euclid(HALF_STEPS_AN_OCTAVE))
        .collect();
    let is_block_chords = chords * 2 > in_bar.len();
    let is_broken_chords =
        in_bar.len() >= BROKEN_CHORD_MOMENTS && classes.len() <= BROKEN_CHORD_CLASSES;
    is_block_chords || is_broken_chords
}

/// The median pitch of a melody's notes, or 0 where it has none.
fn middle_pitch(phrases: &[Vec<MelodyNote>]) -> i64 {
    let mut pitches: Vec<i64> = phrases.iter().flatten().map(|note| note.pitch).collect();
    pitches.sort_unstable();
    pitches.get(pitches.len() / 2).copied().unwrap_or(0)
}

impl PhraseBuilder<'_> {
    /// Add a moment's note to the open phrase, closing the phrase first after a rest of a beat or more, and after the
    /// note where it lasts half a bar or more.
    fn add(&mut self, moment: &Moment, place: usize) {
        let rested = self
            .open_end
            .is_some_and(|end| moment.start - end >= self.score.beat);
        if rested {
            self.close();
        }
        let note = self.note_of(moment, place);
        self.open.push(note);
        self.open_end = Some(moment.end);
        if (moment.end - moment.start) * Rational::whole(HALVES_A_BAR) >= self.score.bar {
            self.close();
        }
    }

    fn close(&mut self) {
        if !self.open.is_empty() {
            self.phrases.push(std::mem::take(&mut self.open));
        }
        self.open_end = None;
    }

    fn note_of(&self, moment: &Moment, place: usize) -> MelodyNote {
        let stretch = self.stretch_at(moment.start);
        MelodyNote {
            pitch: moment.pitch,
            degree: stretch.and_then(|stretch| degree_in(moment.pitch, stretch)),
            is_strong: self.is_strong(moment.start),
            in_theme: moment.bar < THEME_BARS,
            moment: place,
            is_minor: stretch.is_some_and(|stretch| stretch.key.kind == NamedProgression::MINOR),
        }
    }

    fn stretch_at(&self, time: Rational) -> Option<&KeyStretch> {
        self.keys
            .iter()
            .find(|stretch| time >= stretch.from && time < stretch.to)
    }

    /// Whether a time is the start of its bar, or its middle in a bar of an even count of beats.
    fn is_strong(&self, time: Rational) -> bool {
        let score = self.score;
        let from_downbeat = time - score.downbeat;
        let into_bar = from_downbeat - score.bar * Rational::whole(bar_of(score, time));
        let beats = score.bar / score.beat;
        let has_strong_middle = beats.is_whole() && beats.numerator() % EVEN_BEATS == 0;
        let middle = score.bar / Rational::whole(HALVES_A_BAR);
        into_bar == Rational::whole(0) || (has_strong_middle && into_bar == middle)
    }
}

/// A pitch's degree of its stretch's key, where the note is in that key.
fn degree_in(pitch: i64, stretch: &KeyStretch) -> Option<i64> {
    match degree_of(pitch, &stretch.key) {
        Some((degree, None, _)) => Some(degree),
        _ => None,
    }
}
