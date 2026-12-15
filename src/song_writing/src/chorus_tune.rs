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

use llamatron_core::editing::described::HasSettings;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;

use crate::chart::SectionKind;
use crate::choices::composition::{Composition, TuneNode, CHORUS_PLAN, VERSE_PLAN, WRITER};
use crate::chorus_methods::lines::{end, moved, Ending, LINES, LINE_BARS, LINE_TICKS};
use crate::chorus_methods::operations::LineOperation;
use crate::chorus_methods::plans::{
    written_chorus_on, written_hook, ChorusInputs, ComposedChorus, LinePlan,
};
use crate::chorus_methods::twelve_bar::{twelve_bar_tune, TwelveBarInputs, TWELVE_BARS};
use crate::chorus_methods::writer::Writer;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::Strength;
use crate::draws::{DrawSource, SeededPicks};
use crate::riff::Riff;
use crate::song_kind::SongKind;
use crate::subgenre::{Subgenre, TICKS_IN_A_BAR};

/// The bars of the chorus tune as written: four lines of two bars.
pub const CHORUS_TUNE_BARS: usize = LINES * LINE_BARS;
/// The plans of a chorus that arrives after a pre-chorus, landing at once and staying (Nobile).
const ARRIVING_PLANS: [LinePlan; 2] = [LinePlan::ThreeHooksAndATail, LinePlan::HookEveryLine];
/// The lines of a four-bar chorus: the hook and its restatement.
const SHORT_CHORUS_LINES: usize = 2;

/// Whether a pre-chorus leads into the chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChorusLeadIn {
    AfterPreChorus,
    FromTheVerse,
}

/// The song's main tune: the part it is laid over, its plan, its bars (eight, or twelve in a twelve-bar), its notes,
/// and its hook line placed from the line's start. A twelve-bar's plan is the statement, restatement, departure,
/// return that its form stands in for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChorusTune {
    pub part: SectionKind,
    pub plan: LinePlan,
    pub bars: usize,
    pub notes: Vec<TuneNote>,
    pub hook: Vec<TuneNote>,
    /// The answering instrument's answers in the room the tune leaves, where its form leaves room.
    pub(crate) answers: Vec<TuneNote>,
    /// The operation that made each line from another, where one did and the wizard wrote the line.
    pub operations: [Option<LineOperation>; LINES],
}

/// What the main tune is written from: the subgenre and the Composition tab's choices, the song's kind and scale, the
/// chords of its part over its eight bars, and how the chorus is reached.
pub(crate) struct MainTuneInputs<'a> {
    pub(crate) subgenre: &'static Subgenre,
    pub(crate) composition: &'a Composition,
    pub(crate) kind: SongKind,
    pub(crate) scale: KeyScale,
    pub(crate) chords: &'a [Numeral],
    pub(crate) arrival: ChorusLeadIn,
    /// How much of the chorus's hook is long notes, as the song's contrast says.
    pub(crate) long_notes: Strength,
}

/// The part a song's main tune is laid over: the chorus where it has one, is a twelve-bar, or is a groove whose chant is
/// its chorus; the verse where it has a refrain.
pub(crate) fn main_tune_part(kind: SongKind) -> Option<SectionKind> {
    let chorus_kinds = [SongKind::TwelveBar, SongKind::GrooveAndChant];
    if kind.has_chorus() || chorus_kinds.contains(&kind) {
        return Some(SectionKind::Chorus);
    }
    kind.has_refrain().then_some(SectionKind::Verse)
}

/// The bars of a song's main tune as written: twelve for a twelve-bar, eight otherwise.
pub(crate) fn main_tune_bars(kind: SongKind) -> usize {
    if kind == SongKind::TwelveBar {
        TWELVE_BARS
    } else {
        CHORUS_TUNE_BARS
    }
}

/// The song's main tune, where its kind has a chorus or a refrain.
/// The hook is drawn in the main idea's take, or written by hand; the other lines in the take of the main tune's own
/// node (the chorus, or the verse that carries a refrain), or written by hand.
pub(crate) fn written_chorus_tune(
    frame: &MainTuneInputs<'_>,
    draws: &SeededPicks,
) -> Option<ChorusTune> {
    let part = main_tune_part(frame.kind)?;
    let composition = frame.composition;
    let mut generator =
        draws.for_take(DrawSource::ChorusTune, composition.take(TuneNode::MainIdea));
    let writer = writer_choice(frame.subgenre, composition).writer(frame.scale, &mut generator);
    if frame.kind == SongKind::TwelveBar {
        return twelve_bar_main_tune(frame, writer.as_ref(), &mut generator);
    }
    let plan = plan_of(frame, part, &mut generator);
    let request =
        ChorusInputs::new(frame.chords, writer.as_ref(), plan).with_long_notes(frame.long_notes);
    let hook = match composition.by_hand(TuneNode::MainIdea) {
        Some(notes) => notes.to_vec(),
        None => written_hook(&request, &mut generator),
    };
    let node = own_node(part);
    let mut lines = draws.for_take(DrawSource::ChorusLines, composition.take(node));
    let written = match composition.by_hand(node) {
        Some(notes) => ComposedChorus::by_hand(notes),
        None => written_chorus_on(&request, hook, &mut lines),
    };
    Some(ChorusTune::of(part, plan, written))
}

