// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes the line that describes the cursor's step, under the pattern editor's grid.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{PatternRowWords, LIVE_OCTAVE_OFFSET};
use llamatron_model::objects::choices::step_dot::StepDot;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_model::objects::song;
use llamatron_model::schema::tables::limits::{MAX_GATE, MIN_DEGREE};
use llamatron_model::schema::validation::written_length;
use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::messages;

use super::roll::Roll;
use super::{PatternEditor, LINES_AFTER_GRID, REFERENCE_OCTAVE};
use crate::music::patterns::{self, scale_half_steps, scale_root, value};
use crate::pages::pattern::pattern_editor::drawing::fraction;
use crate::prelude::*;
use crate::screen::drawing::{fit, Styles, SPACE};
use crate::widgets::geometry::Size;

fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        other => format!("{other:?}"),
    }
}

impl PatternEditor {
    pub(super) fn describe(&self, app: &App, roll: &Roll<'_>) -> String {
        let step = self.step;
        let number = step + 1;
        if !patterns::has_sound(roll.pattern, step) {
            let tied = value(roll.pattern, PatternRowWords::TIE, step).is_some_and(Data::is_true);
            return named(
                if tied { messages::MSG_DESCRIBE_TIED } else { messages::MSG_DESCRIBE_EMPTY },
                &[(fill::STEP, number.into())],
            );
        }
        let song = app.document.song();
        let scale_name = roll.scale.clone().or_else(|| song.own(&song::SCALE));
        let where_ = if roll.pattern.is_drum() {
            String::new()
        } else {
            named(
                messages::MSG_IN_SCALE,
                &[(
                    file_format::SongWords::SCALE,
                    scale_name
                        .clone()
                        .unwrap_or_else(|| messages::MSG_NO_SCALE.to_string())
                        .as_str()
                        .into(),
                )],
            )
        };
        let sound = if value(roll.pattern, PatternRowWords::GRAB, step).is_some_and(Data::is_true) {
            messages::MSG_GRABBED_SOUND.to_string()
        } else {
            match Self::note_name(app, roll, scale_name.as_deref(), step) {
                Some(played) => format!("{played}{where_}"),
                None => named(
                    messages::MSG_DEGREE_WITHOUT_SCALE,
                    &[(
                        PatternRowWords::DEGREE,
                        value(roll.pattern, PatternRowWords::DEGREE, step)
                            .and_then(Data::as_whole)
                            .unwrap_or(0)
                            .to_string()
                            .as_str()
                            .into(),
                    )],
                ),
            }
        };
        let chord = value(roll.pattern, PatternRowWords::CHORD, step)
            .map(data_text)
            .map_or(String::new(), |chord| {
                named(messages::MSG_DESCRIBE_CHORD, &[(fill::CHORD, chord.as_str().into())])
            });
        let gate_now = value(roll.pattern, PatternRowWords::GATE, step)
            .and_then(|gate| written_length(gate, Rational::whole(i128::from(MAX_GATE))).ok())
            .unwrap_or(roll.step_size);
        let dot = value(roll.pattern, PatternRowWords::DOT, step)
            .and_then(Data::as_str)
            .and_then(StepDot::named)
            .map_or("", StepDot::shown_name);
        let mut gate = format!("{}{dot}", fraction(gate_now));
        let tied_after = step + 1 < roll.pattern.step_count() as usize
            && matches!(
                value(roll.pattern, PatternRowWords::TIE, step + 1),
                Some(Data::Bool(true))
            );
        if value(roll.pattern, PatternRowWords::GATE, step).is_some() && tied_after {
            gate.push_str(messages::MSG_DESCRIBE_GATE_OVERRIDDEN);
        }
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

    fn note_name(app: &App, roll: &Roll<'_>, scale: Option<&str>, step: usize) -> Option<String> {
        let degree = value(roll.pattern, PatternRowWords::DEGREE, step)?;
        let accidental = value(roll.pattern, PatternRowWords::ACCIDENTAL, step)
            .and_then(Data::as_str)
            .unwrap_or("");
        let octave = value(roll.pattern, PatternRowWords::OCTAVE, step).and_then(Data::as_i64);
        let setlist = app.document.setlist();
        let offset = if setlist.octave_labels() == file_format::OctaveLabelsWords::LIVE {
            LIVE_OCTAVE_OFFSET
        } else {
            0
        };
        if roll.pattern.is_drum() {
            let octave = octave.unwrap_or(setlist.default_drum_octave());
            return Some(format!("{}{accidental}{}", data_text(degree), octave - offset));
        }
        let scale = scale?;
        let octave = octave.unwrap_or(setlist.default_octave());
        let half_steps = scale_half_steps(setlist, scale);
        let degree = degree.as_i64()?;
        let (octaves_up, place) = (
            (degree - MIN_DEGREE).div_euclid(half_steps.len() as i64),
            (degree - MIN_DEGREE).rem_euclid(half_steps.len() as i64),
        );
        let shift = match accidental {
            "#" => 1,
            file_format::Accidental::FLAT => -1,
            _ => 0,
        };
        let moved = half_steps[place as usize] + octaves_up * HALF_STEPS_PER_OCTAVE + shift;
        let root = scale_root(setlist, scale);
        let note =
            Note::new(Spelling { name: &root, octave: REFERENCE_OCTAVE }, Expression::default())
                .ok()?
                .half_step(moved)
                .ok()?;
        Some(format!(
            "{}{}",
            note.name(),
            note.octave_number() - REFERENCE_OCTAVE + octave - offset
        ))
    }

    pub(super) fn append_description(mut lines: Vec<Text>, said: &str, room: Size) -> Vec<Text> {
        let fitted = fit(said, room.width.saturating_sub(1));
        let description = Text::styled(&format!("{SPACE}{fitted}"), Styles::BOLD);
        if lines.len() + LINES_AFTER_GRID <= room.height {
            lines.push(Text::default());
        }
        lines.push(description);
        lines
    }
}
