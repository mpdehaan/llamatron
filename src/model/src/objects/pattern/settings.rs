// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern, each declared once: its type (the track's own setting: notes, one drum or a kit), its
//! group, how long a step is, its time signature and the grouping of its bars' beats, how far an entered note reaches,
//! and the order its steps play in; its layout lists them in the file's order.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, TextArea};
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::text_lines::TextLinesKind;
use llamatron_core::editing::plain::{AsPlain as _, PlainValue};
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_strings::{errors, fill, labels, marks, messages, named};
use llamatron_synthesis::synth::oscillators::speech::line::Phrase;

use crate::addresses::scope::ReadScope;
use crate::constants::tabs;
use crate::file::constants::file_format::{PatternWords, TIME_SIGNATURE_CHOICES};
use crate::kinds::checked::CheckedKind;
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::step_order::{StepOrder, STEP_ORDER_NAMES};
use crate::objects::pattern::roll::plays_lengths;
use crate::objects::pattern::Pattern;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track_type::{type_lock, TrackType, TRACK_TYPE};
use crate::schema::validation::{time_signature, KnownNames};
use crate::values::grouping::Grouping;
use crate::values::time_signature::TimeSignature;

/// The longest a step is, in whole notes.
pub const MAX_STEP_SIZE: i64 = 4;

/// The step size a pattern plays where it chooses none.
pub const DEFAULT_STEP_SIZE: Rational = Rational::from_lowest_terms(1, 16);

pub static STEP_SIZE: Setting<StepLengthKind> = Setting::new(
    PatternWords::STEP_SIZE,
    labels::MSG_STEP_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
)
.defaulting_to(DEFAULT_STEP_SIZE);
pub static TIME_SIGNATURE: Setting<CheckedKind<TimeSignature>> = Setting::new(
    PatternWords::TIME_SIGNATURE,
    labels::MSG_TIME_SIGNATURE_LABEL,
    CheckedKind::by(check_time_signature).listing(TIME_SIGNATURE_CHOICES),
);
/// How the bars gather their beats into groups, such as 2+2+3; where it is left out, the time signature's usual
/// grouping plays.
pub static GROUPING: Setting<CheckedKind<Grouping>> = Setting::optional(
    PatternWords::GROUPING,
    labels::MSG_GROUPING_LABEL,
    CheckedKind::by(check_grouping),
)
.drawn(ControlKind::Chosen);
/// How long an entered note is; one step where it is left out.
pub static ENTRY_SIZE: Setting<StepLengthKind> = Setting::optional(
    PatternWords::ENTRY_SIZE,
    labels::MSG_ENTRY_SIZE_LABEL,
    StepLengthKind::at_most(MAX_STEP_SIZE),
);
/// The order the steps play in, forward where it is left out.
pub static STEP_ORDER: Setting<ChoiceKind<StepOrder>> = Setting::new(
    PatternWords::STEP_ORDER,
    labels::MSG_STEP_ORDER_LABEL,
    ChoiceKind::named(STEP_ORDER_NAMES),
)
.error_text(errors::ERR_BAD_STEP_ORDER);
/// The group the Patterns page lists the pattern under; none where it is left out.
pub static GROUP: Setting<TypedTextKind> =
    Setting::optional(PatternWords::GROUP, messages::MSG_GROUP_TITLE, TypedTextKind);
/// The lines a speech synth says, one each pass of the pattern, under the remark that only a speech synth says them;
/// a line that counts where it is left out, and nothing once it is cleared.
pub static WORDS: Setting<TextLinesKind> =
    Setting::new(PatternWords::WORDS, labels::MSG_WORDS_LABEL, TextLinesKind)
        .defaulting_to(&[labels::MSG_DEFAULT_WORDS])
        .drawn(ControlKind::TextArea(WORDS_AREA))
        .with_remark(labels::MSG_WORDS_REMARK);
/// Why typed Words, a pattern's or an instrument's Preview words, cannot be stored: the first line Speech cannot read,
/// such as one with an unknown sound between slashes, with its line and its character's place; None where every line
/// reads.
pub(crate) fn words_refusal<O, C>(_: &O, _: &C, words: &PlainValue) -> Option<Refused> {
    let lines = WORDS.kind().value_of(words)?;
    lines.iter().enumerate().find_map(|(at, line)| {
        let error = Phrase::from_line(line).err()?;
        let values = [(fill::NUMBER, (at + 1).into()), (fill::VALUE, error.to_string().into())];
        Some(Refused::said(named(errors::ERR_WORDS_LINE, &values)))
    })
}

