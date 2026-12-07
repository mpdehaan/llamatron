// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How far apart two sections are in melody, harmony and groove, each 0 to 1 (WIZ-60.22). Melody reads the tunes'
//! first two bars: half from the onsets one has and the other has not, three tenths from the contours' edit distance
//! and a fifth from the degrees'. Harmony reads the chord roots bar by bar: half from their edit distance, three
//! tenths from how differently often they change, capped at one change a bar. Groove reads where the kick, the
//! backbeat, the hats and the bass start in the bar: two fifths the kick's and a fifth each of the rest.

use std::collections::BTreeSet;

use llamatron_importers::keys::MusicalKey;
use llamatron_importers::reading::{MidiPart, PartNote};
use llamatron_math::rational::Rational;
use llamatron_names::file_format::GmDrum;
use llamatron_names::units::PAIR;

use crate::grid::{onset_row, SIXTEENTHS};
use crate::heard::{HeardSong, Section};
use crate::measures::section::SectionMeasure;
use crate::names::HOOK_BARS;
use crate::pitch::scale_step;
use crate::roles::Roles;

const ONSET_WEIGHT: f64 = 0.5;
const CONTOUR_WEIGHT: f64 = 0.3;
const DEGREE_WEIGHT: f64 = 0.2;
const ROOTS_WEIGHT: f64 = 0.5;
const CHANGES_WEIGHT: f64 = 0.3;
const KICK_WEIGHT: f64 = 0.4;
const OTHER_GROOVE_WEIGHT: f64 = 0.2;
/// The rows a groove is compared by: the kick, the backbeat, the time and the bass.
const GROOVE_ROWS: usize = 4;
/// The degrees of a seven-note scale, which a step is folded into.
const DEGREES: i64 = 7;
/// The General MIDI drums of the backbeat (the snares and the clap) and of the time (the hats and the ride).
const BACKBEAT_DRUMS: [i64; 3] = [38, 39, 40];
const TIME_DRUMS: [i64; 5] = [42, 44, 46, 51, 59];

/// One section against another.
pub(crate) struct Distance {
    pub(crate) melody: Option<f64>,
    pub(crate) harmony: f64,
    pub(crate) groove: f64,
}

/// What a section is compared by: the tune's opening onsets and steps, the chord roots and changes, and the rows of
/// the kick, the backbeat, the time and the bass.
struct SectionPrint {
    tune_onsets: BTreeSet<usize>,
    tune_steps: Vec<i64>,
    roots: Vec<Option<i64>>,
    changes_a_bar: f64,
    groove: [BTreeSet<usize>; GROOVE_ROWS],
}

impl SectionPrint {
    fn of(
        song: &HeardSong,
        roles: &Roles,
        key: &MusicalKey,
        section: (&Section, &SectionMeasure),
    ) -> SectionPrint {
        let (section, measure) = section;
        let opening = section.between(
            section.start,
            section.start + song.bar * Rational::whole(HOOK_BARS),
        );
        let tune = roles.tune_notes(&song.parts, &opening);
        SectionPrint {
            tune_onsets: onset_row_over(
                &tune,
                opening.start,
                song.bar * Rational::whole(HOOK_BARS),
            ),
            tune_steps: tune
                .iter()
                .map(|note| scale_step(note.pitch, key))
                .collect(),
            roots: measure.harmony.bar_roots.clone(),
            changes_a_bar: measure.harmony.changes_a_bar,
            groove: groove_rows(song, roles, section),
        }
    }

    fn distance(&self, other: &SectionPrint) -> Distance {
        Distance {
            melody: self.melody_distance(other),
            harmony: ROOTS_WEIGHT * edit_share(&self.roots, &other.roots)
                + CHANGES_WEIGHT * (self.changes_a_bar - other.changes_a_bar).abs().min(1.0),
            groove: groove_distance(&self.groove, &other.groove),
        }
    }

    fn melody_distance(&self, other: &SectionPrint) -> Option<f64> {
        if self.tune_steps.is_empty() || other.tune_steps.is_empty() {
            return None;
        }
        Some(
            ONSET_WEIGHT
                * row_difference(
                    &self.tune_onsets,
                    &other.tune_onsets,
                    SIXTEENTHS * HOOK_BARS as usize,
                )
                + CONTOUR_WEIGHT
                    * edit_share(&contour(&self.tune_steps), &contour(&other.tune_steps))
                + DEGREE_WEIGHT
                    * edit_share(&degrees(&self.tune_steps), &degrees(&other.tune_steps)),
        )
    }
}

