// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What moves at the screen's rate: each light's state and the clock, asked for once a frame while anything plays or
//! blinks, read from what the session plays.

use std::collections::BTreeMap;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_drawing::drawn::PlayHeadSpan;
use llamatron_drawing::part_picture::{PartPictureMoment, PART_PICTURE_SIDE};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::track::{MUTE, SOLO};
use llamatron_playback::clock::clock;
use llamatron_playback::launches::PlayedKind;
use llamatron_playback::realtime::player::PlayPlace;
use llamatron_playback::realtime::score::SceneProgress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::marks;
use llamatron_strings::text::window::{MSG_WINDOW_CLIP_PLAYS, MSG_WINDOW_PREVIEW_PLAYS};
use llamatron_strings::{fill, named};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::looks::arrange::UiArrangement;
use crate::subwindows::patterns::LISTENED_LIGHT;

/// A light on the page: a description names it, and the report says its state.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(transparent)]
pub struct UiLightId(pub u32);

/// What a light means, the same everywhere: green steady playing, green blinking queued to start, amber blinking
/// queued to stop, dark stopped, red muted, blue soloed, and a mark turning smoothly while a track's plugin loads
/// (3990 A). The page paints each.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiLightState {
    Playing,
    Looping,
    QueuedToStart,
    QueuedToStop,
    Stopped,
    Muted,
    Soloed,
    Loading,
}

impl UiLightState {
    /// Whether a light in this state goes on changing: one that plays, one that blinks until it starts or stops, and
    /// one that turns until its plugin has loaded.
    fn is_moving(self) -> bool {
        match self {
            Self::Playing
            | Self::Looping
            | Self::QueuedToStart
            | Self::QueuedToStop
            | Self::Loading => true,
            Self::Stopped | Self::Muted | Self::Soloed => false,
        }
    }
}

/// The clock on the top bar: the time while something plays, what plays under it where that is not the song, and what it
/// says under the pointer; and the length of the song alone while nothing plays.
#[derive(Serialize, Deserialize, TS, Clone, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiClock {
    pub time_text: String,
    pub what_text: String,
    pub hint: String,
}

/// The clock, every light's state, the time in every scene's header, whether anything plays or
/// blinks, the dot across the page's drawing, a part of a dot included, where its play head is, the dot across the whole
/// pattern drawn small where that one's is, and whether what the page shows changed with no input, as where the drawing
/// scrolled to follow the play head or a picture arrived, so that the page asks for its description again; and what the
/// instrument whose page is shown plays, none where it has played nothing or another page is shown, with how many
/// segments of the bar of each of its audio inputs are lit, and where its newest note is on the pictures of its parts,
/// none while no note sounds.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLightReport {
    pub clock: UiClock,
    pub lights: Vec<UiLightReading>,
    pub scene_times: Vec<UiSceneTime>,
    pub is_moving: bool,
    pub play_head: Option<f64>,
    pub overview_play_head: Option<f64>,
    pub is_page_changed: bool,
    pub output: Option<UiOutputReading>,
    pub input_levels: Vec<u32>,
    pub sounding: Option<UiSoundingParts>,
}

/// The frequencies of an instrument's output, in bands from the lowest: the level of each now, and the highest it reached
/// since the instrument began to sound, both as places from the top of the picture they are drawn in; and whether it
/// sounds now, else the highest levels are those of what it last played.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiOutputReading {
    pub levels: Vec<u16>,
    pub peaks: Vec<u16>,
    pub is_sounding: bool,
}

/// Where the note that sounds now is on the pictures of an instrument's parts, by the parts' keys; and how high what each
/// slot of the Mod Matrix reads is, from the first, in the parts that a picture's height is counted in.
#[derive(Serialize, Deserialize, TS, Clone, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UiSoundingParts {
    pub parts: BTreeMap<String, Vec<PartPictureMoment>>,
    pub routes: Vec<u16>,
}

/// How high a share from 0 to 1 is in a part's picture.
pub(crate) fn height_of(share: f64) -> u16 {
    (share * f64::from(PART_PICTURE_SIDE)).round() as u16
}

/// Places in a part's picture, from its top, of levels from 0 at its foot to 1.
pub(crate) fn places_of(levels: &[f32]) -> Vec<u16> {
    let side = f32::from(PART_PICTURE_SIDE);
    levels.iter().map(|level| ((1.0 - level) * side).round() as u16).collect()
}

