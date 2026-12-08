// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a track.

use llamatron_description::plain::AsPlain;
use llamatron_model::file::data::Data;
use llamatron_model::objects::fluidsynth_tracks::MOST_FLUIDSYNTH_TRACKS;
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::{Track, TrackField};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::fill;
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_strings::{errors, labels, legends, marks, messages, named, shown};

use crate::document::settings::shown_octave;
use crate::fields::field::{Edit, Field, NumberField};
use crate::fields::pickers::{groove_answer, groove_question};
use crate::fields::question::Question;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{SettingsTarget, TrackRef};
use crate::page_core::app::App;
use crate::widgets::controls::from_above::{Above, FromAbove};

pub static SETTINGS: &[SettingSpec<TrackRef>] = &[
    SettingSpec {
        build_with: Some(kind_field),
        ..SettingSpec::new(TrackField::Drum, labels::MSG_KIND_LABEL)
    },
    SettingSpec {
        store_with: Some(store_mute),
        ..SettingSpec::hints(TrackField::Mute)
    },
    SettingSpec {
        build_with: Some(groove_field),
        ..SettingSpec::new(TrackField::Groove, labels::MSG_GROOVE_LABEL)
    },
    SettingSpec {
        build_with: Some(transpose_field),
        ..SettingSpec::hints(TrackField::Transpose)
    },
    SettingSpec {
        build_with: Some(lowest_octave_field),
        ..SettingSpec::hints(TrackField::LowestOctave)
    },
    SettingSpec {
        build_with: Some(highest_octave_field),
        ..SettingSpec::hints(TrackField::HighestOctave)
    },
    SettingSpec {
        build_with: Some(default_velocity_field),
        ..SettingSpec::hints(TrackField::DefaultVelocity)
    },
    SettingSpec {
        build_with: Some(accent_field),
        ..SettingSpec::hints(TrackField::Accent)
    },
    SettingSpec {
        build_with: Some(velocity_field),
        ..SettingSpec::hints(TrackField::Velocity)
    },
];

/// Mute or unmute a track. Unmuting is refused when FluidSynth has no channel for the track.
pub(crate) fn store_mute(app: &mut App, track: &TrackRef, value: Option<Data>) {
    let is_muted = value.as_ref().is_some_and(Data::is_true);
    let song = app.document.song();
    if !is_muted && !song.can_unmute(&track.name) {
        app.refuse(&fluidsynth_full(errors::ERR_FLUIDSYNTH_TRACKS_FULL));
        return;
    }
    track.write(app, TrackField::Mute, value);
}

/// A text about a track that FluidSynth has no channel for.
pub(crate) fn fluidsynth_full(template: &str) -> String {
    named(template, &[(fill::MOST, MOST_FLUIDSYNTH_TRACKS.into())])
}

fn kind_field(app: &App, track: &TrackRef) -> Field {
    let held = track.track_in(app.document.song());
    let kind = held.map_or(TrackKind::Normal, Track::kind);
    Field::fixed(labels::MSG_KIND_LABEL, kind_name(kind))
}

/// What a person sees a kind of track or pattern called.
pub(crate) fn kind_name(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Normal => labels::MSG_NORMAL_KIND,
        TrackKind::Drum => labels::MSG_DRUM_KIND,
        TrackKind::Kit => labels::MSG_KIT_KIND,
    }
}

fn scenes_choose_grooves(song: &Song) -> bool {
    let mut any = false;
    for scene in song.scenes() {
        any = any || scene.groove().is_some();
    }
    any
}

fn groove_text(song: &Song, track: &Track) -> String {
    match track.groove() {
        None if scenes_choose_grooves(song) => marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN.to_string(),
        None => {
            let song_groove = song.groove();
            let from_song = FromAbove {
                value: &song_groove,
                above: Above::Song,
            };
            from_song.shown()
        }
        Some(GrooveChoice::Without) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(GrooveChoice::Named(name)) => name,
    }
}

fn track_groove_question(app: &App, track: &TrackRef) -> Question {
    let value = track.stored_value(&app.document, TrackField::Groove);
    let current = value.filter(|value| !value.is_null());
    groove_question(
        app,
        messages::MSG_TRACK_GROOVE_TITLE,
        marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN,
        current.as_ref(),
    )
}

