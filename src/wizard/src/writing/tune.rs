// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section's tune as a pattern of eighths: each note on the step it starts on, its degree and octave in the song's
//! key, tied over the steps it lasts through, the long notes struck a little harder than the short ones.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::validation::InvalidValue;
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::file_format::Row;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;

use crate::chart::Section;
use crate::subgenre::EIGHTHS_IN_A_BAR;

/// How hard a long note and a short note of the tune are struck; a note of a beat or more is long.
const LONG_NOTE: i64 = 100;
const SHORT_NOTE: i64 = 86;
const LONG_FROM: usize = 2;

/// The pattern of a section's tune, a step an eighth.
pub fn tune_pattern(section: &Section) -> Result<Pattern, String> {
    let steps = (section.bars() * EIGHTHS_IN_A_BAR) as i64;
    let eighth = Rational::new(1, EIGHTHS_IN_A_BAR as i128);
    let group = Some(MSG_WIZARD_TUNE_TRACK);
    let mut pattern = Pattern::blank(steps, group, TrackKind::Normal, eighth)
        .map_err(|problem| problem.message)?;
    for note in &section.tune {
        write_note(&mut pattern, note).map_err(|problem| problem.message)?;
    }
    Ok(pattern)
}

/// Set a note's first step and tie the steps it lasts through.
fn write_note(pattern: &mut Pattern, note: &TuneNote) -> Result<(), InvalidValue> {
    let velocity = if note.length >= LONG_FROM {
        LONG_NOTE
    } else {
        SHORT_NOTE
    };
    pattern.set_value(Row::DEGREE, note.start, Some(Data::whole(note.degree())))?;
    pattern.set_value(Row::OCTAVE, note.start, Some(Data::whole(note.octave())))?;
    pattern.set_value(Row::VELOCITY, note.start, Some(Data::whole(velocity)))?;
    for held in note.start + 1..note.end() {
        pattern.set_value(Row::TIE, held, Some(Data::Bool(true)))?;
    }
    Ok(())
}
