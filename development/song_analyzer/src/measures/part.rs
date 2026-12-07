// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What one part does in one section: how many notes, how loud and how even, how high and low, how long, how many at
//! once, where in the beat they start, how far they push against it, how varied they are, how many of its bars repeat
//! another, and how much of the section it rests (WIZ-60.10, WIZ-60.16, WIZ-60.37).

use std::collections::BTreeSet;

use llamatron_importers::reading::PartNote;
use llamatron_math::rational::Rational;

use crate::grid::{onset_place, onset_row, syncopation, ONSET_PLACES};
use crate::heard::{HeardSong, Section};
use crate::roles::{overlaps, sounding_at};

/// One part's measures in one section.
pub(crate) struct PartMeasure {
    pub(crate) notes_a_bar: f64,
    pub(crate) mean_velocity: f64,
    pub(crate) velocity_spread: i64,
    pub(crate) lowest: i64,
    pub(crate) highest: i64,
    pub(crate) beats_long: f64,
    pub(crate) most_at_once: usize,
    pub(crate) onset_shares: [f64; ONSET_PLACES],
    pub(crate) syncopation: Option<f64>,
    pub(crate) pitch_count: usize,
    pub(crate) rhythm_count: usize,
    pub(crate) same_bar_share: f64,
    pub(crate) rest_share: f64,
}

impl PartMeasure {
    /// The measures of some notes of one section, or None when it has no notes.
    pub(crate) fn of(
        notes: &[PartNote],
        section: &Section,
        song: &HeardSong,
    ) -> Option<PartMeasure> {
        let pitches: BTreeSet<i64> = notes.iter().map(|note| note.pitch).collect();
        let velocities: Vec<i64> = notes.iter().map(|note| note.velocity).collect();
        let lengths: f64 = notes
            .iter()
            .map(|note| (note.end - note.start).to_float())
            .sum();
        Some(PartMeasure {
            notes_a_bar: notes.len() as f64 / song.bars_in(section),
            mean_velocity: mean(&velocities),
            velocity_spread: velocities.iter().max()? - velocities.iter().min()?,
            lowest: *pitches.first()?,
            highest: *pitches.last()?,
            beats_long: lengths / notes.len() as f64 / song.beat.to_float(),
            most_at_once: notes.iter().map(|note| sounding_at(notes, note)).max()?,
            onset_shares: onset_shares(notes, song.beat),
            syncopation: syncopation(notes, section.start, song.bar, song.whole_bars_in(section)),
            pitch_count: pitches.len(),
            rhythm_count: onset_row(notes, section.start, song.bar).len(),
            same_bar_share: same_bar_share(notes, section, song.bar),
            rest_share: rest_share(notes, section),
        })
    }
}

pub(crate) fn mean(values: &[i64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<i64>() as f64 / values.len() as f64
}

/// A count as a share of a total, none of nothing.
pub(crate) fn share(count: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    count as f64 / total as f64
}

pub(crate) fn onset_shares(notes: &[PartNote], beat: Rational) -> [f64; ONSET_PLACES] {
    let mut counts = [0usize; ONSET_PLACES];
    for note in notes {
        counts[onset_place(note.start, beat)] += 1;
    }
    counts.map(|count| count as f64 / notes.len().max(1) as f64)
}

/// The share of the section's bars with notes that repeat, note for note, a bar before them in the section.
fn same_bar_share(notes: &[PartNote], section: &Section, bar: Rational) -> f64 {
    let bars = bar_contents(notes, section, bar);
    let played: Vec<&Vec<PartNote>> = bars
        .iter()
        .filter(|contents| !contents.is_empty())
        .collect();
    if played.is_empty() {
        return 0.0;
    }
    let distinct: BTreeSet<&Vec<PartNote>> = played.iter().copied().collect();
    1.0 - distinct.len() as f64 / played.len() as f64
}

/// Each bar's notes, their times counted from the bar's start.
fn bar_contents(notes: &[PartNote], section: &Section, bar: Rational) -> Vec<Vec<PartNote>> {
    let count = (section.length() / bar).ceil().max(0) as usize;
    let mut bars = vec![Vec::new(); count];
    for note in notes {
        let place = ((note.start - section.start) / bar).floor() as usize;
        let bar_start = section.start + bar * Rational::whole(place as i128);
        if let Some(contents) = bars.get_mut(place) {
            contents.push(moved_by(note, bar_start));
        }
    }
    bars
}

fn moved_by(note: &PartNote, start: Rational) -> PartNote {
    PartNote {
        start: note.start - start,
        end: note.end - start,
        pitch: note.pitch,
        velocity: note.velocity,
    }
}

/// The share of the section in which none of the notes sounds.
fn rest_share(notes: &[PartNote], section: &Section) -> f64 {
    let mut sounding = Rational::ZERO;
    let mut covered_to = section.start;
    let mut sorted = notes.to_vec();
    sorted.sort();
    for note in &sorted {
        let from = if note.start > covered_to {
            note.start
        } else {
            covered_to
        };
        let to = if note.end < section.end {
            note.end
        } else {
            section.end
        };
        if to > from {
            sounding = sounding + (to - from);
            covered_to = to;
        }
    }
    1.0 - (sounding / section.length()).to_float()
}

/// Whether a note sounds with any of some others.
pub(crate) fn sounds_with(note: &PartNote, others: &[PartNote]) -> bool {
    others.iter().any(|other| overlaps(note, other))
}