fn change_groove(app: &mut App, track: &TrackRef, change: &Edit) {
    if let Edit::Choice(chosen) = change {
        track.write(app, TrackField::Groove, groove_answer(chosen));
    }
}

fn groove_field(app: &App, track: &TrackRef) -> Field {
    let song = app.document.song();
    let held = track.track_in(song);
    let shown = held.map(|held| groove_text(song, held));
    let reset_label = if scenes_choose_grooves(song) {
        legends::MSG_FROM_SCENE_OR_SONG_WHAT
    } else {
        legends::MSG_FROM_SONG_WHAT
    };
    let asking = track.clone();
    let changing = track.clone();
    Field::stepped_picker(labels::MSG_GROOVE_LABEL, &shown.unwrap_or_default())
        .with_clear(reset_label)
        .with_stepped_question(move |app| track_groove_question(app, &asking))
        .on_change(move |app, change| change_groove(app, &changing, change))
}

fn transpose_field(app: &App, track: &TrackRef) -> Field {
    let Some(facts) = facts_of(app, track, TrackField::Transpose) else {
        return Field::fixed("", "");
    };
    let held = track.track_in(app.document.song());
    if held.is_some_and(Track::is_drum) {
        return Field::fixed(facts.label, marks::MSG_DRUM_TRACK_SHOWN);
    }
    let none = whole_of(facts.default.as_ref()).unwrap_or_default();
    let number = held.and_then(Track::own_transpose).unwrap_or(none);
    let shown = if number == none {
        none.to_string()
    } else {
        format!("{number:+}")
    };
    let made = NumberField {
        label: facts.label,
        number: Some(number),
        lowest: facts.range.map(|(lowest, _)| lowest),
        highest: facts.range.map(|(_, highest)| highest),
        shown: Some(shown),
        ..NumberField::default()
    };
    Field::number(made).with_clear(&none.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OctaveSide {
    Lowest,
    Highest,
}

impl OctaveSide {
    pub(crate) fn setting(self) -> TrackField {
        match self {
            OctaveSide::Lowest => TrackField::LowestOctave,
            OctaveSide::Highest => TrackField::HighestOctave,
        }
    }

    /// The octave the side takes where the track names none: the lowest or the highest of the octaves' range.
    fn default(self, (lowest, highest): (i64, i64)) -> i64 {
        match self {
            OctaveSide::Lowest => lowest,
            OctaveSide::Highest => highest,
        }
    }

    fn of(self, (lowest, highest): (i64, i64)) -> i64 {
        match self {
            OctaveSide::Lowest => lowest,
            OctaveSide::Highest => highest,
        }
    }

    /// The octaves the side may take, held on the far side by the other side's octave.
    fn range(self, (lowest, highest): (i64, i64), bounds: (i64, i64)) -> (i64, i64) {
        match self {
            OctaveSide::Lowest => (bounds.0, highest),
            OctaveSide::Highest => (lowest, bounds.1),
        }
    }
}

fn octave_limits(track: Option<&Track>, bounds: (i64, i64)) -> (i64, i64) {
    let value = |side: OctaveSide| {
        let value = track.map(|track| side.setting().value().own(track));
        value
            .and_then(|value| i64::from_plain(&value))
            .unwrap_or(side.default(bounds))
    };
    (value(OctaveSide::Lowest), value(OctaveSide::Highest))
}

fn change_octave(app: &mut App, track: &TrackRef, side: OctaveSide, change: &Edit) {
    let Edit::Number(shown) = change else {
        return;
    };
    let Some(bounds) = facts_of(app, track, side.setting()).and_then(|facts| facts.range) else {
        return;
    };
    let octave = shown - shown_octave(app.document.setlist(), 0);
    let value = (octave != side.default(bounds)).then_some(Data::whole(octave));
    track.write(app, side.setting(), value);
}

fn octave_field(app: &App, track: &TrackRef, side: OctaveSide) -> Field {
    let Some(facts) = facts_of(app, track, side.setting()) else {
        return Field::fixed("", "");
    };
    let bounds = facts.range.unwrap_or_default();
    let setlist = app.document.setlist();
    let limits = octave_limits(track.track_in(app.document.song()), bounds);
    let shown = |octave| shown_octave(setlist, octave);
    let (lowest, highest) = side.range(limits, bounds);
    let default = shown(side.default(bounds));
    let made = NumberField {
        label: facts.label,
        number: Some(shown(side.of(limits))),
        lowest: Some(shown(lowest)),
        highest: Some(shown(highest)),
        start: default,
        shown: None,
        ..NumberField::default()
    };
    let track = track.clone();
    Field::number(made)
        .with_clear(&default.to_string())
        .on_change(move |app, change| change_octave(app, &track, side, change))
}

fn lowest_octave_field(app: &App, track: &TrackRef) -> Field {
    octave_field(app, track, OctaveSide::Lowest)
}

fn highest_octave_field(app: &App, track: &TrackRef) -> Field {
    octave_field(app, track, OctaveSide::Highest)
}

fn default_velocity_field(app: &App, track: &TrackRef) -> Field {
    let song = app.document.song();
    let (Some(held), Some(facts)) = (
        track.track_in(song),
        facts_of(app, track, TrackField::DefaultVelocity),
    ) else {
        return Field::fixed("", "");
    };
    let velocity = song.default_velocity_of(held);
    let velocity_shown = if held.default_velocity().is_some() {
        None
    } else {
        let instrument_velocity = velocity.to_string();
        let from_instrument = FromAbove {
            value: &instrument_velocity,
            above: Above::Instrument,
        };
        Some(from_instrument.shown())
    };
    let clear_text = legends::MSG_FROM_INSTRUMENT_WHAT.to_string();
    let made = NumberField {
        label: facts.label,
        number: Some(velocity),
        lowest: facts.range.map(|(lowest, _)| lowest),
        highest: facts.range.map(|(_, highest)| highest),
        start: velocity,
        shown: velocity_shown,
        ..NumberField::default()
    };
    Field::number(made).with_clear(&clear_text)
}

fn accent_text(accent: i64) -> String {
    named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())])
}

