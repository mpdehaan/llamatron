// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a track's settings are shown: the instrument it plays, its kind, which never changes, Mute, its groove, its
//! transpose, the ends of its octaves in the set's octave labels, and its default velocity, accent and velocity.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::song::{Song, Track};
use llamatron_model::schema::tables::defaults::DEFAULT_TRACK_ACCENT;
use llamatron_model::schema::tables::file_format::{
    SceneSetting, Section, SongSetting, TrackSetting,
};
use llamatron_model::schema::tables::limits::{
    MAX_OCTAVE, MAX_TRANSPOSE, MAX_VELOCITY_PERCENT, MIN_OCTAVE, MIN_VELOCITY_PERCENT,
};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::fields::field::{Field, NumberField};
use crate::fields::handlers::Change;
use crate::fields::owner::{Owner, TrackRef};
use crate::fields::pickers::{groove_answer, groove_asked};
use crate::fields::presentation::Presentation;
use crate::fields::question::Question;
use crate::settings::shown_octave;
use crate::ui::app::App;
use crate::widgets::controls::from_above::{Above, FromAbove};

/// The most a track's accent adds to a velocity.
const MOST_TRACK_ACCENT: i64 = 127;

/// A track that does not transpose, which is left out of the file.
const NO_TRANSPOSE: i64 = 0;

pub static SETTINGS: &[Presentation<TrackRef>] = &[
    Presentation {
        absent: Some(no_instrument),
        offered: Some(instruments_of_the_tracks_role),
        ..Presentation::of(TrackSetting::INSTRUMENT, labels::MSG_INSTRUMENT_LABEL)
    },
    Presentation {
        made: Some(kind_field),
        ..Presentation::of(TrackSetting::DRUM, labels::MSG_KIND_LABEL)
    },
    Presentation {
        left_out: Some(Plain::Flag(false)),
        ..Presentation::of(TrackSetting::MUTE, labels::MSG_MUTE_LABEL)
    },
    Presentation {
        made: Some(groove_field),
        ..Presentation::of(TrackSetting::GROOVE, labels::MSG_GROOVE_LABEL)
    },
    Presentation {
        left_out: Some(Plain::Whole(NO_TRANSPOSE)),
        made: Some(transpose_field),
        ..Presentation::of(TrackSetting::TRANSPOSE, labels::MSG_TRANSPOSE_LABEL)
    },
    Presentation {
        made: Some(lowest_octave_field),
        ..Presentation::of(TrackSetting::LOWEST_OCTAVE, labels::MSG_LOWEST_OCTAVE_LABEL)
    },
    Presentation {
        made: Some(highest_octave_field),
        ..Presentation::of(
            TrackSetting::HIGHEST_OCTAVE,
            labels::MSG_HIGHEST_OCTAVE_LABEL,
        )
    },
    Presentation {
        made: Some(default_velocity_field),
        ..Presentation::of(
            TrackSetting::DEFAULT_VELOCITY,
            labels::MSG_DEFAULT_VELOCITY_LABEL,
        )
    },
    Presentation {
        made: Some(accent_field),
        ..Presentation::of(TrackSetting::ACCENT, labels::MSG_ACCENT_LABEL)
    },
    Presentation {
        made: Some(velocity_field),
        ..Presentation::of(TrackSetting::VELOCITY, labels::MSG_VELOCITY_PERCENT_LABEL)
    },
];

/// What the Instrument shows for a track that plays none.
fn no_instrument(_app: &App, _track: &TrackRef) -> Option<String> {
    Some(marks::MSG_NONE_SHOWN.to_string())
}

/// Whether a track is a drum track, which it is from when it is made.
fn is_drum(track: Option<&Track>) -> bool {
    let written = track.and_then(|track| track.get_written(TrackSetting::DRUM));
    matches!(written, Some(Data::Bool(true)))
}

