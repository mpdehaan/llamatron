// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ways of writing a pre-chorus by family of styles, from the pre-chorus research's table by genre: the plans most
//! likely first, where the cell comes from, and whether the last note is held or cut. Every weight is judgment, to be
//! tuned by ear. The blues and the twelve-bar styles have none: their twelve bars hold their own turn.

use crate::pre_chorus_tune::{CellSource, PreChorusEnding, PreChorusPlan, PreChorusStyle};
use crate::shares::{share, Weighted, WeightedChoices};

static LOOP_POP_PLANS: [Weighted<PreChorusPlan>; 3] = [
    share(PreChorusPlan::LongRisingNotes, 45.0),
    share(PreChorusPlan::ShortShortLong, 35.0),
    share(PreChorusPlan::ClimbingSteps, 20.0),
];
static VERSE_DEPARTURE_PLANS: [Weighted<PreChorusPlan>; 2] =
    [share(PreChorusPlan::ShortShortLong, 60.0), share(PreChorusPlan::LineAndLineRaised, 40.0)];
static ROCK_ANTHEM_PLANS: [Weighted<PreChorusPlan>; 3] = [
    share(PreChorusPlan::ClimbingSteps, 45.0),
    share(PreChorusPlan::OneNoteTightening, 30.0),
    share(PreChorusPlan::ShortShortLong, 25.0),
];
static RIFF_ROCK_PLANS: [Weighted<PreChorusPlan>; 3] = [
    share(PreChorusPlan::OneNoteTightening, 45.0),
    share(PreChorusPlan::ClimbingSteps, 35.0),
    share(PreChorusPlan::ShortShortLong, 20.0),
];
static POP_PUNK_PLANS: [Weighted<PreChorusPlan>; 2] =
    [share(PreChorusPlan::LongRisingNotes, 55.0), share(PreChorusPlan::ClimbingSteps, 45.0)];
static BALLAD_PLANS: [Weighted<PreChorusPlan>; 3] = [
    share(PreChorusPlan::LineAndLineRaised, 45.0),
    share(PreChorusPlan::ShortShortLong, 35.0),
    share(PreChorusPlan::LongRisingNotes, 20.0),
];
static FUNK_AND_SOUL_PLANS: [Weighted<PreChorusPlan>; 2] =
    [share(PreChorusPlan::OneNoteTightening, 60.0), share(PreChorusPlan::LineAndLineRaised, 40.0)];

static NEW_CELLS: [Weighted<CellSource>; 1] = [share(CellSource::New, 100.0)];
static VERSES_TAIL_CELLS: [Weighted<CellSource>; 2] =
    [share(CellSource::VersesTail, 60.0), share(CellSource::New, 40.0)];
static NEW_OR_VERSES_TAIL_CELLS: [Weighted<CellSource>; 2] =
    [share(CellSource::New, 50.0), share(CellSource::VersesTail, 50.0)];
static BAND_FIGURE_CELLS: [Weighted<CellSource>; 2] =
    [share(CellSource::BandFigure, 70.0), share(CellSource::New, 30.0)];

/// Pop on a loop: usually the calmest section, long rising notes over a band that thins and rebuilds, cut short.
pub(crate) static LOOP_POP: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&LOOP_POP_PLANS),
    cells: WeightedChoices::new(&NEW_CELLS),
    ending: PreChorusEnding::Cut,
};

/// The departure of a 1960s pop verse, newly separate: its cell from the verse's tail, its last note held.
pub(crate) static VERSE_DEPARTURE: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&VERSE_DEPARTURE_PLANS),
    cells: WeightedChoices::new(&VERSES_TAIL_CELLS),
    ending: PreChorusEnding::Held,
};

/// The rock anthem: climbing steps or one note tightening, a long high note held under the chorus.
pub(crate) static ROCK_ANTHEM: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&ROCK_ANTHEM_PLANS),
    cells: WeightedChoices::new(&NEW_OR_VERSES_TAIL_CELLS),
    ending: PreChorusEnding::Held,
};

/// Riff-led rock: the cell doubles the riff's rhythm, one note tightening over the moving chords.
pub(crate) static RIFF_ROCK: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&RIFF_ROCK_PLANS),
    cells: WeightedChoices::new(&BAND_FIGURE_CELLS),
    ending: PreChorusEnding::Held,
};

/// Pop punk: after a busy verse it pulls back to long notes, then a fill into the chorus, cut short.
pub(crate) static POP_PUNK: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&POP_PUNK_PLANS),
    cells: WeightedChoices::new(&NEW_CELLS),
    ending: PreChorusEnding::Cut,
};

/// The ballad: the gentlest climb, a line and the line raised, its last note held.
pub(crate) static BALLAD: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&BALLAD_PLANS),
    cells: WeightedChoices::new(&VERSES_TAIL_CELLS),
    ending: PreChorusEnding::Held,
};

/// Funk and soul: rarely a tune; where it is one, one note tightening on the band's figure, cut short.
pub(crate) static FUNK_AND_SOUL: PreChorusStyle = PreChorusStyle {
    plans: WeightedChoices::new(&FUNK_AND_SOUL_PLANS),
    cells: WeightedChoices::new(&BAND_FIGURE_CELLS),
    ending: PreChorusEnding::Cut,
};