fn accent_field(app: &App, track: &TrackRef) -> Field {
    let song = app.document.song();
    let (Some(held), Some(facts)) = (
        track.track_in(song),
        facts_of(app, track, TrackField::Accent),
    ) else {
        return Field::fixed("", "");
    };
    let accent = song.accent_of(held);
    let made = NumberField {
        label: facts.label,
        number: Some(accent),
        lowest: facts.range.map(|(lowest, _)| lowest),
        highest: facts.range.map(|(_, highest)| highest),
        shown: Some(accent_text(accent)),
        ..NumberField::default()
    };
    let unaccented = whole_of(facts.default.as_ref()).unwrap_or_default();
    Field::number(made).with_clear(&accent_text(unaccented))
}

fn velocity_field(app: &App, track: &TrackRef) -> Field {
    let Some(facts) = facts_of(app, track, TrackField::Velocity) else {
        return Field::fixed("", "");
    };
    let value = track.stored_value(&app.document, TrackField::Velocity);
    let percent = value
        .as_ref()
        .and_then(Data::as_i64)
        .unwrap_or(UNCHANGED_PERCENT);
    let made = NumberField {
        label: facts.label,
        number: Some(percent),
        lowest: facts.range.map(|(lowest, _)| lowest),
        highest: facts.range.map(|(_, highest)| highest),
        start: UNCHANGED_PERCENT,
        shown: Some(shown::percent(percent)),
        ..NumberField::default()
    };
    Field::number(made).with_clear(&shown::percent(UNCHANGED_PERCENT))
}

/// What the track's own row says of a field where the track stands; None where the song holds no such track.
fn facts_of(app: &App, track: &TrackRef, field: TrackField) -> Option<RowFacts> {
    track.row_facts(&app.document, field)
}

/// A plain value's whole number; None for a value that is not one.
fn whole_of(value: Option<&llamatron_description::plain::Plain>) -> Option<i64> {
    match value? {
        llamatron_description::plain::Plain::Whole(whole) => Some(*whole),
        _ => None,
    }
}