/// The writer a song's tunes are written by: the person's choice, else the subgenre's.
pub(crate) fn writer_choice(subgenre: &Subgenre, composition: &Composition) -> ChorusWriter {
    composition.own(&WRITER).unwrap_or(subgenre.chorus_writer)
}

/// The Composition tab's node a main tune of a part is: the chorus, or the verse that carries a refrain.
fn own_node(part: SectionKind) -> TuneNode {
    if part == SectionKind::Verse {
        TuneNode::Verse
    } else {
        TuneNode::Chorus
    }
}

impl ChorusTune {
    /// An eight-bar main tune of a part, written to a plan, its hook line taken from where the plan puts it.
    fn of(part: SectionKind, plan: LinePlan, written: ComposedChorus) -> ChorusTune {
        let hook = line_of(&written.notes, plan.hook_line());
        ChorusTune {
            part,
            plan,
            bars: CHORUS_TUNE_BARS,
            notes: written.notes,
            hook,
            answers: Vec::new(),
            operations: written.operations,
        }
    }
}

/// A twelve-bar song's main tune, in a form drawn from the subgenre's; None where its chorus is not twelve bars.
fn twelve_bar_main_tune(
    frame: &MainTuneInputs<'_>,
    writer: &dyn Writer,
    generator: &mut MersenneTwister,
) -> Option<ChorusTune> {
    if frame.chords.len() != TWELVE_BARS {
        return None;
    }
    let request = TwelveBarInputs {
        writer,
        chords: frame.chords,
        form: *frame.subgenre.twelve_bar_forms.draw(generator),
    };
    let tune = twelve_bar_tune(&request, generator);
    Some(ChorusTune {
        part: SectionKind::Chorus,
        plan: LinePlan::StatementRestatementDepartureReturn,
        bars: TWELVE_BARS,
        notes: tune.notes,
        hook: tune.hook,
        answers: tune.answers,
        operations: [None; LINES],
    })
}

/// The main tune's plan: a verse's drawn from the subgenre's refrain plans; a chorus's from its chorus plans, the
/// arriving ones alone after a pre-chorus, and hook every line where the subgenre offers none of those.
fn plan_of(
    frame: &MainTuneInputs<'_>,
    part: SectionKind,
    generator: &mut MersenneTwister,
) -> LinePlan {
    let chosen = match part {
        SectionKind::Verse => frame.composition.own(&VERSE_PLAN),
        _ => frame.composition.own(&CHORUS_PLAN),
    };
    if let Some(plan) = chosen {
        return plan;
    }
    if part == SectionKind::Verse {
        return *frame.subgenre.refrain_plans.draw(generator);
    }
    let plans = &frame.subgenre.chorus_plans;
    if frame.arrival == ChorusLeadIn::FromTheVerse {
        return *plans.draw(generator);
    }
    plans
        .draw_among(|plan| ARRIVING_PLANS.contains(plan), generator)
        .copied()
        .unwrap_or(LinePlan::HookEveryLine)
}

/// One line of the tune, its notes placed from the line's start.
fn line_of(notes: &[TuneNote], line: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start / LINE_TICKS == line)
        .map(|note| TuneNote { start: note.start - line * LINE_TICKS, ..*note })
        .collect()
}

impl ChorusTune {
    /// The tune laid over a chorus section of some bars; None where the length is not one the tune is laid over.
    pub(crate) fn over_bars(&self, bars: usize) -> Option<Vec<TuneNote>> {
        if bars == SHORT_CHORUS_LINES * LINE_BARS && self.bars == CHORUS_TUNE_BARS {
            return Some(self.short());
        }
        if !bars.is_multiple_of(self.bars) {
            return None;
        }
        let times = bars / self.bars;
        Some((0..times).flat_map(|time| self.stated(time, times)).collect())
    }

    /// The tune with its notes that would land on a riff's hits moved into the riff's gaps, its hook as well; itself
    /// where there is no riff.
    pub(crate) fn in_gaps_of(self, riff: Option<&Riff>) -> ChorusTune {
        let Some(riff) = riff else {
            return self;
        };
        ChorusTune {
            notes: riff.tune_in_gaps(&self.notes),
            hook: riff.tune_in_gaps(&self.hook),
            ..self
        }
    }

    /// The answers laid over a section of some bars, a statement for each statement of the tune; none where the
    /// length is not one the tune is laid over.
    pub(crate) fn answers_over_bars(&self, bars: usize) -> Vec<TuneNote> {
        if self.answers.is_empty() || !bars.is_multiple_of(self.bars) {
            return Vec::new();
        }
        (0..bars / self.bars)
            .flat_map(|time| moved(&self.answers, time * self.bars * TICKS_IN_A_BAR, 0))
            .collect()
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
            .map(|note| TuneNote { start: note.start + time * self.bars * TICKS_IN_A_BAR, ..*note })
            .collect();
        if time + 1 < times && self.bars == CHORUS_TUNE_BARS {
            end(&mut notes, Ending::Half);
        }
        notes
    }
}
