// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's settings, each declared once, and where they stand: in the file's order, and on the File/Global page's
//! File tab, its settings that describe the set apart from the defaults its patterns and clips take. The set stands on
//! its own, so its rows need nothing around it.

use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::{errors, labels};

use super::Setlist;
use crate::file::constants::file_format::{SetlistWords, STEP_SIZE_CHOICES};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::follow_action::{FollowAction, FOLLOW_ACTION_NAMES};
use crate::objects::choices::octave_labels::{OctaveLabels, OCTAVE_LABELS_NAMES};
use crate::objects::choices::visualizer::{Visualizer, VISUALIZER_NAMES};
use crate::objects::row_choices::plain_choices;
use crate::schema::tables::defaults;
use crate::schema::tables::limits::{MAX_OCTAVE, MAX_STEP_SIZE, MIN_OCTAVE};
use crate::schema::tables::settings::Check;

/// The version of the program that wrote the file.
pub static VERSION: SettingDeclaration<CheckedKind<String>> = SettingDeclaration::optional(
    SetlistWords::VERSION,
    labels::MSG_VERSION_LABEL,
    CheckedKind::by(Check::Version),
);
pub static TITLE: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SetlistWords::TITLE, labels::MSG_TITLE_LABEL, TypedTextKind)
        .refused_with(errors::ERR_NOT_TEXT);
pub static AUTHOR: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SetlistWords::AUTHOR, labels::MSG_AUTHOR_LABEL, TypedTextKind)
        .refused_with(errors::ERR_NOT_TEXT);
pub static DESCRIPTION: SettingDeclaration<TypedTextKind> = SettingDeclaration::optional(
    SetlistWords::DESCRIPTION,
    labels::MSG_DESCRIPTION_LABEL,
    TypedTextKind,
)
.refused_with(errors::ERR_NOT_TEXT);
/// The set's notes, as one text of lines.
pub static NOTES: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SetlistWords::NOTES, labels::MSG_NOTES_LABEL, TypedTextKind)
        .refused_with(errors::ERR_NOT_TEXT);
/// How long each step of a pattern is where the pattern leaves its own out.
pub static STEP_SIZE: SettingDeclaration<StepLengthKind> = SettingDeclaration::new(
    SetlistWords::STEP_SIZE,
    labels::MSG_STEP_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
)
.defaulting_to(defaults::DEFAULT_STEP_SIZE)
.drawn(ControlKind::Chosen);
/// The octave a melodic note is entered in.
pub static DEFAULT_OCTAVE: SettingDeclaration<WholeKind> = octave(
    SetlistWords::DEFAULT_OCTAVE,
    labels::MSG_DEFAULT_OCTAVE_LABEL,
    defaults::DEFAULT_OCTAVE,
);
/// The octave a drum note is entered in.
pub static DEFAULT_DRUM_OCTAVE: SettingDeclaration<WholeKind> = octave(
    SetlistWords::DEFAULT_DRUM_OCTAVE,
    labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
    defaults::DEFAULT_DRUM_OCTAVE,
);
/// How the pages number octaves, by where middle C falls.
pub static OCTAVE_LABELS: SettingDeclaration<ChoiceKind<OctaveLabels>> = SettingDeclaration::new(
    SetlistWords::OCTAVE_LABELS,
    labels::MSG_OCTAVE_LABELS_LABEL,
    ChoiceKind::named(OCTAVE_LABELS_NAMES),
)
.defaulting_to(OctaveLabels::Live)
.refused_with(errors::ERR_SONG_BAD_OCTAVE_LABELS);
/// What a clip does when it ends where it says nothing.
pub static DEFAULT_FOLLOW_ACTION: SettingDeclaration<ChoiceKind<FollowAction>> =
    SettingDeclaration::new(
        SetlistWords::DEFAULT_FOLLOW_ACTION,
        labels::MSG_DEFAULT_FOLLOW_ACTION_LABEL,
        ChoiceKind::named(FOLLOW_ACTION_NAMES),
    )
    .defaulting_to(FollowAction::WithScene)
    .refused_with(errors::ERR_BAD_DEFAULT_FOLLOW_ACTION);
pub static REAL_TIME: SettingDeclaration<FlagKind> =
    SettingDeclaration::optional(SetlistWords::REAL_TIME, labels::MSG_REAL_TIME_LABEL, FlagKind)
        .refused_with(errors::ERR_REAL_TIME_NOT_TRUE_OR_FALSE);
