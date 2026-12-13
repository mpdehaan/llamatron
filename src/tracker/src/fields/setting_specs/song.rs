// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of the current song.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::song;
use llamatron_model::values::tables::time_signature::{MAX_BEATS, MIN_BEATS, UNITS_LISTED};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_session::document::addresses::SongRef;
use llamatron_strings::{errors, messages};

use crate::fields::field::{ChoiceStepper, Edit, Field};
use crate::fields::question::Question;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::SettingsTarget;
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<SongRef>] = &[SettingSpec {
    build_with: Some(time_signature_field),
    ..SettingSpec::hints(song::TIME_SIGNATURE.id())
}];

fn time_signature_steps(app: &App) -> ChoiceStepper {
    let choices = choice_values(app, song::TIME_SIGNATURE.id());
    let mut current = app.session.document.song().get(&song::TIME_SIGNATURE).to_text();
    if !choices.contains(&current) {
        current = TimeSignature::COMMON.to_text();
    }
    ChoiceStepper::from(choices, &current)
}

fn time_signature_question(app: &App) -> Question {
    Question::Text {
        title: messages::MSG_SONG_TIME_SIGNATURE_PROMPT.to_string(),
        value: app.session.document.song().get(&song::TIME_SIGNATURE).to_text(),
    }
}

fn write_typed_time_signature(app: &mut App, text: &str) {
    let text = text.trim().to_string();
    if TimeSignature::from_text(&text).is_ok() {
        SongRef.write(app, song::TIME_SIGNATURE.id(), Some(Data::Text(text)));
        return;
    }
    let words = [
        (fill::TEXT, text.as_str().into()),
        (fill::LOWEST, MIN_BEATS.into()),
        (fill::HIGHEST, MAX_BEATS.into()),
        (fill::UNITS, UNITS_LISTED.into()),
    ];
    app.refuse(&named(errors::ERR_TYPED_NOT_A_TIME_SIGNATURE, &words));
}

fn change_time_signature(app: &mut App, change: &Edit) {
    match change {
        Edit::Choice(chosen) => {
            SongRef.write(app, song::TIME_SIGNATURE.id(), Some(Data::text(chosen)));
        }
        Edit::Text(text) => write_typed_time_signature(app, text),
        _ => {}
    }
}

fn time_signature_field(app: &App, _song: &SongRef) -> Field {
    let shown = app.session.document.song().get(&song::TIME_SIGNATURE).to_text();
    Field::stepped_prompt(song::TIME_SIGNATURE.label(), &shown)
        .on_change(change_time_signature)
        .with_steps(time_signature_steps)
        .with_question(time_signature_question)
}

/// The values a setting of the song is chosen from, in its row's order.
fn choice_values(app: &App, setting: SettingId) -> Vec<String> {
    let facts = SongRef.row_facts(&app.session.document, setting);
    facts.as_ref().and_then(ResolvedRow::choice_values).unwrap_or_default()
}
