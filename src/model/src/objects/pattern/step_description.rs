// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sentence that describes a step of a pattern: the note it plays and in which scale, the chord under it that the
//! note is one of, its gate where its instrument plays notes' lengths, and its own chord; or a kit's voice and the
//! velocity of its hit.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_strings::{fill, messages, named};

use crate::file::constants::file_format;
use crate::file::constants::file_format::PatternRowWords;
use crate::fundamentals::chord_text::key_name;
use crate::objects::choices::step_dot::StepDot;
use crate::objects::pattern::chord_tones::{step_scale, tone_half_steps};
use crate::objects::pattern::notes::{self, letter_name, value};
use crate::objects::pattern::roll::Roll;
use crate::objects::pattern::rows::MAX_GATE;
use crate::objects::setlist::shown::{shown_key_name, shown_note_name};
use crate::objects::song::{self, Song};
use crate::pages::pattern_rows::data_text;
use crate::schema::validation::written_length;
use crate::values::note::Spelling;

/// The sentence describing a step of a kit's voice by its name: an empty step said as such, else the voice and the
/// velocity that its hit plays at.
pub fn hit_description((voice, velocity): (&str, Option<i64>), step: usize) -> String {
    let number = step + 1;
    match velocity {
        None => named(messages::MSG_DESCRIBE_EMPTY, &[(fill::STEP, number.into())]),
        Some(velocity) => named(
            messages::MSG_DESCRIBE_HIT,
            &[
                (fill::STEP, number.into()),
                (fill::SOUND, voice.into()),
                (fill::VELOCITY, velocity.into()),
            ],
        ),
    }
}

/// The sentence describing a step of the roll's pattern, played in a song: an empty or tied step said as such, else the
/// note it plays (or that it grabs), its scale, the chord under it that the note is one of, its gate with its dot, and
/// its own chord. Where the roll offers no lengths, no gate is said and a tied step, drawn as an empty cell, is empty.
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
    let under = roll.pitch_of(step).and_then(|pitch| roll.chord_with(pitch, step));
    let under = under.map_or(String::new(), |chord| {
        let chord = roll.chord_name(chord);
        named(messages::MSG_DESCRIBE_CHORD_UNDER, &[(fill::CHORD, chord.as_str().into())])
    });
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
            (fill::UNDER, under.as_str().into()),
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
        .unwrap_or(roll.context.step_size);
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

/// The name and octave of the note a step plays: a drum's letter as written; else its row's name on the roll, where the
/// rows are notes; else its degree's note in a scale; none for a step without a degree, or a melodic step without a
/// scale.
fn note_name(roll: &Roll<'_>, scale: Option<&str>, step: usize) -> Option<String> {
    let degree = value(roll.pattern, PatternRowWords::DEGREE, step)?;
    let accidental =
        value(roll.pattern, PatternRowWords::ACCIDENTAL, step).and_then(Data::as_str).unwrap_or("");
    let octave = value(roll.pattern, PatternRowWords::OCTAVE, step)
        .and_then(Data::as_i64)
        .unwrap_or(roll.context.default_octave);
    if roll.pattern.is_drum() {
        let name = letter_name(degree, accidental);
        return Some(shown_note_name(Spelling { name: &name, octave }));
    }
    if roll.scale().is_some() {
        let pitch = roll.pitch_of(step)?;
        return roll.note_name(pitch, roll.chord_with(pitch, step));
    }
    let own_scale = roll.setlist.named_scale(scale?)?.chord_scale();
    let step_scale = step_scale(roll.pattern, step, own_scale.as_ref())?;
    let tone = (degree.as_i64()?, octave, Some(accidental.to_string()));
    let key = step_scale.root_key() + tone_half_steps(&tone, &step_scale);
    Some(shown_key_name(&key_name(Some(&step_scale), key), key))
}
