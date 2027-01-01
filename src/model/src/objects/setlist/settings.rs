// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's settings, each declared once, and where they are placed: in the file's order, and on the window Song's tab
//! of the set, those that describe the set over the defaults of its patterns. The set is in nothing else, so its rows
//! need nothing around it.

use llamatron_core::data::Data;
use llamatron_core::editing::column::{ColumnShare, PlacedColumn};
use llamatron_core::editing::control::{ControlKind, TextArea};
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::text_lines::TextLinesKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{errors, labels, marks};

use super::Setlist;
use crate::constants::characters::VERSION_SEPARATOR;
use crate::constants::tabs;
use crate::file::constants::file_format::SetlistWords;
use crate::kinds::checked::CheckedKind;
use crate::kinds::octave::octave;
pub use crate::objects::pattern::{ENTRY_SIZE, STEP_SIZE};
use crate::schema::validation::{as_value_of, refused_unless, KnownNames};
use crate::values::note;

/// The version of the program that wrote the file.
pub static VERSION: Setting<CheckedKind<String>> = Setting::optional(
    SetlistWords::VERSION,
    labels::MSG_VERSION_LABEL,
    CheckedKind::by(check_version),
);
pub static NAME: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::NAME, labels::MSG_NAME_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT);
pub static AUTHOR: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::AUTHOR, labels::MSG_AUTHOR_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT);
/// The description of the set, and of each song, several lines typed in an area of its own.
pub static DESCRIPTION: Setting<TypedTextKind> =
    Setting::optional(SetlistWords::DESCRIPTION, labels::MSG_DESCRIPTION_LABEL, TypedTextKind)
        .error_text(errors::ERR_NOT_TEXT)
        .drawn(ControlKind::TextArea(DESCRIPTION_AREA));
/// The area a description is typed in, in characters.
const DESCRIPTION_AREA: TextArea = TextArea { rows: 4, columns: 70 };
pub static DEFAULT_DRUM_OCTAVE: Setting<WholeKind> = octave(
    SetlistWords::DEFAULT_DRUM_OCTAVE,
    labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL,
    note::DEFAULT_DRUM_OCTAVE,
)
.error_text(errors::ERR_NOTE_BAD_OCTAVE)
.drawn(ControlKind::StepOnly);
pub static REAL_TIME: Setting<FlagKind> =
    Setting::new(SetlistWords::REAL_TIME, labels::MSG_REAL_TIME_LABEL, FlagKind)
        .error_text(errors::ERR_REAL_TIME_NOT_TRUE_OR_FALSE);
/// The groups of patterns no pattern stands in, by name, each made by Add Group; a group a pattern stands in is known
/// by its patterns, so it is not listed.
pub(crate) static EMPTY_PATTERN_GROUPS: Setting<TextLinesKind> = Setting::optional(
    SetlistWords::EMPTY_PATTERN_GROUPS,
    labels::MSG_EMPTY_PATTERN_GROUPS_LABEL,
    TextLinesKind,
);
/// Whether a save under another name is kept from the set's own file.
pub static PROTECTED: Setting<FlagKind> =
    Setting::new(SetlistWords::PROTECTED, labels::MSG_PROTECTED_LABEL, FlagKind)
        .error_text(errors::ERR_PROTECTED_NOT_TRUE_OR_FALSE);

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

    /// The set's settings in the file's order, and their tab: what the set is, over what a new pattern copies.
    fn layout() -> ObjectLayout<Setlist> {
        let starting = vec![STEP_SIZE.id(), ENTRY_SIZE.id(), DEFAULT_DRUM_OCTAVE.id()];
        let entries = vec![
            ObjectSetting::of(&VERSION),
            ObjectSetting::of(&NAME),
            ObjectSetting::of(&AUTHOR),
            ObjectSetting::of(&DESCRIPTION),
            ObjectSetting::of(&STEP_SIZE),
            ObjectSetting::of(&ENTRY_SIZE).none_labeled(marks::MSG_ONE_STEP_SHOWN),
            ObjectSetting::of(&DEFAULT_DRUM_OCTAVE),
            ObjectSetting::of(&REAL_TIME),
            ObjectSetting::of(&EMPTY_PATTERN_GROUPS),
            ObjectSetting::of(&PROTECTED),
        ];
        ObjectLayout::filed(entries).with_tab(SettingsTab {
            top: vec![NAME.id(), AUTHOR.id(), PROTECTED.id(), DESCRIPTION.id()],
            column_groups: vec![vec![PlacedColumn::from_heading(
                labels::MSG_DEFAULTS_HEADING,
                starting,
            )
            .with_share(ColumnShare::Half)]],
            ..SettingsTab::new(tabs::SET, Vec::new())
        })
    }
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
