// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The start of a song as a person asked for it, from a scene, as clips of a scene or looped whole, and its waiting while
//! the song's plugins load.

use llamatron_document::Document;
use llamatron_model::objects::ids::{SceneId, SongId};
use llamatron_model::objects::scene::Scene;

use crate::error::PlaybackError;
use crate::realtime::player::{ClipLaunch, PlayPlace};
use crate::realtime::transport::Transport;

/// The place of the scene that a song looped whole starts from.
const FIRST_SCENE: usize = 0;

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

    /// The scene or the clips it starts, from the scene at a place.
    fn places(&self, scene: usize) -> Vec<PlayPlace> {
        match self {
            SongStart::Scene(_) | SongStart::Loop => vec![PlayPlace::scene(scene)],
            SongStart::Clips(launch) => {
                launch.tracks.iter().map(|track| PlayPlace::clip(scene, *track)).collect()
            }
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

    /// The place in a document's current song of the scene it starts from, the first where it loops the song whole; none
    /// where another song is the current one, or its scene is gone.
    fn scene_place(&self, document: &Document) -> Option<usize> {
        if !self.is_of_current_song(document) {
            return None;
        }
        if self.start.scene_index().is_none() {
            return Some(FIRST_SCENE);
        }
        document.song().scene_index(self.scene?)
    }

    /// The scene or the clips it is to start, where they are now in a document's current song; none where it is not to
    /// start.
    pub(crate) fn places(&self, document: &Document) -> Vec<PlayPlace> {
        self.scene_place(document).map_or_else(Vec::new, |scene| self.start.places(scene))
    }

    /// The start as it is to be made now, its scene where the scene is now; none where another song is the current one, or
    /// its scene is gone.
    pub(crate) fn into_start(self, document: &Document) -> Option<SongStart> {
        let scene = self.scene_place(document)?;
        Some(self.start.at_scene(scene))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::sets::read_set;

    use super::*;

    const SECOND_SCENE: usize = 1;

    /// A set of two scenes and two tracks.
    fn two_scenes() -> Document {
        Document::new(read_set("pages/two_by_two_set.yml"), None)
    }

    /// While a start waits for plugins to load, what will start is the scene or the clips that a person asked for (4810 A).
    #[test]
    fn a_start_that_waits_answers_the_scene_or_the_clips_that_will_start() {
        let document = two_scenes();
        let tracks = document.song().track_ids();
        let [first, second] = tracks[..] else { panic!("two tracks") };
        let on = |track| PlayPlace::clip(SECOND_SCENE, track);
        let clip = ClipLaunch { scene: SECOND_SCENE, tracks: vec![first], forever: false };
        let looped = ClipLaunch { scene: SECOND_SCENE, tracks: vec![first, second], forever: true };
        let cases = [
            ("a scene", SongStart::Scene(SECOND_SCENE), vec![PlayPlace::scene(SECOND_SCENE)]),
            ("a clip", SongStart::Clips(clip), vec![on(first)]),
            ("a scene looped", SongStart::Clips(looped), vec![on(first), on(second)]),
            ("the song looped", SongStart::Loop, vec![PlayPlace::scene(FIRST_SCENE)]),
        ];
        for (case, start, places) in cases {
            assert_eq!(WaitingStart::new(&document, start).places(&document), places, "{case}");
        }
    }

    /// A scene moved while its start waits is still the one that will start, and one deleted then does not start.
    #[test]
    fn a_start_that_waits_follows_its_scene_where_it_is_moved() {
        let mut document = two_scenes();
        let waiting = WaitingStart::new(&document, SongStart::Scene(SECOND_SCENE));
        let song = document.current_song_name().to_string();
        document.change_set(|setlist| {
            setlist.song_mut(&song).expect("the song").move_scene_to(SECOND_SCENE, FIRST_SCENE);
        });
        assert_eq!(waiting.places(&document), [PlayPlace::scene(FIRST_SCENE)], "moved");
        document.change_set(|setlist| {
            setlist.song_mut(&song).expect("the song").remove_scene(FIRST_SCENE);
        });
        assert_eq!(waiting.places(&document), [], "deleted");
    }
}