/// The visualizer Arrange shows where a song chooses none; none where it is left out.
pub static VISUALIZER: SettingDeclaration<ChoiceKind<Visualizer>> = SettingDeclaration::optional(
    SetlistWords::VISUALIZER,
    labels::MSG_VISUALIZER_LABEL,
    ChoiceKind::named(VISUALIZER_NAMES),
);
/// The visualizers Arrange leaves out, by their words, in the visualizers' own order.
pub static HIDDEN_VISUALIZERS: SettingDeclaration<CheckedKind<Vec<String>>> =
    SettingDeclaration::optional(
        SetlistWords::HIDDEN_VISUALIZERS,
        labels::MSG_HIDE_VISUALIZERS_LABEL,
        CheckedKind::by(Check::Anything),
    )
    .drawn(ControlKind::Chosen);
/// The Generators page's order, each step a generator's kind and its name, kept as its data.
pub static GENERATOR_ORDER: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    SetlistWords::GENERATOR_ORDER,
    labels::MSG_GENERATOR_ORDER_LABEL,
    CheckedDataKind::by(Check::Anything),
);
/// Whether a save under another name is kept from the set's own file.
pub static PROTECTED: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(SetlistWords::PROTECTED, labels::MSG_PROTECTED_LABEL, FlagKind)
        .refused_with(errors::ERR_PROTECTED_NOT_TRUE_OR_FALSE);

/// The octave a note of a kind is entered in, stepped between the octaves a note may have and shown as the set numbers
/// them.
const fn octave(
    name: &'static str,
    label: &'static str,
    default: i64,
) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::new(name, label, WholeKind::between(MIN_OCTAVE, MAX_OCTAVE))
        .defaulting_to(default)
        .refused_with(errors::ERR_NOTE_BAD_OCTAVE)
        .drawn(ControlKind::StepOnly)
        .shown_as(Format::octave())
}

impl HasSettings for Setlist {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Setlist {
    /// A set of these settings and nothing under it, as a set's settings alone are worked out on.
    fn of(settings: Settings) -> Setlist {
        Setlist { settings, sections: Vec::new() }
    }

    /// The set's settings in the file's order, and its page's File tab.
    fn layout() -> ObjectLayout<Setlist> {
        let general = vec![
            TITLE.id(),
            AUTHOR.id(),
            DESCRIPTION.id(),
            NOTES.id(),
            PROTECTED.id(),
            OCTAVE_LABELS.id(),
            VISUALIZER.id(),
            HIDDEN_VISUALIZERS.id(),
        ];
        let starting = vec![
            DEFAULT_FOLLOW_ACTION.id(),
            DEFAULT_DRUM_OCTAVE.id(),
            DEFAULT_OCTAVE.id(),
            STEP_SIZE.id(),
        ];
        ObjectLayout::filed(vec![
            ObjectSetting::of(&VERSION),
            ObjectSetting::of(&TITLE),
            ObjectSetting::of(&AUTHOR),
            ObjectSetting::of(&DESCRIPTION),
            ObjectSetting::of(&NOTES),
            ObjectSetting::of(&STEP_SIZE).offering(step_sizes),
            ObjectSetting::of(&DEFAULT_OCTAVE),
            ObjectSetting::of(&DEFAULT_DRUM_OCTAVE),
            ObjectSetting::of(&OCTAVE_LABELS),
            ObjectSetting::of(&DEFAULT_FOLLOW_ACTION),
            ObjectSetting::of(&REAL_TIME),
            ObjectSetting::of(&VISUALIZER),
            ObjectSetting::through(&HIDDEN_VISUALIZERS, Setlist::set_hidden_visualizers)
                .offering(visualizers),
            ObjectSetting::of(&GENERATOR_ORDER),
            ObjectSetting::of(&PROTECTED),
        ])
        .tab(
            labels::MSG_FILE_TAB,
            vec![
                (Some(labels::MSG_GENERAL_HEADING), general),
                (Some(labels::MSG_DEFAULTS_HEADING), starting),
            ],
        )
    }
}

fn step_sizes(_set: &Setlist, _around: &()) -> Vec<ShownChoice> {
    plain_choices(STEP_SIZE_CHOICES)
}

/// Every visualizer, each shown by its name.
fn visualizers(_set: &Setlist, _around: &()) -> Vec<ShownChoice> {
    let choice = |(word, name): &(&str, &str)| ShownChoice {
        value: PlainValue::Text(word.to_string()),
        shown: name.to_string(),
    };
    VISUALIZER_NAMES.iter().map(choice).collect()
}
