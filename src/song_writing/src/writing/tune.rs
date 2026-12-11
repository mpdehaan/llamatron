// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's tune as a pattern: each note on the step it starts on, its degree and octave in the song's key, tied
//! over the steps it lasts through, the long notes struck a little harder than the short ones. The pattern's step is
//! the coarsest that holds every note: an eighth for most tunes, so that they stay easy to edit, and a triplet eighth,
//! a sixteenth or finer only where the tune needs it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refusal::RefusalWithNearest;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::{Pattern, STEP_SIZE};
use llamatron_model::objects::track_type::TrackType;
use llamatron_music_theory::tune::{
    eighths, step_of, TuneNote, TICKS_IN_AN_EIGHTH, TICKS_IN_A_SIXTEENTH,
    TICKS_IN_A_TRIPLET_EIGHTH, TICKS_IN_A_TRIPLET_SIXTEENTH,
};
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;

use crate::chart::Section;
use crate::chorus_methods::lines::TUNE_OCTAVE;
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
    let mut pattern = Pattern::blank(steps, group, TrackType::Normal, step_size)
        .map_err(|problem| problem.refusal.into_message())?;
    for note in &section.tune {
        write_note(&mut pattern, note, ticks).map_err(|problem| problem.refusal.into_message())?;
    }
    Ok(pattern)
}

/// A tune read back from its pattern, as a person may have edited it in the pattern editor: each step with a degree
/// starts a note, in the octave set on it or else the last one set before it (the tune's octave before any), held
/// through the tied steps after it. A degree the pattern holds as something other than a whole number is passed over.
pub fn tune_of_pattern(pattern: &Pattern) -> Vec<TuneNote> {
    let ticks = pattern_step_ticks(pattern);
    let degrees = pattern.row(PatternRowWords::DEGREE).unwrap_or(&[]);
    let octaves = pattern.row(PatternRowWords::OCTAVE).unwrap_or(&[]);
    let ties = pattern.row(PatternRowWords::TIE).unwrap_or(&[]);
    let mut octave = TUNE_OCTAVE;
    let mut notes = Vec::new();
    for (step, degree) in degrees.iter().enumerate() {
        octave = octaves.get(step).and_then(Data::as_i64).unwrap_or(octave);
        let Some(degree) = degree.as_i64() else {
            continue;
        };
        let held =
            ties[(step + 1).min(ties.len())..].iter().take_while(|tie| tie.is_true()).count();
        notes.push(TuneNote {
            start: step * ticks,
            length: (held + 1) * ticks,
            step: step_of(degree, octave),
        });
    }
    notes
}

/// The ticks of a pattern's step, an eighth where the pattern gives none.
fn pattern_step_ticks(pattern: &Pattern) -> usize {
    let Some(size) = pattern.own(&STEP_SIZE) else {
        return TICKS_IN_AN_EIGHTH;
    };
    let ticks = size * Rational::from(TICKS_IN_A_WHOLE_NOTE as i128);
    (ticks.numerator() / ticks.denominator().max(1)).max(1) as usize
}

/// The coarsest step, in ticks, on which every note of a tune starts and ends.
fn step_ticks(tune: &[TuneNote]) -> usize {
    STEP_TICKS.into_iter().find(|ticks| is_on_steps(tune, *ticks)).unwrap_or(1)
}

/// Whether every note of a tune starts and ends on a step of some ticks.
fn is_on_steps(tune: &[TuneNote], ticks: usize) -> bool {
    tune.iter().all(|note| note.start.is_multiple_of(ticks) && note.length.is_multiple_of(ticks))
}

/// Set a note's first step and tie the steps it lasts through, on a step of some ticks.
fn write_note(
    pattern: &mut Pattern,
    note: &TuneNote,
    ticks: usize,
) -> Result<(), RefusalWithNearest> {
    let velocity = if note.length >= LONG_FROM { LONG_NOTE } else { SHORT_NOTE };
    let first = note.start / ticks;
    pattern.set_value(PatternRowWords::DEGREE, first, Some(Data::whole(note.degree())))?;
    pattern.set_value(PatternRowWords::OCTAVE, first, Some(Data::whole(note.octave())))?;
    pattern.set_value(PatternRowWords::VELOCITY, first, Some(Data::whole(velocity)))?;
    for held in first + 1..note.end() / ticks {
        pattern.set_value(PatternRowWords::TIE, held, Some(Data::Bool(true)))?;
    }
    Ok(())
}