/// The area the words are typed in, in characters: a line a word or a phrase.
pub(crate) const WORDS_AREA: TextArea = TextArea { rows: 8, columns: 30 };

/// Where a pattern's page shows it: the pattern by its name in its set, and the current song, whose time signature and
/// grouping a new pattern copies.
pub struct PatternContext<'a> {
    pub scope: ReadScope<'a>,
    pub name: &'a str,
}

impl<'a> PatternContext<'a> {
    fn set(&self) -> &'a Setlist {
        self.scope.setlist()
    }

    fn song(&self) -> &'a Song {
        self.scope.song()
    }
}

/// A pattern's settings in the file's order; its page's Details tab shows those a person changes on the pattern.
pub(crate) fn pattern_layout<'a>() -> ObjectLayout<Pattern, PatternContext<'a>> {
    let entries = vec![
        ObjectSetting::of(&TRACK_TYPE).locked(type_lock),
        ObjectSetting::of(&GROUP),
        ObjectSetting::of(&STEP_SIZE).copied_from(set_step_size),
        ObjectSetting::of(&TIME_SIGNATURE).copied_from(song_time_signature),
        ObjectSetting::of(&GROUPING)
            .offering(pattern_groupings)
            .copied_from(song_grouping)
            .defaulting_by(usual_pattern_grouping),
        ObjectSetting::of(&ENTRY_SIZE)
            .copied_from(set_entry_size)
            .none_labeled(marks::MSG_ONE_STEP_SHOWN)
            .when_in(has_entry_size),
        ObjectSetting::of(&STEP_ORDER),
        ObjectSetting::of(&WORDS).refusing(words_refusal),
    ];
    let timing =
        vec![STEP_SIZE.id(), TIME_SIGNATURE.id(), GROUPING.id(), ENTRY_SIZE.id(), STEP_ORDER.id()];
    ObjectLayout::filed(entries).tab(
        tabs::DETAILS,
        vec![(labels::MSG_TIMING_HEADING, timing), (labels::MSG_SPEECH_HEADING, vec![WORDS.id()])],
    )
}

/// Whether a pattern's page offers how long an entered note is: a kit's, and one whose notes sound for as long as they
/// last; not one of a drum whose hit rings out on its own, each note of which is a step long.
fn has_entry_size(pattern: &Pattern, around: &PatternContext<'_>) -> bool {
    pattern.get(&TRACK_TYPE) == TrackType::Kit || plays_lengths(around.scope, around.name)
}

fn set_step_size(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    STEP_SIZE.kind().to_plain(&around.set().get(&STEP_SIZE))
}

fn song_time_signature(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    around.song().get(&TIME_SIGNATURE).to_plain()
}

/// Every grouping of a time signature, as a picker offers them.
pub(crate) fn grouping_choices(signature: TimeSignature) -> Vec<LabeledChoice> {
    let text = |grouping: Grouping| grouping.to_text();
    let choice = |text: String| LabeledChoice::word(&text, text.clone());
    Grouping::every_split(signature).into_iter().map(text).map(choice).collect()
}

fn pattern_groupings(pattern: &Pattern, _around: &PatternContext<'_>) -> Vec<LabeledChoice> {
    grouping_choices(pattern.get(&TIME_SIGNATURE))
}

/// The song's own grouping; nothing where the pattern plays in another time signature, which it does not fit.
fn song_grouping(pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    let song = around.song();
    let grouping =
        song.own(&GROUPING).filter(|_| pattern.get(&TIME_SIGNATURE) == song.get(&TIME_SIGNATURE));
    grouping.map_or(PlainValue::Nothing, |grouping| grouping.to_plain())
}

fn usual_pattern_grouping(pattern: &Pattern, _around: &PatternContext<'_>) -> PlainValue {
    Grouping::usual(pattern.get(&TIME_SIGNATURE)).to_plain()
}

fn set_entry_size(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    let size = around.set().own(&ENTRY_SIZE);
    size.map_or(PlainValue::Nothing, |size| ENTRY_SIZE.kind().to_plain(&size))
}

/// A time signature written like 6/8.
fn check_time_signature(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    time_signature(value).map(drop)
}

/// A grouping written like 2+2+3.
fn check_grouping(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    Grouping::from_text(&value.as_written())?;
    Ok(())
}