/// The role of the instruments a track can play: drum instruments for a drum track, the others for the rest.
fn instrument_role(track: Option<&Track>) -> &'static str {
    if track.is_some_and(Track::is_drum) {
        file_format::InstrumentRole::PERCUSSION
    } else {
        file_format::InstrumentRole::NORMAL
    }
}

/// The set's instruments a track can play, those of its role, in the set's order.
fn instruments_of_the_tracks_role(app: &App, track: &TrackRef) -> Vec<String> {
    let role = instrument_role(track.track_in(app.document.song()));
    let setlist = app.document.get_setlist();
    let mut names = Vec::new();
    for (name, item) in setlist.items(Section::INSTRUMENTS) {
        let Item::Instrument(instrument) = item else {
            continue;
        };
        let written = instrument.get_written(file_format::InstrumentSetting::ROLE);
        let held = written.and_then(Data::as_str);
        if held.unwrap_or(file_format::InstrumentRole::NORMAL) == role {
            names.push(name.clone());
        }
    }
    names
}

/// The track's Kind, a drum track or a melodic one, which nothing changes.
fn kind_field(app: &App, track: &TrackRef) -> Field {
    let kind = if is_drum(track.track_in(app.document.song())) {
        labels::MSG_DRUM_TRACK_KIND
    } else {
        labels::MSG_MELODIC_TRACK_KIND
    };
    Field::custom(labels::MSG_KIND_LABEL, kind)
}

/// Whether any scene of a song chooses a groove of its own, which a track with none then plays in that scene.
fn scenes_choose_grooves(song: &Song) -> bool {
    let mut any = false;
    for scene in song.scenes() {
        let written = scene.get_written(SceneSetting::GROOVE);
        any = any || written.is_some_and(|value| !value.is_null());
    }
    any
}

/// The groove a track's field shows: its own, off, or the scene's or the song's where it has none.
fn groove_shown(song: &Song, track: &Track) -> String {
    match track.get_written(TrackSetting::GROOVE) {
        None | Some(Data::Null) if scenes_choose_grooves(song) => {
            marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN.to_string()
        }
        None | Some(Data::Null) => {
            let written = song.get_written(SongSetting::GROOVE);
            let song_groove = written.and_then(Data::as_str);
            let from_song = FromAbove {
                value: song_groove.unwrap_or(file_format::MatrixSource::NONE),
                above: Above::Song,
            };
            from_song.shown()
        }
        Some(Data::Bool(false)) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(value) => value.as_str().unwrap_or("").to_string(),
    }
}

/// ENTER on the Groove: a picker of the grooves, the scene's or the song's first and off after it.
fn track_groove_asked(app: &App, track: &TrackRef) -> Question {
    let written = track.written(&app.document, TrackSetting::GROOVE);
    let current = written.filter(|value| !value.is_null());
    groove_asked(
        app,
        messages::MSG_TRACK_GROOVE_TITLE,
        marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN,
        current,
    )
}

/// The Groove chosen in its picker or stepped through it: from above, off, then the set's grooves.
fn change_groove(app: &mut App, track: &TrackRef, change: &Change) {
    if let Change::Chosen(chosen) = change {
        track.write(app, TrackSetting::GROOVE, groove_answer(chosen));
    }
}

/// The track's Groove: the scene's or the song's, off, or a groove by name, chosen in a picker that `[` and `]` step
/// through.
fn groove_field(app: &App, track: &TrackRef) -> Field {
    let song = app.document.song();
    let held = track.track_in(song);
    let shown = held.map(|held| groove_shown(song, held));
    let given_back = if scenes_choose_grooves(song) {
        legends::MSG_FROM_SCENE_OR_SONG_WHAT
    } else {
        legends::MSG_FROM_SONG_WHAT
    };
    let asking = track.clone();
    let changing = track.clone();
    Field::custom(labels::MSG_GROOVE_LABEL, &shown.unwrap_or_default())
        .with_adjust()
        .with_enter(legends::What::CHOOSE)
        .with_clear(given_back)
        .asks_and_steps(move |app| track_groove_asked(app, &asking))
        .on_change(move |app, change| change_groove(app, &changing, change))
}

