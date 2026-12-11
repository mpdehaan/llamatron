// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's settings, each declared once, and where they stand: in the file's order, and on the song page's Song
//! tab, with the choices its set and its own tracks offer. Its time signature and entry size are a pattern's settings,
//! written under the same words; its wizard's choices and its mixers are kept as their data.

use std::ops::RangeInclusive;

use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks};

use super::Song;
use crate::file::constants::file_format::{
    SongWords, STEP_SIZE_CHOICES, TIME_SIGNATURE_CHOICES, VISUALIZER_NAMES,
};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::choices::live_responsiveness::{LiveResponsiveness, LIVE_RESPONSIVENESS_NAMES};
pub use crate::objects::pattern_settings::{ENTRY_SIZE, TIME_SIGNATURE};
use crate::objects::row_choices::{
    groove_choices, plain_choices, scale_choices, visualizer_choices,
};
use crate::objects::setlist::Setlist;
use crate::schema::tables::defaults::{DEFAULT_GROOVE, DEFAULT_TEMPO};
use crate::schema::tables::genres::{GENRES, SUBGENRES};
use crate::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use crate::schema::tables::settings::Check;

/// Where a song stands: its set.
pub struct SongContext<'a> {
    pub set: &'a Setlist,
}

/// Its beats a minute, any number a file writes; a page steps it between the tempos it offers.
pub static TEMPO: SettingDeclaration<CheckedKind<Rational>> = SettingDeclaration::new(
    SongWords::TEMPO,
    labels::MSG_TEMPO_LABEL,
    CheckedKind::by(Check::Number),
)
.defaulting_to(|| Rational::whole(DEFAULT_TEMPO.into()))
.drawn(ControlKind::Stepped)
.shown_as(Format::filled(marks::MSG_TEMPO_SHOWN, fill::TEMPO));
/// The scale it plays in; none where it is left out.
pub static SCALE: SettingDeclaration<CheckedKind<String>> = SettingDeclaration::optional(
    SongWords::SCALE,
    labels::MSG_SCALE_LABEL,
    CheckedKind::by(Check::SongScaleName),
)
.drawn(ControlKind::Chosen);
/// The groove it plays with; no groove where it is left out.
pub static GROOVE: SettingDeclaration<CheckedKind<String>> = SettingDeclaration::new(
    SongWords::GROOVE,
    labels::MSG_GROOVE_LABEL,
    CheckedKind::by(Check::SongGrooveName),
)
.defaulting_to(|| DEFAULT_GROOVE.to_string())
.drawn(ControlKind::Chosen);
/// Its genre, as the program writes it; stored with its subgenre, which stays only where it belongs to the genre.
pub static GENRE: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SongWords::GENRE, labels::MSG_GENRE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// Its subgenre, one of its genre's.
pub static SUBGENRE: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SongWords::SUBGENRE, labels::MSG_SUBGENRE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// When an edit made while it plays is heard; at the next bar where it is left out.
pub static LIVE_RESPONSIVENESS: SettingDeclaration<ChoiceKind<LiveResponsiveness>> =
    SettingDeclaration::new(
        SongWords::LIVE_RESPONSIVENESS,
        labels::MSG_LIVE_RESPONSIVENESS_LABEL,
        ChoiceKind::named(LIVE_RESPONSIVENESS_NAMES),
    )
    .defaulting_to(LiveResponsiveness::NextBar)
    .refused_with(errors::ERR_BAD_LIVE_RESPONSIVENESS);
/// The visualizer Arrange shows for it; the set's where it is left out.
pub static VISUALIZER: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    SongWords::VISUALIZER,
    labels::MSG_VISUALIZER_LABEL,
    WordListKind::as_written(VISUALIZER_NAMES),
);
/// The track whose instrument plays the notes a page previews; the page chooses where it is left out.
pub static PREVIEW_INSTRUMENT: SettingDeclaration<CheckedKind<String>> =
    SettingDeclaration::optional(
        SongWords::PREVIEW_INSTRUMENT,
        labels::MSG_PREVIEW_INSTRUMENT_LABEL,
        CheckedKind::by(Check::PreviewInstrument),
    )
    .drawn(ControlKind::Chosen);
/// The choices the song wizard made it with, kept as their data.
pub static WIZARD: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    SongWords::WIZARD,
    labels::MSG_WIZARD_CHOICES_LABEL,
    CheckedDataKind::by(Check::WizardChoices),
);
/// Its submixers, kept as their data.
pub static MIXERS: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    SongWords::MIXERS,
    labels::MSG_MIXERS_LABEL,
    CheckedDataKind::by(Check::Mixers),
);
/// Its master mixer, kept as its data.
pub static MASTER: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    SongWords::MASTER,
    labels::MSG_MASTER_LABEL,
    CheckedDataKind::by(Check::Mixer),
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
            ObjectSetting::of(&ENTRY_SIZE).offering(entry_sizes),
            ObjectSetting::of(&SCALE).offering(scales),
            ObjectSetting::of(&GROOVE).offering(grooves),
            ObjectSetting::through(&GENRE, |song: &mut Song, genre: Option<String>| {
                song.set_genre(genre.as_deref());
                Ok(())
            })
            .offering(genres),
            ObjectSetting::through(&SUBGENRE, |song: &mut Song, subgenre: Option<String>| {
                song.set_subgenre(subgenre.as_deref());
                Ok(())
            })
            .offering(subgenres),
            ObjectSetting::of(&LIVE_RESPONSIVENESS),
            ObjectSetting::of(&VISUALIZER).offering(visualizers),
            ObjectSetting::of(&PREVIEW_INSTRUMENT).offering(tracks),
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

fn time_signatures(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    plain_choices(TIME_SIGNATURE_CHOICES)
}

fn entry_sizes(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    plain_choices(STEP_SIZE_CHOICES)
}

fn scales(_song: &Song, around: &SongContext<'_>) -> Vec<ShownChoice> {
    scale_choices(around.set)
}

fn grooves(_song: &Song, around: &SongContext<'_>) -> Vec<ShownChoice> {
    groove_choices(around.set)
}

fn genres(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    plain_choices(GENRES)
}

/// The subgenres of the song's genre; none where it names no genre or one with none.
fn subgenres(song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    let genre = song.own(&GENRE);
    let found = SUBGENRES.iter().find(|(found, _)| Some(*found) == genre.as_deref());
    plain_choices(found.map_or(&[], |(_, subgenres)| subgenres))
}

fn visualizers(_song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    visualizer_choices()
}

/// The song's tracks, in the file's order.
fn tracks(song: &Song, _around: &SongContext<'_>) -> Vec<ShownChoice> {
    plain_choices(&song.track_names())
}
