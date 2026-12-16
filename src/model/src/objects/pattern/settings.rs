// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern, each declared once, in the file's order: how long a step is, its time signature, how far
//! an entered note reaches, its type (the track's own setting: notes, one drum or a kit), the order its steps play in, its group, and the scale
//! length it is written for.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{errors, labels, messages};

use crate::constants::tabs;
use crate::file::constants::file_format::{PatternWords, TIME_SIGNATURE_CHOICES};
use crate::kinds::checked::CheckedKind;
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::step_direction::{StepDirection, STEP_DIRECTION_NAMES};
use crate::objects::pattern::Pattern;
use crate::objects::track_type::TRACK_TYPE;
use crate::schema::validation::{time_signature, KnownNames};
use crate::values::time_signature::TimeSignature;

/// The fewest notes a pattern's scale has.
pub const MIN_SCALE_LENGTH: i64 = 5;
/// The most notes a pattern's scale has.
pub const MAX_SCALE_LENGTH: i64 = 12;
/// The longest a step is, in whole notes.
pub const MAX_STEP_SIZE: i64 = 4;

/// How long each step is; the set's step size plays where it is left out.
pub static STEP_SIZE: Setting<StepLengthKind> = Setting::optional(
    PatternWords::STEP_SIZE,
    labels::MSG_STEP_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
);
/// The pattern's time signature; the song's plays where it is left out.
pub static TIME_SIGNATURE: Setting<CheckedKind<TimeSignature>> = Setting::optional(
    PatternWords::TIME_SIGNATURE,
    labels::MSG_TIME_SIGNATURE_LABEL,
    CheckedKind::by(check_time_signature).listing(TIME_SIGNATURE_CHOICES),
);
/// How far the cursor moves after a note is entered; the song's plays where it is left out.
pub static ENTRY_SIZE: Setting<StepLengthKind> = Setting::optional(
    PatternWords::ENTRY_SIZE,
    labels::MSG_ENTRY_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
);
/// The order the steps play in, forward where it is left out.
pub static DIRECTION: Setting<ChoiceKind<StepDirection>> = Setting::new(
    PatternWords::DIRECTION,
    labels::MSG_DIRECTION_LABEL,
    ChoiceKind::named(STEP_DIRECTION_NAMES),
)
.error_text(errors::ERR_BAD_DIRECTION);
/// The group the Patterns page lists the pattern under; none where it is left out.
pub static GROUP: Setting<TypedTextKind> =
    Setting::optional(PatternWords::GROUP, messages::MSG_GROUP_TITLE, TypedTextKind);
/// How many degrees make an octave of the scale the pattern is written for; its scale's where it is left out.
pub static SCALE_LENGTH: Setting<WholeKind> = Setting::optional(
    PatternWords::SCALE_LENGTH,
    labels::MSG_SCALE_LENGTH_LABEL,
    WholeKind::between(MIN_SCALE_LENGTH, MAX_SCALE_LENGTH),
);

/// A pattern's settings in the file's order; its page's Details tab shows those a person changes on the pattern, Scale
/// length only on a melodic pattern.
pub(crate) fn pattern_layout() -> ObjectLayout<Pattern> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&STEP_SIZE),
        ObjectSetting::of(&TIME_SIGNATURE),
        ObjectSetting::of(&ENTRY_SIZE),
        ObjectSetting::through(&TRACK_TYPE, Pattern::set_track_type),
        ObjectSetting::of(&DIRECTION),
        ObjectSetting::of(&GROUP),
        ObjectSetting::of(&SCALE_LENGTH).when(|pattern| !pattern.is_drum()),
    ])
    .tab(
        tabs::DETAILS,
        vec![(
            None,
            vec![
                STEP_SIZE.id(),
                TIME_SIGNATURE.id(),
                ENTRY_SIZE.id(),
                DIRECTION.id(),
                SCALE_LENGTH.id(),
            ],
        )],
    )
}

/// A time signature written like 6/8.
fn check_time_signature(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    time_signature(value).map(drop)
}