/// A track's Transpose: half steps up or down, shown with their sign; a drum track's notes are drums and do not move.
fn transpose_field(app: &App, track: &TrackRef) -> Field {
    let held = track.track_in(app.document.song());
    if is_drum(held) {
        return Field::custom(labels::MSG_TRANSPOSE_LABEL, marks::MSG_DRUM_TRACK_SHOWN);
    }
    let written = held.and_then(|held| held.get_written(TrackSetting::TRANSPOSE));
    let number = written.and_then(Data::as_i64).unwrap_or(NO_TRANSPOSE);
    let shown = if number == NO_TRANSPOSE {
        NO_TRANSPOSE.to_string()
    } else {
        format!("{number:+}")
    };
    let made = NumberField {
        label: labels::MSG_TRANSPOSE_LABEL,
        number: Some(number),
        lowest: Some(-MAX_TRANSPOSE),
        highest: Some(MAX_TRANSPOSE),
        shown: Some(shown),
        ..NumberField::default()
    };
    Field::number(made).with_clear(&NO_TRANSPOSE.to_string())
}

/// The lowest or the highest end of a track's octaves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OctaveSide {
    Lowest,
    Highest,
}

impl OctaveSide {
    /// The setting the end is written to.
    pub(crate) fn setting(self) -> &'static str {
        match self {
            OctaveSide::Lowest => TrackSetting::LOWEST_OCTAVE,
            OctaveSide::Highest => TrackSetting::HIGHEST_OCTAVE,
        }
    }

    fn label(self) -> &'static str {
        match self {
            OctaveSide::Lowest => labels::MSG_LOWEST_OCTAVE_LABEL,
            OctaveSide::Highest => labels::MSG_HIGHEST_OCTAVE_LABEL,
        }
    }

    /// The end of the octaves the end stands at unless set, which is left out of the file.
    fn default(self) -> i64 {
        match self {
            OctaveSide::Lowest => MIN_OCTAVE,
            OctaveSide::Highest => MAX_OCTAVE,
        }
    }

    /// The end as it stands, of the track's two ends.
    fn of(self, (lowest, highest): (i64, i64)) -> i64 {
        match self {
            OctaveSide::Lowest => lowest,
            OctaveSide::Highest => highest,
        }
    }

    /// The octaves the end may take, given both ends: from the end of the octaves it stands at to the other end.
    fn range(self, (lowest, highest): (i64, i64)) -> (i64, i64) {
        match self {
            OctaveSide::Lowest => (MIN_OCTAVE, highest),
            OctaveSide::Highest => (lowest, MAX_OCTAVE),
        }
    }
}

/// The track's lowest and highest octaves, each the end of the octaves where none is written.
fn octave_ends(track: Option<&Track>) -> (i64, i64) {
    let written = |end: OctaveSide| {
        let value = track.and_then(|track| track.get_written(end.setting()));
        value.and_then(Data::as_i64).unwrap_or(end.default())
    };
    (written(OctaveSide::Lowest), written(OctaveSide::Highest))
}

/// An end of the track's octaves typed or stepped, as the set's octave labels show it, written unless it is the end of
/// the octaves it stands at.
fn change_octave(app: &mut App, track: &TrackRef, side: OctaveSide, change: &Change) {
    let Change::Number(shown) = change else {
        return;
    };
    let octave = shown - shown_octave(app.document.get_setlist(), 0);
    let value = (octave != side.default()).then_some(Data::whole(octave));
    track.write(app, side.setting(), value);
}

