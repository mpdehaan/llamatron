// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's settings, each declared once, and where they stand: in the file's order, and on the File/Global page's
//! File tab, its settings that describe the set apart from the defaults its patterns and clips take. The set stands on
//! its own, so its rows need nothing around it.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{errors, labels, marks};

use super::Setlist;
use crate::constants::characters::VERSION_SEPARATOR;
use crate::file::constants::file_format::{SetlistWords, STEP_SIZE_CHOICES};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::follow_action::{FollowAction, FOLLOW_ACTION_NAMES};
use crate::objects::choices::octave_labels::{OctaveLabels, OCTAVE_LABELS_NAMES};
use crate::objects::choices::visualizer::{Visualizer, VISUALIZER_NAMES};
use crate::objects::pattern::MAX_STEP_SIZE;
use crate::objects::row_choices::plain_choices;
use crate::schema::validation::{accept_anything, as_value_of, refused_unless, KnownNames};
use crate::values::note::{self, MAX_OCTAVE, MIN_OCTAVE};

/// The step size a set plays where it chooses none.
pub const DEFAULT_STEP_SIZE: &str = "1/16";

/// The version of the program that wrote the file.
pub static VERSION: Setting<CheckedKind<String>> = Setting::optional(
    SetlistWords::VERSION,
    labels::MSG_VERSION_LABEL,
    CheckedKind::by(check_version),
);
pub static TITLE: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::TITLE, labels::MSG_TITLE_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT);
pub static AUTHOR: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::AUTHOR, labels::MSG_AUTHOR_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT);
pub static DESCRIPTION: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::DESCRIPTION, labels::MSG_DESCRIPTION_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT);
/// The set's notes, as one text of lines.
pub static NOTES: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::NOTES, labels::MSG_NOTES_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT);
/// How long each step of a pattern is where the pattern leaves its own out.
pub static STEP_SIZE: Setting<StepLengthKind> = Setting::new(
    SetlistWords::STEP_SIZE,
    labels::MSG_STEP_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
)
.defaulting_to(DEFAULT_STEP_SIZE)
.drawn(ControlKind::Chosen);
/// The octave a melodic note is entered in.
pub static DEFAULT_OCTAVE: Setting<WholeKind> =
    octave(SetlistWords::DEFAULT_OCTAVE, labels::MSG_DEFAULT_OCTAVE_LABEL, note::DEFAULT_OCTAVE);
/// The octave a drum note is entered in.
pub static DEFAULT_DRUM_OCTAVE: Setting<WholeKind> = octave(
    SetlistWords::DEFAULT_DRUM_OCTAVE,
    labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
    note::DEFAULT_DRUM_OCTAVE,
);
/// How the pages number octaves, by where middle C falls.
pub static OCTAVE_LABELS: Setting<ChoiceKind<OctaveLabels>> = Setting::new(
    SetlistWords::OCTAVE_LABELS,
    labels::MSG_OCTAVE_LABELS_LABEL,
    ChoiceKind::named(OCTAVE_LABELS_NAMES),
)
.defaulting_to(OctaveLabels::Live)
.error_text(errors::ERR_SONG_BAD_OCTAVE_LABELS);
/// What a clip does when it ends where it says nothing.
pub static DEFAULT_FOLLOW_ACTION: Setting<ChoiceKind<FollowAction>> = Setting::new(
    SetlistWords::DEFAULT_FOLLOW_ACTION,
    labels::MSG_DEFAULT_FOLLOW_ACTION_LABEL,
    ChoiceKind::named(FOLLOW_ACTION_NAMES),
)
.defaulting_to(FollowAction::WithScene)
.error_text(errors::ERR_BAD_DEFAULT_FOLLOW_ACTION);
pub static REAL_TIME: Setting<FlagKind> =
    Setting::new(SetlistWords::REAL_TIME, labels::MSG_REAL_TIME_LABEL, FlagKind)
        .error_text(errors::ERR_REAL_TIME_NOT_TRUE_OR_FALSE);
/// The visualizer Arrange shows where a song chooses none; none where it is left out.
pub static VISUALIZER: Setting<ChoiceKind<Visualizer>> = Setting::optional(
    SetlistWords::VISUALIZER,
    labels::MSG_VISUALIZER_LABEL,
    ChoiceKind::named(VISUALIZER_NAMES),
);
/// The visualizers Arrange leaves out, by their words, in the visualizers' own order.
pub static HIDDEN_VISUALIZERS: Setting<CheckedKind<Vec<String>>> = Setting::optional(
    SetlistWords::HIDDEN_VISUALIZERS,
    labels::MSG_HIDE_VISUALIZERS_LABEL,
    CheckedKind::by(accept_anything),
)
.drawn(ControlKind::Chosen);
/// The Generators page's order, each step a generator's kind and its name, kept as its data.
pub static GENERATOR_ORDER: Setting<CheckedDataKind> = Setting::optional(
    SetlistWords::GENERATOR_ORDER,
    labels::MSG_GENERATOR_ORDER_LABEL,
    CheckedDataKind::by(accept_anything),
);
/// Whether a save under another name is kept from the set's own file.
pub static PROTECTED: Setting<FlagKind> =
    Setting::new(SetlistWords::PROTECTED, labels::MSG_PROTECTED_LABEL, FlagKind)
        .error_text(errors::ERR_PROTECTED_NOT_TRUE_OR_FALSE);

/// The octave a note of a kind is entered in, stepped between the octaves a note may have and shown as the set numbers
/// them.
const fn octave(name: &'static str, label: &'static str, default: i64) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(MIN_OCTAVE, MAX_OCTAVE))
        .defaulting_to(default)
        .error_text(errors::ERR_NOTE_BAD_OCTAVE)
        .drawn(ControlKind::StepOnly)
        .formatted_as(Format::octave())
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
            ObjectSetting::of(&VISUALIZER).none_labeled(marks::MSG_NONE_SHOWN),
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

fn step_sizes(_set: &Setlist, _around: &()) -> Vec<LabeledChoice> {
    plain_choices(STEP_SIZE_CHOICES)
}

/// Every visualizer, each shown by its name.
fn visualizers(_set: &Setlist, _around: &()) -> Vec<LabeledChoice> {
    let choice = |(word, name): &(&str, &str)| LabeledChoice::word(word, name.to_string());
    VISUALIZER_NAMES.iter().map(choice).collect()
}

/// A version's parts, its three whole numbers.
const VERSION_PARTS: usize = 3;

/// The version that wrote the file: three whole numbers joined by dots.
fn check_version(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let parts: Option<Vec<&str>> =
        value.as_str().map(|text| text.split(VERSION_SEPARATOR).collect());
    let is_part =
        |part: &&str| !part.is_empty() && part.chars().all(|digit| digit.is_ascii_digit());
    let fits = parts.is_some_and(|parts| parts.len() == VERSION_PARTS && parts.iter().all(is_part));
    refused_unless(fits, errors::ERR_SONG_BAD_VERSION, || as_value_of(value))
}
