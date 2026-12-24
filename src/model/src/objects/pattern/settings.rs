// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern, each declared once: its type (the track's own setting: notes, one drum or a kit), its
//! group, how long a step is, its time signature and the grouping of its bars' beats, how far an entered note reaches,
//! the order its steps play in, and its fades; its layout lists them in the file's order.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, TextArea};
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::text_lines::TextLinesKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::{AsPlain as _, PlainValue};
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::Rational;
use llamatron_strings::{errors, fill, labels, messages, named};
use llamatron_synthesis::synth::oscillators::speech::line::Phrase;

use crate::addresses::scope::ReadScope;
use crate::constants::tabs;
use crate::file::constants::file_format::{FadeWords, PatternWords, TIME_SIGNATURE_CHOICES};
use crate::kinds::checked::CheckedKind;
use crate::kinds::step_length::StepLengthKind;
use crate::objects::choices::fade_apply::{FadeApply, FADE_APPLY_NAMES};
use crate::objects::choices::ramp::{fades_tab, loudness, ramp_over, RampSettings};
use crate::objects::choices::step_direction::{StepDirection, STEP_DIRECTION_NAMES};
use crate::objects::pattern::roll::plays_lengths;
use crate::objects::pattern::Pattern;
use crate::objects::setlist::{self, Setlist};
use crate::objects::song::Song;
use crate::objects::track_type::{type_lock, TrackType, TRACK_TYPE};
use crate::schema::validation::{time_signature, KnownNames};
use crate::values::grouping::Grouping;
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
/// How the pattern's bars gather their beats into groups, such as 2+2+3; where it is left out, the song's plays while
/// the pattern plays in the song's time signature, else its time signature's usual grouping.
pub static GROUPING: Setting<CheckedKind<Grouping>> = Setting::optional(
    PatternWords::GROUPING,
    labels::MSG_GROUPING_LABEL,
    CheckedKind::by(check_grouping),
)
.drawn(ControlKind::Chosen);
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
/// The pattern's fade in, over the first time it plays in a clip or each time.
pub static FADE_IN: RampSettings<WholeKind> = RampSettings {
    start: loudness(FadeWords::IN_START, labels::MSG_FADE_IN_START_LABEL)
        .short(labels::MSG_START_RAMP_PART),
    end: loudness(FadeWords::IN_END, labels::MSG_FADE_IN_END_LABEL)
        .short(labels::MSG_END_RAMP_PART),
    over: ramp_over(FadeWords::IN_OVER, labels::MSG_FADE_IN_OVER_LABEL),
};
/// The pattern's fade out, over the last time it plays in a clip or each time.
pub static FADE_OUT: RampSettings<WholeKind> = RampSettings {
    start: loudness(FadeWords::OUT_START, labels::MSG_FADE_OUT_START_LABEL)
        .short(labels::MSG_START_RAMP_PART),
    end: loudness(FadeWords::OUT_END, labels::MSG_FADE_OUT_END_LABEL)
        .short(labels::MSG_END_RAMP_PART),
    over: ramp_over(FadeWords::OUT_OVER, labels::MSG_FADE_OUT_OVER_LABEL),
};
/// Whether the fade in plays once in a clip or each time the pattern plays.
pub static FADE_IN_APPLY: Setting<ChoiceKind<FadeApply>> =
    fade_apply(FadeWords::IN_APPLY, labels::MSG_FADE_IN_APPLY_LABEL);
/// Whether the fade out plays once in a clip or each time the pattern plays.
pub static FADE_OUT_APPLY: Setting<ChoiceKind<FadeApply>> =
    fade_apply(FadeWords::OUT_APPLY, labels::MSG_FADE_OUT_APPLY_LABEL);

/// When a fade of the pattern plays, once where it is left out.
const fn fade_apply(name: &'static str, label: &'static str) -> Setting<ChoiceKind<FadeApply>> {
    Setting::new(name, label, ChoiceKind::named(FADE_APPLY_NAMES))
        .error_text(errors::ERR_BAD_FADE_APPLY)
        .short(labels::MSG_APPLY_RAMP_PART)
}

/// Where a pattern's page shows it: the pattern by its name in its set, and the current song, whose time signature and
/// entry size it plays where it leaves its own out.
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