/// Each section against the one before it, the first against none.
pub(crate) fn distances_between(
    song: &HeardSong,
    roles: &Roles,
    key: &MusicalKey,
    measures: &[SectionMeasure],
) -> Vec<Option<Distance>> {
    let prints: Vec<SectionPrint> = song
        .sections
        .iter()
        .zip(measures)
        .map(|section| SectionPrint::of(song, roles, key, section))
        .collect();
    (0..prints.len())
        .map(|place| {
            place
                .checked_sub(1)
                .map(|before| prints[before].distance(&prints[place]))
        })
        .collect()
}

/// Where in the bar the kick, the backbeat, the time and the bass start in a section.
fn groove_rows(
    song: &HeardSong,
    roles: &Roles,
    section: &Section,
) -> [BTreeSet<usize>; GROOVE_ROWS] {
    let drums = drum_notes(&song.parts, section);
    let kicks = [GmDrum::KICK, GmDrum::KICK_2];
    let row = |notes: &[PartNote]| onset_row(notes, section.start, song.bar);
    [
        row(&of_drums(&drums, &kicks)),
        row(&of_drums(&drums, &BACKBEAT_DRUMS)),
        row(&of_drums(&drums, &TIME_DRUMS)),
        row(&roles.bass_notes(&song.parts, section)),
    ]
}

fn drum_notes(parts: &[MidiPart], section: &Section) -> Vec<PartNote> {
    parts
        .iter()
        .filter(|part| part.is_drums())
        .flat_map(|part| section.notes_of(part))
        .collect()
}

fn of_drums(notes: &[PartNote], drums: &[i64]) -> Vec<PartNote> {
    notes
        .iter()
        .filter(|note| drums.contains(&note.pitch))
        .copied()
        .collect()
}

/// The sixteenths a span of a given length starts notes on, counted from its start.
fn onset_row_over(notes: &[PartNote], start: Rational, span: Rational) -> BTreeSet<usize> {
    let places = Rational::whole((SIXTEENTHS * HOOK_BARS as usize) as i128);
    notes
        .iter()
        .map(|note| ((note.start - start) / span * places).floor().max(0) as usize)
        .collect()
}

/// The share of a row's places that one row starts a note on and the other does not.
fn row_difference(one: &BTreeSet<usize>, other: &BTreeSet<usize>, places: usize) -> f64 {
    one.symmetric_difference(other).count() as f64 / places as f64
}

fn groove_distance(
    one: &[BTreeSet<usize>; GROOVE_ROWS],
    other: &[BTreeSet<usize>; GROOVE_ROWS],
) -> f64 {
    let weights = [
        KICK_WEIGHT,
        OTHER_GROOVE_WEIGHT,
        OTHER_GROOVE_WEIGHT,
        OTHER_GROOVE_WEIGHT,
    ];
    (0..weights.len())
        .map(|row| weights[row] * row_difference(&one[row], &other[row], SIXTEENTHS))
        .sum()
}

/// Each step's degree of the scale, its octave left out.
fn degrees(steps: &[i64]) -> Vec<i64> {
    steps.iter().map(|step| step.rem_euclid(DEGREES)).collect()
}

/// Each move of a line: up, down or none.
fn contour(steps: &[i64]) -> Vec<i64> {
    steps
        .windows(PAIR)
        .map(|pair| (pair[1] - pair[0]).signum())
        .collect()
}

/// The edit distance between two lists as a share of the longer one's length.
fn edit_share<T: PartialEq>(one: &[T], other: &[T]) -> f64 {
    let longest = one.len().max(other.len());
    if longest == 0 {
        return 0.0;
    }
    edit_distance(one, other) as f64 / longest as f64
}

/// The fewest insertions, deletions and replacements that turn one list into the other.
fn edit_distance<T: PartialEq>(one: &[T], other: &[T]) -> usize {
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (place, item) in one.iter().enumerate() {
        row = next_edit_row(&row, item, other, place + 1);
    }
    row[other.len()]
}

fn next_edit_row<T: PartialEq>(row: &[usize], item: &T, other: &[T], first: usize) -> Vec<usize> {
    let mut next = vec![first];
    for (place, compared) in other.iter().enumerate() {
        let replace = row[place] + usize::from(item != compared);
        next.push(replace.min(row[place + 1] + 1).min(next[place] + 1));
    }
    next
}
