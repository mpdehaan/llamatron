// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The start of a song as a person asked for it, from a scene, as clips of a scene or looped whole, and its waiting while
//! the song's plugins load.

use llamatron_document::Document;
use llamatron_model::objects::ids::{SceneId, SongId};
use llamatron_model::objects::scene::Scene;

use crate::error::PlaybackError;
use crate::realtime::player::ClipLaunch;
use crate::realtime::transport::Transport;

/// How a song is started: from a scene, by its place, as clips of a scene on their own, or looped whole.
pub(crate) enum SongStart {
    Scene(usize),
    Clips(ClipLaunch),
    Loop,
}

impl SongStart {
    /// Start the song on a transport; whether it waits for the next bar of what plays.
    pub(crate) fn play(
        self,
        transport: &mut Transport,
        document: &Document,
    ) -> Result<bool, PlaybackError> {
        match self {
            SongStart::Scene(index) => transport.play_scene(document, index),
            SongStart::Clips(launch) => transport.play_clips(document, launch),
            SongStart::Loop => transport.loop_song(document),
        }
    }

    /// Whether what it starts loops until it is stopped.
    pub(crate) fn is_loop(&self) -> bool {
        match self {
            SongStart::Scene(_) => false,
            SongStart::Clips(launch) => launch.forever,
            SongStart::Loop => true,
        }
    }

    /// Whether it loops one clip on its own.
    pub(crate) fn is_clip_loop(&self) -> bool {
        matches!(self, SongStart::Clips(launch) if launch.forever && launch.tracks.len() == 1)
    }

    /// The place of the scene it starts from; none where it loops the song whole.
    fn scene_index(&self) -> Option<usize> {
        match self {
            SongStart::Scene(index) => Some(*index),
            SongStart::Clips(launch) => Some(launch.scene),
            SongStart::Loop => None,
        }
    }

    /// The same start from the scene at another place.
    fn at_scene(self, index: usize) -> SongStart {
        match self {
            SongStart::Scene(_) => SongStart::Scene(index),
            SongStart::Clips(launch) => SongStart::Clips(ClipLaunch { scene: index, ..launch }),
            SongStart::Loop => SongStart::Loop,
        }
    }
}

/// A start that waits for the plugins of its song to load, with the song's id and the id of the scene it starts from, so
/// that the edits a person makes meanwhile do not change what starts.
pub(crate) struct WaitingStart {
    start: SongStart,
    song: SongId,
    scene: Option<SceneId>,
}

impl WaitingStart {
    /// A start of a document's current song that waits.
    pub(crate) fn new(document: &Document, start: SongStart) -> WaitingStart {
        let song = document.song();
        let scene = start.scene_index().and_then(|index| song.scene(index)).map(Scene::id);
        WaitingStart { start, song: song.id(), scene }
    }

    /// The start that waits.
    pub(crate) fn start(&self) -> &SongStart {
        &self.start
    }

    /// Whether the song it starts is a document's current one.
    pub(crate) fn is_of_current_song(&self, document: &Document) -> bool {
        self.song == document.song().id()
    }

    /// The start as it is to be made now, its scene where the scene is now; none where another song is the current one, or
    /// its scene is gone.
    pub(crate) fn into_start(self, document: &Document) -> Option<SongStart> {
        if !self.is_of_current_song(document) {
            return None;
        }
        if self.start.scene_index().is_none() {
            return Some(self.start);
        }
        Some(self.start.at_scene(document.song().scene_index(self.scene?)?))
    }
}
