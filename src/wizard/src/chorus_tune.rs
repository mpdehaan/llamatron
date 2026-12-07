// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's one main tune, the section that carries its hook (WIZ-59.42 to WIZ-59.46, WIZ-59.52): written once,
//! eight bars of four lines, by the subgenre's chorus writer. In a song with a chorus it is the chorus, to a plan
//! drawn from the subgenre's chorus plans, the arriving plans alone when a pre-chorus leads into the chorus; in a
//! verse with a refrain it is the verse, ending on its refrain, to a plan drawn from the subgenre's refrain plans.
//! Each section of its part lays the tune over its own length: eight bars as written, sixteen as the eight twice with
//! the first time's last line ending half, four as its first two lines with the second closing. A song of another
//! kind has none.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::chart::Part;
use crate::chorus_methods::lines::{end, Ending, LINES, LINE_BARS, LINE_TICKS};
use crate::chorus_methods::plans::{written_chorus, ChorusRequest, LinePlan};
use crate::draws::{Draws, Source};
use crate::song_kind::SongKind;
use crate::subgenre::Subgenre;

/// The bars of the chorus tune as written: four lines of two bars.
pub const CHORUS_TUNE_BARS: usize = LINES * LINE_BARS;
/// The plans of a chorus that arrives after a pre-chorus, landing at once and staying (Nobile).
const ARRIVING_PLANS: [LinePlan; 2] = [LinePlan::ThreeHooksAndATail, LinePlan::HookEveryLine];
/// The lines of a four-bar chorus: the hook and its restatement.
const SHORT_CHORUS_LINES: usize = 2;

/// Whether a pre-chorus leads into the chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    AfterPreChorus,
    FromTheVerse,
}

/// The song's main tune: the part it is laid over, its plan, its eight bars of notes, and its hook line placed from
/// the line's start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChorusTune {
    pub part: Part,
    pub plan: LinePlan,
    pub notes: Vec<TuneNote>,
    pub hook: Vec<TuneNote>,
}

/// What the main tune is written from: the subgenre, the song's kind, the chords of its part over its eight bars,
/// and how the chorus is reached.
pub struct ChorusFrame<'a> {
    pub subgenre: &'static Subgenre,
    pub kind: SongKind,
    pub chords: &'a [Numeral],
    pub arrival: Arrival,
}

/// The part a song's main tune is laid over: the chorus where it has one, the verse where it has a refrain.
pub fn main_tune_part(kind: SongKind) -> Option<Part> {
    if kind.has_chorus() {
        return Some(Part::Chorus);
    }
    kind.has_refrain().then_some(Part::Verse)
}

/// The song's main tune, where its kind has a chorus or a refrain.
pub fn written_chorus_tune(frame: &ChorusFrame<'_>, draws: &Draws) -> Option<ChorusTune> {
    let part = main_tune_part(frame.kind)?;
    let mut generator = draws.from(Source::ChorusTune);
    let writer = frame.subgenre.chorus_writer.writer(&mut generator);
    let plan = if part == Part::Verse {
        *frame.subgenre.refrain_plans.draw(&mut generator)
    } else {
        plan_of(frame, &mut generator)
    };
    let request = ChorusRequest {
        chords: frame.chords,
        writer: writer.as_ref(),
        plan,
    };
    let notes = written_chorus(&request, &mut generator);
    let hook = line_of(&notes, plan.hook_line());
    Some(ChorusTune {
        part,
        plan,
        notes,
        hook,
    })
}

/// The chorus's plan: drawn from the subgenre's, the arriving ones alone after a pre-chorus, and hook every line where
/// the subgenre offers none of those.
fn plan_of(frame: &ChorusFrame<'_>, generator: &mut MersenneTwister) -> LinePlan {
    let plans = &frame.subgenre.chorus_plans;
    if frame.arrival == Arrival::FromTheVerse {
        return *plans.draw(generator);
    }
    let arriving: Vec<(LinePlan, f64)> = plans
        .entries()
        .iter()
        .filter(|share| ARRIVING_PLANS.contains(&share.value))
        .map(|share| (share.value, share.weight))
        .collect();
    let weights: Vec<f64> = arriving.iter().map(|(_, weight)| *weight).collect();
    if weights.is_empty() {
        return LinePlan::HookEveryLine;
    }
    let place = generator.choices_places(weights.len(), Some(&weights), 1)[0];
    arriving
        .get(place)
        .map_or(LinePlan::HookEveryLine, |(plan, _)| *plan)
}

/// One line of the tune, its notes placed from the line's start.
fn line_of(notes: &[TuneNote], line: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start / LINE_TICKS == line)
        .map(|note| TuneNote {
            start: note.start - line * LINE_TICKS,
            ..*note
        })
        .collect()
}

impl ChorusTune {
    /// The tune laid over a chorus section of some bars; None where the length is not one the tune is laid over.
    pub fn over_bars(&self, bars: usize) -> Option<Vec<TuneNote>> {
        if bars == SHORT_CHORUS_LINES * LINE_BARS {
            return Some(self.short());
        }
        if !bars.is_multiple_of(CHORUS_TUNE_BARS) {
            return None;
        }
        let times = bars / CHORUS_TUNE_BARS;
        Some(
            (0..times)
                .flat_map(|time| self.stated(time, times))
                .collect(),
        )
    }

    /// The first two lines, the second ending closed.
    fn short(&self) -> Vec<TuneNote> {
        let mut notes: Vec<TuneNote> = self
            .notes
            .iter()
            .filter(|note| note.start / LINE_TICKS < SHORT_CHORUS_LINES)
            .copied()
            .collect();
        end(&mut notes, Ending::Closed);
        notes
    }

    /// One of several statements of the tune, placed after those before it: every one but the last ends half.
    fn stated(&self, time: usize, times: usize) -> Vec<TuneNote> {
        let mut notes: Vec<TuneNote> = self
            .notes
            .iter()
            .map(|note| TuneNote {
                start: note.start + time * LINES * LINE_TICKS,
                ..*note
            })
            .collect();
        if time + 1 < times {
            end(&mut notes, Ending::Half);
        }
        notes
    }
}
