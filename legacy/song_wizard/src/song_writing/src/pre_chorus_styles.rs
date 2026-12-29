// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ways of writing a pre-chorus by family of styles, from the pre-chorus research's table by genre: the structures
//! most likely first, where the cell comes from, and whether the last note is held or cut. Every weight is judgment, to
//! be tuned by ear. The blues and the twelve-bar styles have none: their twelve bars hold their own turn.

use crate::pre_chorus_tune::{CellSource, PreChorusEnding, PreChorusStructure, PreChorusStyle};
use crate::shares::{share, Weighted, WeightedChoices};

static LOOP_POP_STRUCTURES: [Weighted<PreChorusStructure>; 3] = [
    share(PreChorusStructure::RisingLongNotes, 45.0),
    share(PreChorusStructure::ShortShortLong, 35.0),
    share(PreChorusStructure::RisingSteps, 20.0),
];
static VERSE_DEPARTURE_STRUCTURES: [Weighted<PreChorusStructure>; 2] = [
    share(PreChorusStructure::ShortShortLong, 60.0),
    share(PreChorusStructure::RisingPhrase, 40.0),
];
static ROCK_ANTHEM_STRUCTURES: [Weighted<PreChorusStructure>; 3] = [
    share(PreChorusStructure::RisingSteps, 45.0),
    share(PreChorusStructure::RepeatedNote, 30.0),
    share(PreChorusStructure::ShortShortLong, 25.0),
];
static RIFF_ROCK_STRUCTURES: [Weighted<PreChorusStructure>; 3] = [
    share(PreChorusStructure::RepeatedNote, 45.0),
    share(PreChorusStructure::RisingSteps, 35.0),
    share(PreChorusStructure::ShortShortLong, 20.0),
];
static POP_PUNK_STRUCTURES: [Weighted<PreChorusStructure>; 2] = [
    share(PreChorusStructure::RisingLongNotes, 55.0),
    share(PreChorusStructure::RisingSteps, 45.0),
];
static BALLAD_STRUCTURES: [Weighted<PreChorusStructure>; 3] = [
    share(PreChorusStructure::RisingPhrase, 45.0),
    share(PreChorusStructure::ShortShortLong, 35.0),
    share(PreChorusStructure::RisingLongNotes, 20.0),
];
static FUNK_AND_SOUL_STRUCTURES: [Weighted<PreChorusStructure>; 2] =
    [share(PreChorusStructure::RepeatedNote, 60.0), share(PreChorusStructure::RisingPhrase, 40.0)];

static NEW_CELLS: [Weighted<CellSource>; 1] = [share(CellSource::New, 100.0)];
static VERSES_TAIL_CELLS: [Weighted<CellSource>; 2] =
    [share(CellSource::VersesTail, 60.0), share(CellSource::New, 40.0)];
static NEW_OR_VERSES_TAIL_CELLS: [Weighted<CellSource>; 2] =
    [share(CellSource::New, 50.0), share(CellSource::VersesTail, 50.0)];
static BAND_FIGURE_CELLS: [Weighted<CellSource>; 2] =
    [share(CellSource::BandFigure, 70.0), share(CellSource::New, 30.0)];

/// Pop on a loop: usually the calmest section, long rising notes over a band that thins and rebuilds, cut short.
pub(crate) static LOOP_POP: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&LOOP_POP_STRUCTURES),
    cells: WeightedChoices::new(&NEW_CELLS),
    ending: PreChorusEnding::Cut,
};

/// The departure of a 1960s pop verse, newly separate: its cell from the verse's tail, its last note held.
pub(crate) static VERSE_DEPARTURE: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&VERSE_DEPARTURE_STRUCTURES),
    cells: WeightedChoices::new(&VERSES_TAIL_CELLS),
    ending: PreChorusEnding::Held,
};

/// The rock anthem: rising steps or a repeated note, a long high note held under the chorus.
pub(crate) static ROCK_ANTHEM: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&ROCK_ANTHEM_STRUCTURES),
    cells: WeightedChoices::new(&NEW_OR_VERSES_TAIL_CELLS),
    ending: PreChorusEnding::Held,
};

/// Riff-led rock: the cell doubles the riff's rhythm, a repeated note over the moving chords.
pub(crate) static RIFF_ROCK: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&RIFF_ROCK_STRUCTURES),
    cells: WeightedChoices::new(&BAND_FIGURE_CELLS),
    ending: PreChorusEnding::Held,
};

/// Pop punk: after a busy verse it pulls back to long notes, then a fill into the chorus, cut short.
pub(crate) static POP_PUNK: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&POP_PUNK_STRUCTURES),
    cells: WeightedChoices::new(&NEW_CELLS),
    ending: PreChorusEnding::Cut,
};

/// The ballad: the gentlest climb, a line and the line raised, its last note held.
pub(crate) static BALLAD: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&BALLAD_STRUCTURES),
    cells: WeightedChoices::new(&VERSES_TAIL_CELLS),
    ending: PreChorusEnding::Held,
};

/// Funk and soul: rarely a tune; where it is one, a repeated note on the band's figure, cut short.
pub(crate) static FUNK_AND_SOUL: PreChorusStyle = PreChorusStyle {
    structures: WeightedChoices::new(&FUNK_AND_SOUL_STRUCTURES),
    cells: WeightedChoices::new(&BAND_FIGURE_CELLS),
    ending: PreChorusEnding::Cut,
};
