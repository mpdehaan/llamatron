// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's tune as a pattern: each note on the step it starts on, its degree and octave in the song's key, tied
//! over the steps it lasts through, the long notes struck a little harder than the short ones. The pattern's step is
//! the coarsest that holds every note: an eighth for most tunes, so that they stay easy to edit, and a triplet eighth,
//! a sixteenth or finer only where the tune needs it.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::validation::InvalidValue;
use llamatron_music_theory::tune::{
    eighths, TuneNote, TICKS_IN_AN_EIGHTH, TICKS_IN_A_SIXTEENTH, TICKS_IN_A_TRIPLET_EIGHTH,
    TICKS_IN_A_TRIPLET_SIXTEENTH,
};
use llamatron_names::file_format::Row;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;

use crate::chart::Section;
use crate::subgenre::TICKS_IN_A_BAR;

/// How hard a long note and a short note of the tune are struck; a note of a beat or more is long.
const LONG_NOTE: i64 = 100;
const SHORT_NOTE: i64 = 86;
const LONG_FROM: usize = eighths(2);
/// The steps a tune's pattern may take, coarsest first, each in ticks; a tick itself is the last resort.
const STEP_TICKS: [usize; 5] = [
    TICKS_IN_AN_EIGHTH,
    TICKS_IN_A_TRIPLET_EIGHTH,
    TICKS_IN_A_SIXTEENTH,
    TICKS_IN_A_TRIPLET_SIXTEENTH,
    1,
];
/// The ticks of a whole note, which a bar in four lasts.
const TICKS_IN_A_WHOLE_NOTE: usize = TICKS_IN_A_BAR;

/// The pattern of a section's tune, a step the coarsest that holds its notes.
pub fn tune_pattern(section: &Section) -> Result<Pattern, String> {
    let ticks = step_ticks(&section.tune);
    let steps = (section.bars() * TICKS_IN_A_BAR / ticks) as i64;
    let step_size = Rational::new(ticks as i128, TICKS_IN_A_WHOLE_NOTE as i128);
    let group = Some(MSG_WIZARD_TUNE_TRACK);
    let mut pattern = Pattern::blank(steps, group, TrackKind::Normal, step_size)
        .map_err(|problem| problem.message)?;
    for note in &section.tune {
        write_note(&mut pattern, note, ticks).map_err(|problem| problem.message)?;
    }
    Ok(pattern)
}

/// The coarsest step, in ticks, on which every note of a tune starts and ends.
fn step_ticks(tune: &[TuneNote]) -> usize {
    STEP_TICKS
        .into_iter()
        .find(|ticks| is_on_steps(tune, *ticks))
        .unwrap_or(1)
}

/// Whether every note of a tune starts and ends on a step of some ticks.
fn is_on_steps(tune: &[TuneNote], ticks: usize) -> bool {
    tune.iter()
        .all(|note| note.start.is_multiple_of(ticks) && note.length.is_multiple_of(ticks))
}

/// Set a note's first step and tie the steps it lasts through, on a step of some ticks.
fn write_note(pattern: &mut Pattern, note: &TuneNote, ticks: usize) -> Result<(), InvalidValue> {
    let velocity = if note.length >= LONG_FROM {
        LONG_NOTE
    } else {
        SHORT_NOTE
    };
    let first = note.start / ticks;
    pattern.set_value(Row::DEGREE, first, Some(Data::whole(note.degree())))?;
    pattern.set_value(Row::OCTAVE, first, Some(Data::whole(note.octave())))?;
    pattern.set_value(Row::VELOCITY, first, Some(Data::whole(velocity)))?;
    for held in first + 1..note.end() / ticks {
        pattern.set_value(Row::TIE, held, Some(Data::Bool(true)))?;
    }
    Ok(())
}
