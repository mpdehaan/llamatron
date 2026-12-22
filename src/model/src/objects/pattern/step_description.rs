// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sentence that describes a step of a pattern: the note it plays and in which scale, its gate where its instrument
//! plays notes' lengths, and its chord.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{fill, messages, named};

use crate::file::constants::file_format;
use crate::file::constants::file_format::PatternRowWords;
use crate::objects::choices::step_dot::StepDot;
use crate::objects::pattern::notes::{self, letter_name, scale_half_steps, scale_root, value};
use crate::objects::pattern::roll::Roll;
use crate::objects::pattern::rows::{MAX_GATE, MIN_DEGREE};
use crate::objects::setlist::shown::shown_note_name;
use crate::objects::song::{self, Song};
use crate::pages::pattern_rows::data_text;
use crate::schema::validation::written_length;
use crate::values::note::{Expression, Note, Spelling};

/// The octave a scale's notes are spelled in, before their own octave is added.
const REFERENCE_OCTAVE: i64 = 5;

/// The sentence describing a step of the roll's pattern, played in a song: an empty or tied step said as such, else the
/// note it plays (or that it grabs), its scale, its gate with its dot, and its chord. Where the roll offers no lengths,
/// no gate is said and a tied step, drawn as an empty cell, is empty.
pub fn step_description(roll: &Roll<'_>, song: &Song, step: usize) -> String {
    let number = step + 1;
    if !notes::has_sound(roll.pattern, step) {
        let tied = roll.plays_lengths()
            && value(roll.pattern, PatternRowWords::TIE, step).is_some_and(Data::is_true);
        return named(
            if tied { messages::MSG_DESCRIBE_TIED } else { messages::MSG_DESCRIBE_EMPTY },
            &[(fill::STEP, number.into())],
        );
    }
    let sound = sound_text(roll, song, step);
    let gate = match roll.plays_lengths() {
        true => named(
            messages::MSG_DESCRIBE_GATE,
            &[(fill::GATE, gate_text(roll, step).as_str().into())],
        ),
        false => String::new(),
    };
    let chord = value(roll.pattern, PatternRowWords::CHORD, step)
        .map(data_text)
        .map_or(String::new(), |chord| {
            named(messages::MSG_DESCRIBE_CHORD, &[(fill::CHORD, chord.as_str().into())])
        });
    named(
        messages::MSG_DESCRIBE_NOTE,
        &[
            (fill::STEP, number.into()),
            (fill::SOUND, sound.as_str().into()),
            (fill::GATE, gate.as_str().into()),
            (fill::CHORD, chord.as_str().into()),
        ],
    )
}

/// What a step that sounds plays: a grab, else its note in its scale, else its degree where no scale names it.
fn sound_text(roll: &Roll<'_>, song: &Song, step: usize) -> String {
    if value(roll.pattern, PatternRowWords::GRAB, step).is_some_and(Data::is_true) {
        return messages::MSG_GRABBED_SOUND.to_string();
    }
    let scale_name = roll.scale().map(str::to_string).or_else(|| song.own(&song::SCALE));
    let where_ = if roll.pattern.is_drum() {
        String::new()
    } else {
        let scale = scale_name.clone().unwrap_or_else(|| messages::MSG_NO_SCALE.to_string());
        named(messages::MSG_IN_SCALE, &[(file_format::SongWords::SCALE, scale.as_str().into())])
    };
    match note_name(roll, scale_name.as_deref(), step) {
        Some(played) => format!("{played}{where_}"),
        None => {
            let degree =
                value(roll.pattern, PatternRowWords::DEGREE, step).and_then(Data::as_whole);
            let degree = degree.unwrap_or(0).to_string();
            named(
                messages::MSG_DEGREE_WITHOUT_SCALE,
                &[(PatternRowWords::DEGREE, degree.as_str().into())],
            )
        }
    }
}

/// A step's gate with its dot, marked where the tie after it overrides it.
fn gate_text(roll: &Roll<'_>, step: usize) -> String {
    let gate_now = value(roll.pattern, PatternRowWords::GATE, step)
        .and_then(|gate| written_length(gate, Rational::whole(i128::from(MAX_GATE))).ok())
        .unwrap_or(roll.step_size);
    let dot = value(roll.pattern, PatternRowWords::DOT, step)
        .and_then(Data::as_str)
        .and_then(StepDot::from_word)
        .map_or("", StepDot::shown_name);
    let mut gate = format!("{gate_now}{dot}");
    let tied_after = step + 1 < roll.pattern.step_count() as usize
        && matches!(value(roll.pattern, PatternRowWords::TIE, step + 1), Some(Data::Bool(true)));
    if value(roll.pattern, PatternRowWords::GATE, step).is_some() && tied_after {
        gate.push_str(messages::MSG_DESCRIBE_GATE_OVERRIDDEN);
    }
    gate
}

/// The name and octave of the note a step plays: a drum's letter as written, else its degree in a scale; none for a
/// step without a degree, or a melodic step without a scale.
fn note_name(roll: &Roll<'_>, scale: Option<&str>, step: usize) -> Option<String> {
    let degree = value(roll.pattern, PatternRowWords::DEGREE, step)?;
    let accidental =
        value(roll.pattern, PatternRowWords::ACCIDENTAL, step).and_then(Data::as_str).unwrap_or("");
    let octave = value(roll.pattern, PatternRowWords::OCTAVE, step)
        .and_then(Data::as_i64)
        .unwrap_or(roll.default_octave);
    let setlist = roll.setlist;
    if roll.pattern.is_drum() {
        let name = letter_name(degree, accidental);
        return Some(shown_note_name(setlist, Spelling { name: &name, octave }));
    }
    let scale = scale?;
    let half_steps = scale_half_steps(setlist, scale);
    let degree = degree.as_i64()?;
    let (octaves_up, place) = (
        (degree - MIN_DEGREE).div_euclid(half_steps.len() as i64),
        (degree - MIN_DEGREE).rem_euclid(half_steps.len() as i64),
    );
    let shift = match accidental {
        file_format::Accidental::SHARP => 1,
        file_format::Accidental::FLAT => -1,
        _ => 0,
    };
    let moved = half_steps[place as usize] + octaves_up * HALF_STEPS_PER_OCTAVE + shift;
    let root = scale_root(setlist, scale);
    let note = Note::new(Spelling { name: &root, octave: REFERENCE_OCTAVE }, Expression::default())
        .ok()?
        .half_step(moved)
        .ok()?;
    let octave = note.octave_number() - REFERENCE_OCTAVE + octave;
    Some(shown_note_name(setlist, Spelling { name: note.name(), octave }))
}
