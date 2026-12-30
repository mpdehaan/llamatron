// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phrasing generator: a tune delivered as a singer or a horn player delivers it,
//! in lines, each growing toward its main note and falling away, a breath after it. No note is left out, no pitch changes
//! and nothing is drawn by chance.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::generators::phrasing::{BREATH, LINE_BARS, RISE_AND_FALL};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_strings::errors;
use llamatron_strings::utils::pairs::push_onto;

use crate::clip::Clip;
use crate::error::{RenderError, Rendered};
use crate::generators::parts::{parts_of, ClipEvent};
use crate::units::HALVES;

/// A line's loudness, as a share of its depth: at its first note, at its last, at its main note, and what a note on a
/// bar's start adds.
const START_HEIGHT: Rational = Rational::from_lowest_terms(-2, 5);
const END_HEIGHT: Rational = Rational::from_lowest_terms(-4, 5);
const MAIN_HEIGHT: Rational = Rational::whole(1);
const BAR_START_RISE: Rational = Rational::from_lowest_terms(1, 5);

pub(crate) struct Phrasing {
    line: Rational,
    bar: Rational,
    breath: Rational,
    /// The velocity that a height of one stands for.
    depth: Rational,
}

impl Phrasing {
    pub(crate) fn of(settings: &GeneratorSettings, bar: Rational) -> Rendered<Phrasing> {
        let line_bars = i128::from(settings.get(&LINE_BARS));
        if line_bars <= 0 {
            return Err(RenderError::Refused(errors::ERR_PHRASING_LINES_TOO_SHORT.to_string()));
        }
        // Rise and fall is how much softer the last note is than the main one.
        let fall = Rational::whole(settings.get(&RISE_AND_FALL).into());
        Ok(Phrasing {
            line: bar * Rational::whole(line_bars),
            bar,
            breath: settings.get(&BREATH),
            depth: fall / (MAIN_HEIGHT - END_HEIGHT),
        })
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let mut parts = parts_of(&clip.resolved_sounds()?);
        let mut lines: Vec<(i128, Vec<usize>)> = Vec::new();
        for (place, part) in parts.iter().enumerate() {
            if part.is_note() {
                push_onto(&mut lines, (part.start / self.line).floor(), place);
            }
        }
        lines.sort_by_key(|(number, _)| *number);
        for (_, line) in &lines {
            self.take_breath(&mut parts[line[line.len() - 1]]);
            self.shape_loudness(&mut parts, line);
        }
        let sounds = parts.iter().flat_map(ClipEvent::sounds).collect();
        Ok(Clip { sounds, ..clip.clone() })
    }

    /// A line's last note shortened for the breath after it, by no more than half the note, and by nothing where the tune
    /// already rests or the note sounds on into the next line.
    fn take_breath(&self, last: &mut ClipEvent) {
        let line_end = Rational::whole((last.start / self.line).floor() + 1) * self.line;
        let silence = line_end - (last.start + last.heard);
        let wanted = self.breath - silence;
        if silence >= Rational::ZERO && wanted > Rational::ZERO {
            last.heard = last.heard - wanted.min(last.heard * Rational::new(1, HALVES));
        }
    }

    /// A line risen to its main note and fallen away, a note on a bar's start a little louder.
    fn shape_loudness(&self, parts: &mut [ClipEvent], line: &[usize]) {
        if self.depth == Rational::ZERO {
            return;
        }
        let main = parts[self.main_note(parts, line)].start;
        let first = parts[line[0]].start;
        let last = parts[line[line.len() - 1]].start;
        let share = |start: Rational, first: Rational, last: Rational| {
            if last == first {
                Rational::whole(1)
            } else {
                (start - first) / (last - first)
            }
        };
        for place in line {
            let start = parts[*place].start;
            let mut height = if start <= main {
                START_HEIGHT + (MAIN_HEIGHT - START_HEIGHT) * share(start, first, main)
            } else {
                MAIN_HEIGHT + (END_HEIGHT - MAIN_HEIGHT) * share(start, main, last)
            };
            if (start / self.bar).is_whole() {
                height = height + BAR_START_RISE;
            }
            parts[*place].louder_by(((height - MAIN_HEIGHT) * self.depth).round() as i64);
        }
    }

    /// The note a line grows toward: its longest note starting on a bar's start or middle in the line's second half, the
    /// higher and then the later of two as long; or the longest in the second half; or the longest of all.
    fn main_note(&self, parts: &[ClipEvent], line: &[usize]) -> usize {
        let middle = Rational::whole((parts[line[0]].start / self.line).floor()) * self.line
            + self.line / Rational::whole(HALVES);
        let late: Vec<usize> =
            line.iter().copied().filter(|place| parts[*place].start >= middle).collect();
        let half_bar = self.bar / Rational::whole(HALVES);
        let strong: Vec<usize> = late
            .iter()
            .copied()
            .filter(|place| (parts[*place].start / half_bar).is_whole())
            .collect();
        let chosen = if !strong.is_empty() {
            strong
        } else if !late.is_empty() {
            late
        } else {
            line.to_vec()
        };
        let weight =
            |place: &usize| (parts[*place].heard, parts[*place].pitch(), parts[*place].start);
        // The first of the heaviest, as Python's max takes it.
        let mut best = chosen[0];
        for place in &chosen[1..] {
            if weight(place) > weight(&best) {
                best = *place;
            }
        }
        best
    }
}
