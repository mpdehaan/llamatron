// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the import dialog asks of a MIDI file's import, each choice declared once: the song's name, the longest pattern,
//! whether every pattern gets a name of its own, chords as chords, whether CCs come in, and the step size, worked out of
//! the file where left out.

use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::STEP_SIZE;
use llamatron_strings::text::fill;
use llamatron_strings::{importing, named};

use crate::constants::ImportChoiceWords;

/// The longest pattern the import may make, in steps, as the import dialog offers it.
const LONGEST_PATTERN_CHOICES: [i64; 5] = [8, 16, 32, 64, 128];
const DEFAULT_LONGEST_PATTERN: i64 = 32;
/// The step sizes offered in place of the one worked out of the file, as fractions of a whole note.
const STEP_SIZES: [(i128, i128); 4] = [(1, 32), (1, 16), (1, 8), (1, 4)];

/// The name of the song the import makes.
pub static SONG_NAME: SettingDeclaration<TypedTextKind> = SettingDeclaration::new(
    ImportChoiceWords::SONG_NAME,
    importing::MSG_IMPORT_SONG_NAME,
    TypedTextKind,
);
/// The most steps a pattern the import makes may have; a longer stretch is cut into several.
pub static LONGEST_PATTERN: SettingDeclaration<ListedNumber> = SettingDeclaration::new(
    ImportChoiceWords::LONGEST_PATTERN,
    importing::MSG_IMPORT_LONGEST,
    ListedNumber::shown_by(&LONGEST_PATTERN_CHOICES, steps_text),
)
.defaulting_to(DEFAULT_LONGEST_PATTERN);
/// Whether every pattern gets a name of its own, in place of sharing one with a pattern of the same notes.
pub static UNIQUE_NAMES: SettingDeclaration<FlagKind> = SettingDeclaration::new(
    ImportChoiceWords::UNIQUE_NAMES,
    importing::MSG_IMPORT_UNIQUE_NAMES,
    FlagKind,
)
.defaulting_to(true);
/// Whether notes played together come in as chords, in place of extra tracks.
pub static CHORDS: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(ImportChoiceWords::CHORDS, importing::MSG_IMPORT_CHORDS, FlagKind)
        .defaulting_to(true)
        .shown_as(Format::worded(importing::MSG_IMPORT_AS_CHORDS, importing::MSG_IMPORT_AS_TRACKS));
/// Whether the file's CCs come in.
pub static CONTROLS: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(ImportChoiceWords::CONTROLS, importing::MSG_IMPORT_CONTROLS, FlagKind)
        .defaulting_to(true);

fn steps_text(steps: i64) -> String {
    named(importing::MSG_IMPORT_STEPS, &[(fill::COUNT, steps.into())])
}

/// The choices of one file's import, and the step size the file's notes give, which the import takes where the step
/// size is left out.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportChoices {
    settings: Settings,
    found_step_size: Rational,
}

impl ImportChoices {
    /// The choices the dialog starts on, for a song of a name, of a file whose notes give a step size.
    pub(crate) fn named(song_name: &str, found_step_size: Rational) -> ImportChoices {
        let mut choices = ImportChoices { settings: Settings::default(), found_step_size };
        // Any text is a song's name the import can take.
        let _ = choices.set(&SONG_NAME, Some(song_name.to_string()));
        choices
    }

    /// The step size the import cuts to: the one chosen, else the one the file's notes give.
    pub(crate) fn step_size(&self) -> Rational {
        self.own(&STEP_SIZE).unwrap_or(self.found_step_size)
    }
}

impl HasSettings for ImportChoices {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ImportChoices {
    fn of(settings: Settings) -> ImportChoices {
        ImportChoices { settings, found_step_size: Rational::ZERO }
    }

    fn layout() -> ObjectLayout<ImportChoices> {
        let step_size =
            ObjectSetting::of(&STEP_SIZE).offering(step_sizes).left_out_shown_as(found_step_text);
        ObjectLayout::column(
            importing::MSG_IMPORT_TITLE,
            vec![
                ObjectSetting::of(&SONG_NAME).not_cleared(),
                ObjectSetting::of(&LONGEST_PATTERN),
                ObjectSetting::of(&UNIQUE_NAMES),
                ObjectSetting::of(&CHORDS),
                ObjectSetting::of(&CONTROLS),
                step_size,
            ],
        )
    }
}

fn step_sizes(_choices: &ImportChoices, _around: &()) -> Vec<ShownChoice> {
    let size = |(numerator, denominator): &(i128, i128)| {
        let shown = Rational::new(*numerator, *denominator).to_string();
        ShownChoice::of(PlainValue::Text(shown.clone()), shown)
    };
    STEP_SIZES.iter().map(size).collect()
}

/// The step size left out shows the one the file's notes give.
fn found_step_text(choices: &ImportChoices, _around: &()) -> Option<String> {
    let size = choices.found_step_size.to_string();
    Some(named(importing::MSG_IMPORT_AUTO_STEP, &[(fill::SIZE, size.as_str().into())]))
}
