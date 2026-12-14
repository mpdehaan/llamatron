// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What moves at the screen's rate: each light's state and the clock, asked for once a frame while anything plays or
//! blinks, read from what the session plays.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::track::{MUTE, SOLO};
use llamatron_session::music::lengths::Lengths;
use llamatron_session::playback::clock::clock;
use llamatron_session::playback::realtime::player::PlayPlace;
use llamatron_session::set_session::SetSession;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::arrange::UiArrangeDescription;

/// A light on the page: a description names it, and the report says its state.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(transparent)]
pub struct UiLightId(pub u32);

/// What a light means, the same everywhere: green steady playing, green blinking queued to start, amber blinking
/// queued to stop, dark stopped, red muted, blue soloed. The page paints each.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiLightState {
    Playing,
    QueuedToStart,
    QueuedToStop,
    Stopped,
    Muted,
    Soloed,
}

/// The clock's text and every light's state.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLightReport {
    pub clock_text: String,
    pub lights: Vec<UiLightReading>,
    pub playing_step: Option<u32>,
}

/// One light's state.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLightReading {
    pub light: UiLightId,
    pub state: UiLightState,
}

impl UiLightReport {
    /// Every light of Arrange as the session plays; the clock: where the song is and how long it lasts while it plays,
    /// else the song's length; and the step of the pattern shown, where one is, that plays now, in its Listen or in a
    /// playing clip.
    pub fn of(
        session: &SetSession,
        arrange: &UiArrangeDescription,
        pattern: Option<&str>,
    ) -> UiLightReport {
        let playing = UiPlayingNow::of(session);
        let tracks = arrange.tracks().map(|header| UiLightReading {
            light: header.light,
            state: playing.track_state(&header.name),
        });
        let mut lights: Vec<UiLightReading> = tracks.collect();
        for (index, row) in arrange.scenes.iter().enumerate() {
            let scene_state = playing.scene_state(index);
            lights.push(UiLightReading { light: row.header.light, state: scene_state });
            let clips = arrange.tracks().zip(&row.cells).filter_map(|(header, cell)| {
                let clip = cell.clip.as_ref()?;
                let state = playing.clip_state(index, &header.name, scene_state);
                Some(UiLightReading { light: clip.light, state })
            });
            lights.extend(clips);
        }
        let clock_text = session.transport.playing_clock();
        let playing_step = pattern
            .and_then(|pattern| playing_step(session, pattern))
            .and_then(|step| u32::try_from(step).ok());
        let clock_text = clock_text.unwrap_or_else(|| song_length(session));
        UiLightReport { clock_text, lights, playing_step }
    }
}

/// The step of a pattern that plays now: in the pattern's Listen, else in a playing clip that plays it.
pub(crate) fn playing_step(session: &SetSession, pattern: &str) -> Option<usize> {
    let step = session.preview.playing_step(pattern);
    step.or_else(|| session.transport.playing_step(&session.document, pattern))
}

/// The current song's length, as the clock shows it while nothing plays.
pub fn song_length(session: &SetSession) -> String {
    let document = &session.document;
    clock(Lengths::estimate(document.setlist(), document.song()).song_seconds())
}

/// What the session plays now, asked once for every light: the scenes and clips queued to start and to stop, and the
/// scenes playing.
struct UiPlayingNow<'s> {
    session: &'s SetSession,
    starting: Vec<PlayPlace>,
    stopping: Vec<PlayPlace>,
    scenes: Vec<usize>,
}

impl<'s> UiPlayingNow<'s> {
    fn of(session: &'s SetSession) -> UiPlayingNow<'s> {
        let transport = &session.transport;
        UiPlayingNow {
            session,
            starting: transport.queued_to_start(),
            stopping: transport.queued_to_stop(),
            scenes: transport.playing_scenes(),
        }
    }

    /// A scene's or a clip's light: queued to start where it is launched and has not started, queued to stop where it
    /// plays and is cut at a moment to come, else playing or stopped.
    fn state(&self, place: &PlayPlace, is_playing: bool) -> UiLightState {
        if self.starting.contains(place) {
            UiLightState::QueuedToStart
        } else if self.stopping.contains(place) {
            UiLightState::QueuedToStop
        } else if is_playing {
            UiLightState::Playing
        } else {
            UiLightState::Stopped
        }
    }

    fn scene_state(&self, index: usize) -> UiLightState {
        self.state(&PlayPlace::scene(index), self.scenes.contains(&index))
    }

    /// A clip's light, queued to start with its scene too.
    fn clip_state(&self, index: usize, track: &str, scene_state: UiLightState) -> UiLightState {
        let is_playing = self.session.transport.is_clip_playing(index, track);
        match self.state(&PlayPlace::clip(index, track), is_playing) {
            UiLightState::Stopped if scene_state == UiLightState::QueuedToStart => scene_state,
            state => state,
        }
    }

    /// A track's light: muted or soloed by the track, else playing while a note of it sounds.
    fn track_state(&self, name: &str) -> UiLightState {
        let track = self.session.document.song().track(name);
        if track.is_some_and(|track| track.get(&MUTE)) {
            UiLightState::Muted
        } else if track.is_some_and(|track| track.get(&SOLO)) {
            UiLightState::Soloed
        } else if self.session.transport.is_track_sounding(name) {
            UiLightState::Playing
        } else {
            UiLightState::Stopped
        }
    }
}