/// The pattern a page shows, where it shows one, and where the play head can be in its drawing and in the whole pattern
/// drawn small, where it has them.
#[derive(Clone, Copy)]
pub struct UiPatternPlayHead<'a> {
    pub pattern: Option<&'a str>,
    pub span: Option<PlayHeadSpan>,
    pub overview: Option<PlayHeadSpan>,
}

/// One light's state, and where the play head of the box it lights stands across the box while it plays, a share from
/// 0 at its left edge to 1 at its right: a playing scene's header and a playing clip's cell.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiLightReading {
    pub light: UiLightId,
    pub state: UiLightState,
    pub play_head: Option<f64>,
}

/// The time a scene's header shows, by the scene's light: what is left of the scene while it plays, else its length.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSceneTime {
    pub light: UiLightId,
    pub time_text: String,
}

/// The light of the pattern that is listened to, its play head a share of the pattern's steps.
fn listened_reading(session: &SetSession) -> Option<UiLightReading> {
    let name = &session.listened_pattern()?.pattern;
    let step_count = session.document.setlist().pattern(name)?.step_count() as f64;
    let place = session.playback.playing_place(name);
    let play_head = place.map(|place| (place.step as f64 + place.across()) / step_count);
    Some(UiLightReading { light: LISTENED_LIGHT, state: UiLightState::Playing, play_head })
}

impl UiLightReport {
    /// Every light of Arrange as the session plays, with the play head of each scene and clip playing, and the time each
    /// scene's header shows; the light of the pattern listened to; the clock; whether anything plays or blinks; and
    /// where the play head is across the drawing of the pattern shown, where it plays now, in its Listen or in a playing
    /// clip.
    pub fn of(
        session: &SetSession,
        arrangement: &UiArrangement,
        played: UiPatternPlayHead<'_>,
    ) -> UiLightReport {
        let arrange = &arrangement.arrange;
        let playing = UiPlayingNow::of(session);
        let transport = session.playback.transport();
        let tracks = arrange.tracks().map(|header| UiLightReading {
            light: header.light,
            state: playing.track_state(header.id),
            play_head: None,
        });
        let song = arrange.corner.light;
        let song = UiLightReading { light: song, state: playing.song_state(), play_head: None };
        let mut lights: Vec<UiLightReading> = std::iter::once(song).chain(tracks).collect();
        let mut scene_times = Vec::with_capacity(arrange.scenes.len());
        for (index, row) in arrange.scenes.iter().enumerate() {
            let light = row.header.light;
            let progress = transport.scene_progress(index);
            let play_head = progress.map(SceneProgress::share);
            lights.push(UiLightReading { light, state: playing.scene_state(index), play_head });
            let left = progress.map(|progress| clock(Some(progress.seconds_left())));
            let time_text = left.unwrap_or_else(|| row.header.length_text.clone());
            scene_times.push(UiSceneTime { light, time_text });
            let clips = arrange.tracks().zip(&row.cells).filter_map(|(header, cell)| {
                let clip = cell.clip.as_ref()?;
                let state = playing.clip_state(index, header.id);
                let play_head = transport.clip_progress(index, header.id);
                Some(UiLightReading { light: clip.light, state, play_head })
            });
            lights.extend(clips);
        }
        lights.extend(listened_reading(session));
        let place = played.pattern.and_then(|pattern| session.playback.playing_place(pattern));
        let dot = |span: Option<PlayHeadSpan>| {
            let (span, place) = (span?, place?);
            span.dot(u32::try_from(place.step).ok()?, place.across())
        };
        let (play_head, overview_play_head) = (dot(played.span), dot(played.overview));
        let is_moving =
            session.playback.is_playing() || lights.iter().any(|reading| reading.state.is_moving());
        UiLightReport {
            clock: UiClock::of(session, &arrangement.length_text),
            lights,
            scene_times,
            is_moving,
            play_head,
            overview_play_head,
            is_page_changed: false,
            output: None,
            input_levels: Vec::new(),
            sounding: None,
        }
    }
}

