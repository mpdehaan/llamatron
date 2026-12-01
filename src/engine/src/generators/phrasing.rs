// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phrasing generator: a tune delivered as a singer or a horn player delivers it,
//! in lines, each growing toward its main note and falling away, a breath after it, its notes run together or apart. No note
//! is left out, no pitch changes and nothing is drawn by chance.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_names::units::PAIR;
use llamatron_names::{file_format, generator_names};
use llamatron_strings::errors;

use crate::clip::Clip;
use crate::error::{RenderError, Rendered};
use crate::generators::parts::{parts_of, Part};
use crate::units::HALVES;

/// How many bars a line lasts where the settings name none, and a deep breath's length, a quarter of a whole note.
const DEFAULT_LINE_BARS: i128 = 2;
const DEEP_BREATH_DIVISOR: i128 = 4;
/// A quick breath, an eighth note; how much louder a line's main note stands, a lot and a little, in velocity; a note
/// short enough to be halved when choppy, a quarter, and the eighth a longer one gives up; the thirty-second left
/// before a repeated note when flowing; and the line's loudness, in fifths of its depth, at its first note and its last.
const QUICK_BREATH_DIVISOR: i128 = 8;
const DEEP_RISE: i128 = 22;
const GENTLE_RISE: i128 = 10;
const SHORT_NOTE_DIVISOR: i128 = 4;
const CHOPPED_DIVISOR: i128 = 8;
const REPEATED_GAP_DIVISOR: i128 = 32;
const FIFTHS: i128 = 5;
const START_HEIGHT: i128 = -2;
const END_HEIGHT: i128 = -4;

pub struct Phrasing {
    line: Rational,
    bar: Rational,
    breath: Rational,
    depth: i128,
    join: String,
}

impl Phrasing {
    pub fn of(settings: &Data, bar: Rational) -> Rendered<Phrasing> {
        let written = |name: &str, default: &str| {
            settings
                .get(name)
                .filter(|value| !value.is_null())
                .map(Data::as_written)
                .unwrap_or(default.to_string())
        };
        let line_bars = settings
            .get(generator_names::LINE_BARS)
            .and_then(Data::as_whole)
            .unwrap_or(DEFAULT_LINE_BARS);
        let breath = match written(generator_names::BREATH, generator_names::QUICK).as_str() {
            generator_names::NONE => Rational::ZERO,
            generator_names::DEEP => Rational::new(1, DEEP_BREATH_DIVISOR),
            _ => Rational::new(1, QUICK_BREATH_DIVISOR),
        };
        let depth =
            match written(generator_names::RISE_AND_FALL, generator_names::A_LITTLE).as_str() {
                generator_names::NONE => 0,
                generator_names::A_LOT => DEEP_RISE,
                _ => GENTLE_RISE,
            };
        if line_bars <= 0 {
            return Err(RenderError::Refused(
                errors::ERR_PHRASING_LINES_TOO_SHORT.to_string(),
            ));
        }
        Ok(Phrasing {
            line: bar * Rational::whole(line_bars),
            bar,
            breath,
            depth,
            join: written(
                file_format::SetlistSetting::NOTES,
                generator_names::AS_WRITTEN,
            ),
        })
    }

    pub fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let mut parts = parts_of(&clip.resolved_sounds()?);
        let mut lines: Vec<(i128, Vec<usize>)> = Vec::new();
        for (place, part) in parts.iter().enumerate() {
            if part.is_note() {
                let number = (part.start / self.line).floor();
                match lines.iter_mut().find(|(found, _)| *found == number) {
                    Some((_, line)) => line.push(place),
                    None => lines.push((number, vec![place])),
                }
            }
        }
        lines.sort_by_key(|(number, _)| *number);
        for (_, line) in &lines {
            self.join_notes(&mut parts, line);
            self.take_breath(&mut parts[line[line.len() - 1]]);
            self.shape_loudness(&mut parts, line);
        }
        let sounds = parts.iter().flat_map(Part::sounds).collect();
        Ok(Clip {
            sounds,
            time_signature: None,
            looping: true,
            groove: None,
            ..clip.clone()
        })
    }

    /// A line's notes choppy or flowing: all but its last when flowing, which the breath follows.
    fn join_notes(&self, parts: &mut [Part], line: &[usize]) {
        if self.join == generator_names::CHOPPY {
            for place in line {
                let heard = parts[*place].heard;
                parts[*place].heard = if heard <= Rational::new(1, SHORT_NOTE_DIVISOR) {
                    heard / Rational::whole(HALVES)
                } else {
                    heard - Rational::new(1, CHOPPED_DIVISOR)
                };
            }
        } else if self.join == generator_names::FLOWING {
            for pair in line.windows(PAIR) {
                let (part, after) = (&parts[pair[0]], &parts[pair[1]]);
                let reach = after.start - part.start;
                let heard = if reach <= part.heard {
                    part.heard
                } else if after.pitch() == part.pitch() {
                    reach - Rational::new(1, REPEATED_GAP_DIVISOR)
                } else {
                    reach
                };
                parts[pair[0]].heard = heard;
            }
        }
    }

    /// A line's last note shortened for the breath after it, by no more than half the note, and by nothing where the tune
    /// already rests or the note sounds on into the next line.
    fn take_breath(&self, last: &mut Part) {
        let line_end = Rational::whole((last.start / self.line).floor() + 1) * self.line;
        let silence = line_end - (last.start + last.heard);
        let wanted = self.breath - silence;
        if silence >= Rational::ZERO && wanted > Rational::ZERO {
            last.heard = last.heard - wanted.min(last.heard * Rational::new(1, HALVES));
        }
    }

    /// A line risen to its main note and fallen away, a note on a bar's start a little louder.
    fn shape_loudness(&self, parts: &mut [Part], line: &[usize]) {
        if self.depth == 0 {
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
        let one = Rational::whole(1);
        for place in line {
            let start = parts[*place].start;
            let mut height = if start <= main {
                let starting = Rational::new(START_HEIGHT, FIFTHS);
                starting + (one - starting) * share(start, first, main)
            } else {
                one + (Rational::new(END_HEIGHT, FIFTHS) - one) * share(start, main, last)
            };
            if (start / self.bar).is_whole() {
                height = height + Rational::new(1, FIFTHS);
            }
            parts[*place].louder_by(((height - one) * Rational::whole(self.depth)).round() as i64);
        }
    }

    /// The note a line grows toward: its longest note starting on a bar's start or middle in the line's second half, the
    /// higher and then the later of two as long; or the longest in the second half; or the longest of all.
    fn main_note(&self, parts: &[Part], line: &[usize]) -> usize {
        let middle = Rational::whole((parts[line[0]].start / self.line).floor()) * self.line
            + self.line / Rational::whole(HALVES);
        let late: Vec<usize> = line
            .iter()
            .copied()
            .filter(|place| parts[*place].start >= middle)
            .collect();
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
        let weight = |place: &usize| {
            (
                parts[*place].heard,
                parts[*place].pitch(),
                parts[*place].start,
            )
        };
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
