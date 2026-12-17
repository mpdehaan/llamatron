// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern, each declared once, in the file's order: how long a step is, its time signature, how far
//! an entered note reaches, its type (the track's own setting: notes, one drum or a kit), the order its steps play in,
//! and its group.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_strings::{errors, labels, messages};

use crate::constants::tabs;
use crate::file::constants::file_format::{PatternWords, TIME_SIGNATURE_CHOICES};
use crate::kinds::checked::CheckedKind;
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::step_direction::{StepDirection, STEP_DIRECTION_NAMES};
use crate::objects::pattern::Pattern;
use crate::objects::setlist::{self, Setlist};
use crate::objects::song::Song;
use crate::objects::track_type::{type_lock, TRACK_TYPE};
use crate::schema::validation::{time_signature, KnownNames};
use crate::values::time_signature::TimeSignature;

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
/// Where a pattern's page shows it: its set, and the current song, whose time signature and entry size it plays where
/// it leaves its own out.
pub struct PatternContext<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
}

/// A pattern's settings in the file's order, each it may leave out taking its value from the set or the song; its
/// page's Details tab shows those a person changes on the pattern.
pub(crate) fn pattern_layout<'a>() -> ObjectLayout<Pattern, PatternContext<'a>> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&STEP_SIZE).inherited_from(InheritedFrom::Set, set_step_size),
        ObjectSetting::of(&TIME_SIGNATURE).inherited_from(InheritedFrom::Song, song_time_signature),
        ObjectSetting::of(&ENTRY_SIZE).inherited_from(InheritedFrom::Song, song_entry_size),
        ObjectSetting::of(&TRACK_TYPE).locked(type_lock),
        ObjectSetting::of(&DIRECTION),
        ObjectSetting::of(&GROUP),
    ])
    .tab(
        tabs::DETAILS,
        vec![(None, vec![STEP_SIZE.id(), TIME_SIGNATURE.id(), ENTRY_SIZE.id(), DIRECTION.id()])],
    )
}

/// The set's step size, which a pattern plays where it leaves its own out.
fn set_step_size(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    STEP_SIZE.kind().to_plain(&around.set.get(&setlist::STEP_SIZE))
}

/// The song's time signature, which a pattern plays where it leaves its own out.
fn song_time_signature(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    TIME_SIGNATURE.kind().to_plain(&around.song.get(&TIME_SIGNATURE))
}

/// The entry size a pattern plays where it leaves its own out: the song's, else one of its steps.
fn song_entry_size(pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    let step_size = around.set.pattern_step_size(pattern);
    ENTRY_SIZE.kind().to_plain(&entry_size_above(around.song, step_size))
}

/// The entry size of a song a pattern leaves its own out in: the song's own, else one step of a step size.
pub fn entry_size_above(song: &Song, step_size: Rational) -> Rational {
    song.own(&ENTRY_SIZE).unwrap_or(step_size)
}

/// A time signature written like 6/8.
fn check_time_signature(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    time_signature(value).map(drop)
}