impl UiClock {
    /// The clock now, by the length of the song as the clock shows it while nothing plays.
    fn of(session: &SetSession, length_text: &str) -> UiClock {
        let Some(playing) = session.playback.playing_time() else {
            return UiClock { time_text: length_text.to_string(), ..UiClock::default() };
        };
        let what_text = match playing.kind {
            PlayedKind::Song => "",
            PlayedKind::Clip => MSG_WINDOW_CLIP_PLAYS,
            PlayedKind::Preview => MSG_WINDOW_PREVIEW_PLAYS,
        };
        UiClock {
            time_text: clock(Some(playing.seconds)),
            what_text: what_text.to_string(),
            hint: clock_hint(session).unwrap_or_default(),
        }
    }
}

/// What the clock says under the pointer: what is looped, else where the song is, how long it lasts and how busy the
/// synths are.
fn clock_hint(session: &SetSession) -> Option<String> {
    let looping = session.playback.looping_name(&session.document);
    let looping =
        looping.map(|what| named(marks::MSG_LOOPING_CLOCK, &[(fill::WHAT, what.as_str().into())]));
    looping.or_else(|| session.playback.transport().playing_clock())
}

/// What the session plays now, asked once for every light and by a play button clicked: the scenes and clips queued to
/// start and to stop, and the scenes playing.
pub(crate) struct UiPlayingNow<'s> {
    session: &'s SetSession,
    starting: Vec<PlayPlace>,
    stopping: Vec<PlayPlace>,
    looping: Vec<PlayPlace>,
    scenes: Vec<usize>,
}

impl<'s> UiPlayingNow<'s> {
    /// What a session plays at this moment.
    pub(crate) fn of(session: &'s SetSession) -> UiPlayingNow<'s> {
        let transport = session.playback.transport();
        UiPlayingNow {
            session,
            starting: session.playback.queued_to_start(&session.document),
            stopping: transport.queued_to_stop(),
            looping: transport.looping_clips(),
            scenes: transport.playing_scenes(),
        }
    }

    /// Whether a scene or a clip loops by hand: a clip looping, or a scene with a clip of it looping (LOOP-1.3).
    fn is_looping(&self, place: &PlayPlace) -> bool {
        self.looping.iter().any(|looping| {
            looping.scene == place.scene && place.track.is_none_or(|_| looping == place)
        })
    }

    /// A scene's or a clip's light: queued to start where it is launched and has not started, queued to stop where it
    /// plays and is cut at a moment to come, else looping, playing or stopped.
    fn state(&self, place: &PlayPlace, is_playing: bool) -> UiLightState {
        if self.starting.contains(place) {
            UiLightState::QueuedToStart
        } else if self.stopping.contains(place) {
            UiLightState::QueuedToStop
        } else if is_playing && self.is_looping(place) {
            UiLightState::Looping
        } else if is_playing {
            UiLightState::Playing
        } else {
            UiLightState::Stopped
        }
    }

    /// The song's light: looping where the song loops, else playing while it plays or is about to, from any of its
    /// scenes; stopped while a clip started on its own plays, or a preview.
    pub(crate) fn song_state(&self) -> UiLightState {
        let playing = self.session.playback.playing_time();
        if self.session.playback.transport().is_song_looping() {
            UiLightState::Looping
        } else if playing.is_some_and(|playing| playing.kind == PlayedKind::Song) {
            UiLightState::Playing
        } else {
            UiLightState::Stopped
        }
    }

    /// A scene's light, by its index.
    pub(crate) fn scene_state(&self, index: usize) -> UiLightState {
        self.state(&PlayPlace::scene(index), self.scenes.contains(&index))
    }

    /// A clip's light, by its scene's index and its track, queued to start with its scene too.
    pub(crate) fn clip_state(&self, index: usize, track: TrackId) -> UiLightState {
        let is_playing = self.session.playback.transport().is_clip_playing(index, track);
        match self.state(&PlayPlace::clip(index, track), is_playing) {
            UiLightState::Stopped if self.starting.contains(&PlayPlace::scene(index)) => {
                UiLightState::QueuedToStart
            }
            state => state,
        }
    }

    /// A track's light: muted or soloed by the track, else playing while a note of it sounds.
    fn track_state(&self, id: TrackId) -> UiLightState {
        let track = self.session.document.song().track(id);
        if self.session.is_track_plugin_loading(id) {
            UiLightState::Loading
        } else if track.is_some_and(|track| track.get(&MUTE)) {
            UiLightState::Muted
        } else if track.is_some_and(|track| track.get(&SOLO)) {
            UiLightState::Soloed
        } else if self.session.playback.transport().is_track_sounding(id) {
            UiLightState::Playing
        } else {
            UiLightState::Stopped
        }
    }
}
