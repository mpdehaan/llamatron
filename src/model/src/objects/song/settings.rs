// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's settings, each declared once, and where they stand: in the file's order, and on the song page's Song
//! tab, with the choices its set and its own tracks offer. Its time signature, grouping and entry size are a pattern's
//! settings, and its author and description the set's, written under the same words; its wizard's choices and its mixers
//! are stored as their data.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::{AsPlain as _, PlainValue};
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::rational::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages};
pub use llamatron_synthesis::song_mixers::{MASTER, MIXERS};

use super::Song;
use crate::constants::tabs;
use crate::file::constants::file_format::{GrooveWords, SetSectionWords, SongWords};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::choices::live_responsiveness::{LiveResponsiveness, LIVE_RESPONSIVENESS_NAMES};
use crate::objects::ids::TrackId;
use crate::objects::pattern::settings::grouping_choices;
pub use crate::objects::pattern::settings::{ENTRY_SIZE, GROUPING, TIME_SIGNATURE};
use crate::objects::row_choices::{plain_choices, scale_choices, song_groove_choices};
use crate::objects::setlist::Setlist;
pub use crate::objects::setlist::{AUTHOR, DESCRIPTION};
use crate::objects::song::genres::{GENRES, SUBGENRES};
use crate::schema::validation::{
    as_value_of, check_number, check_track_id, refused_unless, Blank, KnownNames, Lookup,
};
use crate::values::grouping::Grouping;

/// The slowest a song plays, in beats a minute.
pub const MIN_TEMPO: i64 = 20;
/// The fastest a song plays, in beats a minute.
pub const MAX_TEMPO: i64 = 999;
/// The tempo a song plays at where it names none, in beats a minute.
pub const DEFAULT_TEMPO: i64 = 120;
/// The velocity a step with no velocity typed plays at where neither its track nor its song names one: ordinary
/// playing, leaving room above it for accents (1530 A, 1572 A).
pub const DEFAULT_SONG_VELOCITY: i64 = 100;

/// Where a song stands: its set.
pub struct SongContext<'a> {
    pub set: &'a Setlist,
}

/// Its beats a minute, any number a file writes; a page steps it between the tempos it offers.
pub static TEMPO: Setting<CheckedKind<Rational>> =
    Setting::new(SongWords::TEMPO, labels::MSG_TEMPO_LABEL, CheckedKind::by(check_number))
        .defaulting_to(|| Rational::whole(DEFAULT_TEMPO.into()))
        .drawn(ControlKind::Stepped)
        .formatted_as(Format::filled(marks::MSG_TEMPO_SHOWN, fill::TEMPO));
/// The scale it plays in; none where it is left out.
pub static SCALE: Setting<CheckedKind<String>> =
    Setting::optional(SongWords::SCALE, labels::MSG_SCALE_LABEL, CheckedKind::by(check_scale))
        .drawn(ControlKind::Chosen);
/// The groove it plays with; no groove where it is left out.
pub static GROOVE: Setting<CheckedKind<String>> =
    Setting::new(SongWords::GROOVE, labels::MSG_GROOVE_LABEL, CheckedKind::by(check_groove))
        .defaulting_to(|| GrooveWords::NO_GROOVE.to_string())
        .drawn(ControlKind::Chosen);
