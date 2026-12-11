// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern, each declared once, in the file's order: how long a step is, its time signature, how far
//! an entered note reaches, whether it plays a drum or a kit, the order its steps play in, its group, and the scale
//! length it is written for.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{errors, labels, messages};

use crate::file::constants::file_format::PatternWords;
use crate::kinds::checked::CheckedKind;
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::step_direction::{StepDirection, STEP_DIRECTION_NAMES};
use crate::objects::pattern::Pattern;
use crate::schema::tables::limits::{MAX_SCALE_LENGTH, MAX_STEP_SIZE, MIN_SCALE_LENGTH};
use crate::schema::tables::settings::Check;
use crate::values::time_signature::TimeSignature;

/// How long each step is; the set's step size plays where it is left out.
pub static STEP_SIZE: SettingDeclaration<StepLengthKind> = SettingDeclaration::optional(
    PatternWords::STEP_SIZE,
    labels::MSG_STEP_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
);
/// The pattern's time signature; the song's plays where it is left out.
pub static TIME_SIGNATURE: SettingDeclaration<CheckedKind<TimeSignature>> =
    SettingDeclaration::optional(
        PatternWords::TIME_SIGNATURE,
        labels::MSG_TIME_SIGNATURE_LABEL,
        CheckedKind::by(Check::TimeSignature),
    );
/// How far the cursor moves after a note is entered; the song's plays where it is left out.
pub static ENTRY_SIZE: SettingDeclaration<StepLengthKind> = SettingDeclaration::optional(
    PatternWords::ENTRY_SIZE,
    labels::MSG_ENTRY_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
);
/// Whether the pattern plays one drum.
pub static DRUM: SettingDeclaration<FlagKind> =
    SettingDeclaration::optional(PatternWords::DRUM, labels::MSG_DRUM_KIND, FlagKind)
        .refused_with(errors::ERR_DRUM_NOT_TRUE_OR_FALSE);
/// Whether the pattern plays a kit.
pub static KIT: SettingDeclaration<FlagKind> =
    SettingDeclaration::optional(PatternWords::KIT, labels::MSG_KIT_KIND, FlagKind)
        .refused_with(errors::ERR_KIT_NOT_TRUE_OR_FALSE);
/// The order the steps play in, forward where it is left out.
pub static DIRECTION: SettingDeclaration<ChoiceKind<StepDirection>> = SettingDeclaration::new(
    PatternWords::DIRECTION,
    labels::MSG_DIRECTION_LABEL,
    ChoiceKind::named(STEP_DIRECTION_NAMES),
)
.refused_with(errors::ERR_BAD_DIRECTION);
/// The group the Patterns page lists the pattern under; none where it is left out.
pub static GROUP: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(PatternWords::GROUP, messages::MSG_GROUP_TITLE, TypedTextKind);
/// How many degrees make an octave of the scale the pattern is written for; its scale's where it is left out.
pub static SCALE_LENGTH: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    PatternWords::SCALE_LENGTH,
    labels::MSG_SCALE_LENGTH_LABEL,
    WholeKind::between(MIN_SCALE_LENGTH, MAX_SCALE_LENGTH),
);

/// A pattern's settings in the file's order.
pub(crate) fn pattern_layout() -> ObjectLayout<Pattern> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&STEP_SIZE),
        ObjectSetting::of(&TIME_SIGNATURE),
        ObjectSetting::of(&ENTRY_SIZE),
        ObjectSetting::through(&DRUM, Pattern::set_drum),
        ObjectSetting::of(&KIT),
        ObjectSetting::of(&DIRECTION),
        ObjectSetting::of(&GROUP),
        ObjectSetting::of(&SCALE_LENGTH),
    ])
}
