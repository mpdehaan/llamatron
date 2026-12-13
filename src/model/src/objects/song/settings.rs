// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's settings, each declared once, and where they stand: in the file's order, and on the song page's Song
//! tab, with the choices its set and its own tracks offer. Its time signature and entry size are a pattern's settings,
//! written under the same words; its wizard's choices and its mixers are kept as their data.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages};
pub use llamatron_synthesis::song_mixers::{MASTER, MIXERS};

use super::Song;
use crate::file::constants::file_format::{
    GrooveWords, SongWords, STEP_SIZE_CHOICES, TIME_SIGNATURE_CHOICES,
};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::choices::live_responsiveness::{LiveResponsiveness, LIVE_RESPONSIVENESS_NAMES};
use crate::objects::choices::visualizer::{Visualizer, VISUALIZER_NAMES};
use crate::objects::naming::name_order;
pub use crate::objects::pattern_settings::{ENTRY_SIZE, TIME_SIGNATURE};
use crate::objects::row_choices::{groove_choices, plain_choices, scale_choices};
use crate::objects::setlist::Setlist;
use crate::schema::tables::genres::{GENRES, SUBGENRES};
use crate::schema::validation::{
    as_value_of, check_number, refused_unless, Blank, KnownNames, Lookup,
};

/// The slowest a song plays, in beats a minute.
pub const MIN_TEMPO: i64 = 20;
/// The fastest a song plays, in beats a minute.
pub const MAX_TEMPO: i64 = 999;
/// The tempo a song plays at where it names none, in beats a minute.
pub const DEFAULT_TEMPO: i64 = 120;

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
/// The visualizer Arrange shows for it; the set's where it is left out.
pub static VISUALIZER: Setting<ChoiceKind<Visualizer>> = Setting::optional(
    SongWords::VISUALIZER,
    labels::MSG_VISUALIZER_LABEL,
    ChoiceKind::named(VISUALIZER_NAMES),
);
/// The track whose instrument plays the notes a page previews; the page chooses where it is left out.
pub static PREVIEW_INSTRUMENT: Setting<CheckedKind<String>> = Setting::optional(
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
        Song { settings, draws: None, tracks: None, scenes: None }
    }

    /// The song's settings in the file's order, and its page's Song tab: the settings that change the music apart from
    /// those that describe it.
    fn layout() -> ObjectLayout<Song, SongContext<'a>> {
        let musical = vec![
            TEMPO.id(),
            TIME_SIGNATURE.id(),
            ENTRY_SIZE.id(),
            SCALE.id(),
            GROOVE.id(),
            LIVE_RESPONSIVENESS.id(),
            PREVIEW_INSTRUMENT.id(),
            VISUALIZER.id(),
        ];
        ObjectLayout::filed(vec![
            ObjectSetting::of(&TEMPO).ranged(tempos),
            ObjectSetting::of(&TIME_SIGNATURE).offering(time_signatures),
            ObjectSetting::of(&ENTRY_SIZE)
                .offering(entry_sizes)
                .none_labeled(marks::MSG_ONE_STEP_SHOWN),
            ObjectSetting::of(&SCALE)
                .offering(scales)
                .titled(messages::MSG_SONG_SCALE_TITLE.to_string())
                .none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&GROOVE)
                .offering(grooves)
                .titled(messages::MSG_SONG_GROOVE_TITLE.to_string())
                .not_cleared(),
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
            ObjectSetting::of(&VISUALIZER).none_labeled(labels::MSG_SETS_VISUALIZER_CHOICE),
            ObjectSetting::of(&PREVIEW_INSTRUMENT)
                .offering(tracks)
                .titled(messages::MSG_PREVIEW_INSTRUMENT_TITLE.to_string())
                .none_labeled(labels::MSG_PREVIEW_INSTRUMENT_UNSET),
            ObjectSetting::of(&WIZARD),
            ObjectSetting::of(&MIXERS),
            ObjectSetting::of(&MASTER),
        ])
        .tab(labels::MSG_SONG_TAB, vec![(None, musical), (None, vec![GENRE.id(), SUBGENRE.id()])])
    }
}

/// The tempos a page steps the song's between.
fn tempos(_song: &Song, _around: &SongContext<'_>) -> RangeInclusive<i64> {
    MIN_TEMPO..=MAX_TEMPO
}

fn time_signatures(_song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    plain_choices(TIME_SIGNATURE_CHOICES)
}

fn entry_sizes(_song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    plain_choices(STEP_SIZE_CHOICES)
}

/// The set's scales, in name order.
fn scales(_song: &Song, around: &SongContext<'_>) -> Vec<LabeledChoice> {
    in_name_order(scale_choices(around.set))
}

/// Every groove, in name order.
fn grooves(_song: &Song, around: &SongContext<'_>) -> Vec<LabeledChoice> {
    in_name_order(groove_choices(around.set))
}

/// Choices sorted by their names, as a picker lists them.
fn in_name_order(mut choices: Vec<LabeledChoice>) -> Vec<LabeledChoice> {
    choices.sort_by_key(|choice| name_order(&choice.label));
    choices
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

/// The song's tracks, in name order.
fn tracks(song: &Song, _around: &SongContext<'_>) -> Vec<LabeledChoice> {
    in_name_order(plain_choices(&song.track_names()))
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
    let lookup = Lookup {
        blank: Blank::Allowed,
        has: |song, name| song.has_track(name),
        refusal: errors::ERR_SONG_NO_SUCH_PREVIEW_INSTRUMENT,
        fill: fill::NAME,
    };
    lookup.check(value, names)
}

/// The wizard's choices: blank, or a map of them.
fn check_wizard(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let fits = matches!(value, Data::Null | Data::Map(_));
    refused_unless(fits, errors::ERR_SONG_BAD_WIZARD, || as_value_of(value))
}