/// What a step with no velocity typed plays at on a track with no Default velocity of its own.
pub static DEFAULT_VELOCITY: Setting<WholeKind> = Setting::new(
    SongWords::DEFAULT_VELOCITY,
    labels::MSG_DEFAULT_VELOCITY_LABEL,
    WholeKind::between(MIN_VELOCITY, MAX_VELOCITY),
)
.defaulting_to(DEFAULT_SONG_VELOCITY)
.error_text(errors::ERR_BAD_DEFAULT_VELOCITY)
.drawn(ControlKind::GAUGE);
/// Its genre, as the program writes it; stored with its subgenre, which stays only where it belongs to the genre.
pub static GENRE: Setting<TypedTextKind> =
    Setting::optional(SongWords::GENRE, labels::MSG_GENRE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// Its subgenre, one of its genre's.
pub static SUBGENRE: Setting<TypedTextKind> =
    Setting::optional(SongWords::SUBGENRE, labels::MSG_SUBGENRE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// When an edit made while it plays is heard; at the next bar where it is left out.
pub static LIVE_RESPONSIVENESS: Setting<ChoiceKind<LiveResponsiveness>> = Setting::new(
    SongWords::LIVE_RESPONSIVENESS,
    labels::MSG_LIVE_RESPONSIVENESS_LABEL,
    ChoiceKind::named(LIVE_RESPONSIVENESS_NAMES),
)
.defaulting_to(LiveResponsiveness::NextBar)
.error_text(errors::ERR_BAD_LIVE_RESPONSIVENESS);
/// The track whose instrument plays the notes a page previews; the page chooses where it is left out.
pub static PREVIEW_INSTRUMENT: Setting<CheckedKind<TrackId>> = Setting::optional(
    SongWords::PREVIEW_INSTRUMENT,
    labels::MSG_PREVIEW_INSTRUMENT_LABEL,
    CheckedKind::by(check_preview_instrument),
)
.drawn(ControlKind::Chosen);
/// The choices the song wizard made it with, kept as their data.
pub static WIZARD: Setting<CheckedDataKind> = Setting::optional(
    SongWords::WIZARD,
    labels::MSG_WIZARD_CHOICES_LABEL,
    CheckedDataKind::by(check_wizard),
);

impl HasSettings for Song {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<SongContext<'a>> for Song {
    /// A song of these settings and no draws, tracks or scenes, as a song's settings alone are worked out on.
    fn of(settings: Settings) -> Song {
        Song::from_settings(settings)
    }

    /// The song's settings in the file's order, and their tabs: what describes it, its author, description, genre and
    /// subgenre, and the settings that change the music.
    fn layout() -> ObjectLayout<Song, SongContext<'a>> {
        let timing = vec![TEMPO.id(), TIME_SIGNATURE.id(), GROUPING.id(), GROOVE.id()];
        let notes = vec![SCALE.id(), ENTRY_SIZE.id(), DEFAULT_VELOCITY.id()];
        let performance = vec![LIVE_RESPONSIVENESS.id(), PREVIEW_INSTRUMENT.id()];
        ObjectLayout::filed(vec![
            ObjectSetting::of(&AUTHOR),
            ObjectSetting::of(&DESCRIPTION),
            ObjectSetting::of(&TEMPO).ranged(tempos),
            ObjectSetting::of(&TIME_SIGNATURE).defaulting_by(time_signature_played),
            ObjectSetting::of(&GROUPING).offering(groupings).defaulting_by(usual_grouping),
            ObjectSetting::of(&ENTRY_SIZE).none_labeled(marks::MSG_ONE_STEP_SHOWN),
            ObjectSetting::of(&SCALE)
                .offering(scales)
                .in_name_order()
                .naming(SetSectionWords::SCALES)
                .titled(messages::MSG_SONG_SCALE_TITLE.to_string())
                .none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&GROOVE)
                .offering(grooves)
                .naming(SetSectionWords::GROOVES)
                .titled(messages::MSG_SONG_GROOVE_TITLE.to_string())
                .not_cleared(),
            ObjectSetting::of(&DEFAULT_VELOCITY),
            ObjectSetting::through(&GENRE, |song: &mut Song, genre: Option<String>| {
                song.set_genre(genre.as_deref());
                Ok(())
            })
            .offering(genres)
            .none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::through(&SUBGENRE, |song: &mut Song, subgenre: Option<String>| {
                song.set_subgenre(subgenre.as_deref());
                Ok(())
            })
            .offering(subgenres)
            .none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&LIVE_RESPONSIVENESS),
            ObjectSetting::of(&PREVIEW_INSTRUMENT)
                .offering(tracks)
                .titled(messages::MSG_PREVIEW_INSTRUMENT_TITLE.to_string())
                .none_labeled(labels::MSG_PREVIEW_INSTRUMENT_UNSET),
            ObjectSetting::of(&WIZARD),
            ObjectSetting::of(&MIXERS),
            ObjectSetting::of(&MASTER),
        ])
        .with_tab(SettingsTab {
            top: vec![AUTHOR.id(), DESCRIPTION.id(), GENRE.id(), SUBGENRE.id()],
            ..SettingsTab::new(tabs::SONG_INFO, Vec::new())
        })
        .tab(
            tabs::SONG_SETTINGS,
            vec![
                (labels::MSG_TIMING_HEADING, timing),
                (labels::MSG_NOTES_HEADING, notes),
                (labels::MSG_PERFORMANCE_HEADING, performance),
            ],
        )
    }
}

/// The tempos a page steps the song's between.
fn tempos(_song: &Song, _around: &SongContext<'_>) -> RangeInclusive<i64> {
    MIN_TEMPO..=MAX_TEMPO
}

/// The time signature a song plays where it leaves its own out.
fn time_signature_played(song: &Song, _around: &SongContext<'_>) -> PlainValue {
    song.get(&TIME_SIGNATURE).to_plain()
}

/// Every grouping of the song's time signature.
fn groupings(song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    grouping_choices(song.get(&TIME_SIGNATURE))
}

/// The grouping a song plays where it leaves its own out: its time signature's usual one.
fn usual_grouping(song: &Song, _around: &SongContext<'_>) -> PlainValue {
    Grouping::usual(song.get(&TIME_SIGNATURE)).to_plain()
}

/// The set's scales.
fn scales(_song: &Song, around: &SongContext<'_>) -> Vec<LabeledChoice> {
    scale_choices(around.set)
}

/// Every groove, in its place among the grooves.
fn grooves(_song: &Song, around: &SongContext<'_>) -> Vec<LabeledChoice> {
    song_groove_choices(around.set)
}

fn genres(_song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    plain_choices(GENRES)
}

/// The subgenres of the song's genre; none where it names no genre or one with none.
fn subgenres(song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    let genre = song.own(&GENRE);
    let found = SUBGENRES.iter().find(|(found, _)| Some(*found) == genre.as_deref());
    plain_choices(found.map_or(&[], |(_, subgenres)| subgenres))
}

/// The song's tracks, in Arrange's order.
fn tracks(song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    song.track_choices(|_| true)
}

/// A song's scale: blank, or a scale the set has.
fn check_scale(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let lookup = Lookup {
        blank: Blank::Allowed,
        has: |set, name| set.has_scale(name),
        refusal: errors::ERR_SONG_NO_SUCH_SCALE,
        fill: fill::SCALE,
    };
    lookup.check(value, names)
}

/// A song's groove: a groove the set has.
fn check_groove(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let lookup = Lookup {
        blank: Blank::Refused,
        has: |set, name| set.has_groove(name),
        refusal: errors::ERR_SONG_NO_SUCH_GROOVE,
        fill: fill::NAME,
    };
    lookup.check(value, names)
}

/// A song's preview instrument: blank, or a track the song has.
fn check_preview_instrument(
    value: &Data,
    names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    check_track_id(value, names, Blank::Allowed, errors::ERR_SONG_NO_SUCH_PREVIEW_INSTRUMENT)
}

/// The wizard's choices: blank, or a map of them.
fn check_wizard(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let fits = matches!(value, Data::Null | Data::Map(_));
    refused_unless(fits, errors::ERR_SONG_BAD_WIZARD, || as_value_of(value))
}
