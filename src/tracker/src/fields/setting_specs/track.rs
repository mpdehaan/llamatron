// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a track.

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::fluidsynth_tracks::MOST_FLUIDSYNTH_TRACKS;
use llamatron_model::objects::track;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE, TRACK_TYPE_NAMES};
use llamatron_strings::errors;
use llamatron_strings::utils::pairs::lookup;

use crate::fields::field::Field;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{SettingsTarget, TrackRef};
use crate::prelude::*;

pub(crate) static SETTINGS: &[SettingSpec<TrackRef>] = &[
    SettingSpec { build_with: Some(kind_field), ..SettingSpec::hints(TRACK_TYPE.id()) },
    SettingSpec { store_with: Some(store_mute), ..SettingSpec::hints(track::MUTE.id()) },
];

/// Mute or unmute a track. Unmuting is refused when FluidSynth has no channel for the track.
pub(crate) fn store_mute(app: &mut App, track: &TrackRef, value: Option<Data>) {
    let is_muted = value.as_ref().is_some_and(Data::is_true);
    let song = app.session.document.song();
    if !is_muted && !song.can_unmute(&track.name) {
        app.refuse(&fluidsynth_full(errors::ERR_FLUIDSYNTH_TRACKS_FULL));
        return;
    }
    track.write(app, track::MUTE.id(), value);
}

/// A text about a track that FluidSynth has no channel for.
pub(crate) fn fluidsynth_full(template: &str) -> String {
    named(template, &[(fill::MOST, MOST_FLUIDSYNTH_TRACKS.into())])
}

fn kind_field(app: &App, track: &TrackRef) -> Field {
    let kind = app.session.document.song().track_type(&track.name);
    Field::fixed(labels::MSG_KIND_LABEL, kind_name(kind))
}

/// What a person sees a kind of track or pattern called.
pub(crate) fn kind_name(kind: TrackType) -> &'static str {
    lookup(TRACK_TYPE_NAMES, &kind.word()).copied().unwrap_or_default()
}
