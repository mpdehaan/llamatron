// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The `CHORDS` guide track's pattern for a section: a step a bar, each the bar's chord, a borrowed chord naming the
//! scale it comes from. The track is muted; every chord player reads it, so that one edit there changes them all
//! (WIZ-40.4, SW10).

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::RefusalWithNearest;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_music_theory::numeral::{Numeral, TRIAD_NOTES};
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;

use crate::chart::Section;

/// The octave the guide's chords are written in.
const GUIDE_OCTAVE: i64 = 4;

/// The guide pattern of a section's chords.
pub(crate) fn guide_pattern(section: &Section) -> Result<Pattern, String> {
    let bars = section.bars() as i64;
    let group = Some(MSG_WIZARD_CHORDS_TRACK);
    let mut pattern = Pattern::blank(bars, group, TrackType::Normal, Rational::whole(1))
        .map_err(|problem| problem.refusal.into_message())?;
    for (bar, chord) in section.chords.iter().enumerate() {
        write_chord(&mut pattern, bar, *chord).map_err(|problem| problem.refusal.into_message())?;
    }
    Ok(pattern)
}

/// Set a bar's step to a chord.
fn write_chord(
    pattern: &mut Pattern,
    bar: usize,
    chord: Numeral,
) -> Result<(), RefusalWithNearest> {
    pattern.set_value(PatternRowWords::DEGREE, bar, Some(Data::whole(chord.degree())))?;
    pattern.set_value(PatternRowWords::OCTAVE, bar, Some(Data::whole(GUIDE_OCTAVE)))?;
    pattern.set_value(PatternRowWords::CHORD, bar, Some(Data::whole(TRIAD_NOTES)))?;
    if let Some(scale) = chord.chord_scale() {
        pattern.set_value(PatternRowWords::CHORD_SCALE, bar, Some(Data::text(scale)))?;
    }
    Ok(())
}