/// An end of the track's octaves as a number in the set's octave labels, stepped and typed within its range there, and
/// Bksp giving back the end of the octaves it stands at.
fn octave_field(app: &App, track: &TrackRef, side: OctaveSide) -> Field {
    let setlist = app.document.get_setlist();
    let ends = octave_ends(track.track_in(app.document.song()));
    let shown = |octave| shown_octave(setlist, octave);
    let (lowest, highest) = side.range(ends);
    let default = shown(side.default());
    let made = NumberField {
        label: side.label(),
        number: Some(shown(side.of(ends))),
        lowest: Some(shown(lowest)),
        highest: Some(shown(highest)),
        start: default,
        shown: None,
        ..NumberField::default()
    };
    let track = track.clone();
    Field::number(made)
        .with_enter(legends::What::EDIT)
        .with_clear(&default.to_string())
        .on_change(move |app, change| change_octave(app, &track, side, change))
}

fn lowest_octave_field(app: &App, track: &TrackRef) -> Field {
    octave_field(app, track, OctaveSide::Lowest)
}

fn highest_octave_field(app: &App, track: &TrackRef) -> Field {
    octave_field(app, track, OctaveSide::Highest)
}

/// A track's Default velocity: its own, or its instrument's where it sets none, shown as from the instrument, which
/// Bksp gives back; a track with no instrument falls back to the highest velocity.
fn default_velocity_field(app: &App, track: &TrackRef) -> Field {
    let song = app.document.song();
    let setlist = app.document.get_setlist();
    let Some(held) = track.track_in(song) else {
        return Field::custom(labels::MSG_DEFAULT_VELOCITY_LABEL, "");
    };
    let velocity_above = song.default_velocity_of(held, setlist);
    let has_instrument = song.instrument_of(held, setlist).is_some();
    let velocity_shown = if held.get_default_velocity().is_some() {
        None
    } else if has_instrument {
        let instrument_velocity = velocity_above.to_string();
        let from_instrument = FromAbove {
            value: &instrument_velocity,
            above: Above::Instrument,
        };
        Some(from_instrument.shown())
    } else {
        Some(velocity_above.to_string())
    };
    let velocity_cleared = if has_instrument {
        legends::MSG_FROM_INSTRUMENT_WHAT.to_string()
    } else {
        MAX_VELOCITY.to_string()
    };
    let made = NumberField {
        label: labels::MSG_DEFAULT_VELOCITY_LABEL,
        number: Some(velocity_above),
        lowest: Some(MIN_VELOCITY),
        highest: Some(MAX_VELOCITY),
        start: velocity_above,
        shown: velocity_shown,
        ..NumberField::default()
    };
    Field::number(made).with_clear(&velocity_cleared)
}

/// An accent as its field shows it.
fn accent_shown(accent: i64) -> String {
    named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())])
}

/// The track's Accent, how much louder an accented note plays.
fn accent_field(app: &App, track: &TrackRef) -> Field {
    let song = app.document.song();
    let Some(held) = track.track_in(song) else {
        return Field::custom(labels::MSG_ACCENT_LABEL, "");
    };
    let accent = song.accent_of(held, app.document.get_setlist());
    let made = NumberField {
        label: labels::MSG_ACCENT_LABEL,
        number: Some(accent),
        lowest: Some(0),
        highest: Some(MOST_TRACK_ACCENT),
        shown: Some(accent_shown(accent)),
        ..NumberField::default()
    };
    Field::number(made).with_clear(&accent_shown(DEFAULT_TRACK_ACCENT))
}

/// A percent as its field shows it.
fn percent_shown(percent: i64) -> String {
    named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

/// The track's Velocity, a percent its notes' velocities are scaled by.
fn velocity_field(app: &App, track: &TrackRef) -> Field {
    let written = track.written(&app.document, TrackSetting::VELOCITY);
    let percent = written.and_then(Data::as_i64).unwrap_or(UNCHANGED_PERCENT);
    let made = NumberField {
        label: labels::MSG_VELOCITY_PERCENT_LABEL,
        number: Some(percent),
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: UNCHANGED_PERCENT,
        shown: Some(percent_shown(percent)),
        ..NumberField::default()
    };
    Field::number(made).with_clear(&percent_shown(UNCHANGED_PERCENT))
}