/// A pattern's settings in the file's order, each it may leave out taking its value from the set or the song; its
/// page's Details tab shows those a person changes on the pattern.
pub(crate) fn pattern_layout<'a>() -> ObjectLayout<Pattern, PatternContext<'a>> {
    let mut entries = vec![
        ObjectSetting::of(&TRACK_TYPE).locked(type_lock),
        ObjectSetting::of(&GROUP),
        ObjectSetting::of(&STEP_SIZE).inherited_from(InheritedFrom::Set, set_step_size),
        ObjectSetting::of(&TIME_SIGNATURE).inherited_from(InheritedFrom::Song, song_time_signature),
        ObjectSetting::of(&GROUPING)
            .offering(pattern_groupings)
            .inherited_from(InheritedFrom::Song, song_grouping)
            .defaulting_by(usual_pattern_grouping),
        ObjectSetting::of(&ENTRY_SIZE)
            .inherited_from(InheritedFrom::Song, song_entry_size)
            .when_in(has_entry_size),
        ObjectSetting::of(&DIRECTION),
        ObjectSetting::of(&WORDS).refusing(words_refusal),
    ];
    entries.extend(FADE_IN.entries());
    entries.push(ObjectSetting::of(&FADE_IN_APPLY));
    entries.extend(FADE_OUT.entries());
    entries.push(ObjectSetting::of(&FADE_OUT_APPLY));
    let fades =
        [[FADE_IN.ids(), vec![FADE_IN_APPLY.id()]], [FADE_OUT.ids(), vec![FADE_OUT_APPLY.id()]]];
    let timing =
        vec![STEP_SIZE.id(), TIME_SIGNATURE.id(), GROUPING.id(), ENTRY_SIZE.id(), DIRECTION.id()];
    ObjectLayout::filed(entries)
        .tab(
            tabs::DETAILS,
            vec![
                (labels::MSG_TIMING_HEADING, timing),
                (labels::MSG_SPEECH_HEADING, vec![WORDS.id()]),
            ],
        )
        .with_tab(fades_tab(fades.map(|ids| ids.concat())))
}

/// Whether a pattern's page offers how long an entered note is: a kit's, and one whose notes sound for as long as they
/// last; not one of a drum whose hit rings out on its own, each note of which is a step long.
fn has_entry_size(pattern: &Pattern, around: &PatternContext<'_>) -> bool {
    pattern.get(&TRACK_TYPE) == TrackType::Kit || plays_lengths(around.scope, around.name)
}

/// The set's step size, which a pattern plays where it leaves its own out.
fn set_step_size(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    STEP_SIZE.kind().to_plain(&around.set().get(&setlist::STEP_SIZE))
}

/// The song's time signature, which a pattern plays where it leaves its own out.
fn song_time_signature(_pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    TIME_SIGNATURE.kind().to_plain(&around.song().get(&TIME_SIGNATURE))
}

/// The time signature a pattern plays in a song: its own, else the song's.
pub fn time_signature_played(pattern: &Pattern, song: &Song) -> TimeSignature {
    pattern.own(&TIME_SIGNATURE).unwrap_or_else(|| song.get(&TIME_SIGNATURE))
}

/// The grouping a song or a pattern of its own chooses, where it fills a bar of the time signature played, else that
/// time signature's usual grouping.
fn grouping_or_usual(own: Option<Grouping>, signature: TimeSignature) -> Grouping {
    own.filter(|grouping| grouping.fits(signature)).unwrap_or_else(|| Grouping::usual(signature))
}

/// The grouping a song's bars play in: its own, else its time signature's usual one.
fn song_grouping_played(song: &Song) -> Grouping {
    grouping_or_usual(song.own(&GROUPING), song.get(&TIME_SIGNATURE))
}

/// The grouping a pattern plays in a song: its own, else the song's while the pattern plays in the song's time
/// signature, else its time signature's usual one.
pub fn grouping_played(pattern: &Pattern, song: &Song) -> Grouping {
    let signature = time_signature_played(pattern, song);
    match pattern.own(&GROUPING) {
        None if signature == song.get(&TIME_SIGNATURE) => song_grouping_played(song),
        own => grouping_or_usual(own, signature),
    }
}

/// Every grouping of a time signature, as a picker offers them.
pub(crate) fn grouping_choices(signature: TimeSignature) -> Vec<LabeledChoice> {
    let text = |grouping: Grouping| grouping.to_text();
    let choice = |text: String| LabeledChoice::word(&text, text.clone());
    Grouping::every_split(signature).into_iter().map(text).map(choice).collect()
}

/// The groupings of the time signature a pattern plays in.
fn pattern_groupings(pattern: &Pattern, around: &PatternContext<'_>) -> Vec<LabeledChoice> {
    grouping_choices(time_signature_played(pattern, around.song()))
}

/// The song's own grouping, which a pattern plays where it leaves its own out while it plays in the song's time
/// signature; nothing where the song chooses none or the pattern plays in another time signature.
fn song_grouping(pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    let signature = around.song().get(&TIME_SIGNATURE);
    match around.song().own(&GROUPING) {
        Some(grouping) if time_signature_played(pattern, around.song()) == signature => {
            GROUPING.kind().to_plain(&grouping)
        }
        _ => PlainValue::Nothing,
    }
}

/// The usual grouping of the time signature a pattern plays in, which plays where neither it nor its song chooses one.
fn usual_pattern_grouping(pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    Grouping::usual(time_signature_played(pattern, around.song())).to_plain()
}

/// The entry size a pattern plays where it leaves its own out: the song's, else one of its steps.
fn song_entry_size(pattern: &Pattern, around: &PatternContext<'_>) -> PlainValue {
    let step_size = around.set().pattern_step_size(pattern);
    ENTRY_SIZE.kind().to_plain(&entry_size_above(around.song(), step_size))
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

/// A grouping written like 2+2+3.
fn check_grouping(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    Grouping::from_text(&value.as_written())?;
    Ok(())
}
