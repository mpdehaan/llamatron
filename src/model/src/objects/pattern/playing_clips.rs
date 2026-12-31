// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clips of a set that play a pattern, found once for all that follows from them: the scales the pattern plays in,
//! and the track it is listened to through.

use std::collections::HashMap;

use llamatron_core::editing::described::HasSettings as _;

use crate::addresses::scope::ReadScope;
use crate::objects::clip::{self, ClipSlot};
use crate::objects::ids::{ClipId, TrackId};
use crate::objects::instrument::listened_instrument::instrument_key;
use crate::objects::instrument::{previews, Instrument};
use crate::objects::pattern::notes::{
    scale_half_steps, scales_of_preview, DEGREE_LIMIT_WITHOUT_A_SCALE,
};
use crate::objects::scene::Scene;
use crate::objects::setlist::Setlist;
use crate::objects::song::{self, Song};
use crate::objects::track::Track;

/// A clip and its place: its song and the song's name, its scene and its track.
#[derive(Clone, Copy)]
struct PlacedClip<'a> {
    song: &'a Song,
    song_name: &'a str,
    scene: &'a Scene,
    track: TrackId,
    clip: &'a ClipSlot,
}

impl PlacedClip<'_> {
    fn scale(&self) -> Option<String> {
        clip_scale(self.song, self.scene, self.clip)
    }
}

/// The scale a clip plays in: its own, else its scene's, else its song's; none where none of them names one.
pub(super) fn clip_scale(song: &Song, scene: &Scene, clip: &ClipSlot) -> Option<String> {
    clip.own(&clip::SCALE).or_else(|| scene.scale_in(song))
}

/// Every clip of a set, its songs' in Arrange's order.
fn placed_clips<'a>(setlist: &'a Setlist) -> impl Iterator<Item = PlacedClip<'a>> {
    setlist
        .song_names()
        .into_iter()
        .flat_map(|song_name| clips_of_song(song_name, setlist.song(song_name)))
}

/// Every clip of the song of a name in Arrange's order, none where the set has no such song.
fn clips_of_song<'a>(
    song_name: &'a str,
    song: Option<&'a Song>,
) -> impl Iterator<Item = PlacedClip<'a>> {
    song.into_iter().flat_map(move |song| {
        song.scenes().iter().flat_map(move |scene| {
            scene.clip_slots().iter().map(move |(track, clip)| PlacedClip {
                song,
                song_name,
                scene,
                track: *track,
                clip,
            })
        })
    })
}

/// The clips of a set that play the pattern of a name, or morph into it.
pub struct PlayingClips<'a> {
    setlist: &'a Setlist,
    pattern: &'a str,
    clips: Vec<PlacedClip<'a>>,
}

impl<'a> PlayingClips<'a> {
    pub fn of(setlist: &'a Setlist, pattern: &'a str) -> PlayingClips<'a> {
        let clips =
            placed_clips(setlist).filter(|placed| placed.clip.plays_pattern(pattern)).collect();
        PlayingClips { setlist, pattern, clips }
    }

    /// The name of the pattern they play.
    pub fn pattern(&self) -> &'a str {
        self.pattern
    }

    /// The scale each clip plays in, in turn, those of clips that play in none left out.
    fn scales(&self) -> impl Iterator<Item = String> + '_ {
        self.clips.iter().filter_map(PlacedClip::scale)
    }

    /// The scales the pattern plays in, each once: its clips', or a song's where no clip plays it; an instrument's
    /// preview its own.
    pub fn unique_scales(&self, song: &Song) -> Vec<String> {
        if let Some(instrument) = previews::preview_instrument(self.pattern) {
            return scales_of_preview(self.setlist, instrument);
        }
        let mut unique: Vec<String> = Vec::new();
        let unplayed = song.own(&song::SCALE).filter(|_| self.clips.is_empty());
        for scale in self.scales().chain(unplayed) {
            if !unique.contains(&scale) {
                unique.push(scale);
            }
        }
        unique
    }

    /// The scale the pattern plays in; none where it plays in several, or in none.
    pub fn scale(&self, song: &Song) -> Option<String> {
        let scales = self.unique_scales(song);
        (scales.len() == 1).then(|| scales[0].clone())
    }

    /// The highest degree a note of the pattern can be: the most notes of a scale it plays in or its song does.
    pub fn degree_limit(&self, song: &Song) -> usize {
        let names = song.own(&song::SCALE).into_iter().chain(self.scales());
        let sizes = names.map(|scale| scale_half_steps(self.setlist, &scale).len());
        sizes.max().unwrap_or(DEGREE_LIMIT_WITHOUT_A_SCALE)
    }

    /// The first clip of a scope's song that plays the pattern, by its scene from the top of Arrange, then by its track
    /// from the left.
    pub fn first_clip(&self, scope: ReadScope<'_>) -> Option<ClipId> {
        let first = self.clips.iter().find(|placed| placed.song_name == scope.song_name())?;
        let in_scene = self.clips.iter().filter(|placed| std::ptr::eq(placed.scene, first.scene));
        let playing: Vec<TrackId> = in_scene.map(|placed| placed.track).collect();
        let mut shown = scope.song().shown_tracks().into_iter().map(Track::id);
        let track = shown.find(|track| playing.contains(track))?;
        Some(ClipId { scene: first.scene.id(), track })
    }

    /// Whether a clip of a scope's song plays the pattern.
    pub fn has_clip(&self, scope: ReadScope<'_>, clip: ClipId) -> bool {
        self.clips.iter().any(|placed| {
            placed.song_name == scope.song_name()
                && ClipId { scene: placed.scene.id(), track: placed.track } == clip
        })
    }

    /// The tracks of the clips of a scope's song that play the pattern, a track once for each of its clips.
    fn tracks_in(&self, scope: ReadScope<'_>) -> Vec<TrackId> {
        let of_song = |placed: &&PlacedClip<'_>| placed.song_name == scope.song_name();
        self.clips.iter().filter(of_song).map(|placed| placed.track).collect()
    }

    /// The first track, from the left on Arrange, with a clip of the song that plays the pattern.
    pub fn first_track(&self, scope: ReadScope<'_>) -> Option<TrackId> {
        let playing = self.tracks_in(scope);
        let mut shown = scope.song().shown_tracks().into_iter().map(Track::id);
        shown.find(|track| playing.contains(track))
    }

    /// The one track with clips of a scope's song that play the pattern; none where several tracks have them, or none.
    pub fn only_track(&self, scope: ReadScope<'_>) -> Option<TrackId> {
        let playing = self.tracks_in(scope);
        let first = *playing.first()?;
        playing.iter().all(|track| *track == first).then_some(first)
    }

    /// Whether an instrument that says words plays the pattern.
    pub fn say_words(&self) -> bool {
        let says_words =
            |key: &str| self.setlist.instrument(key).is_some_and(Instrument::says_words);
        if let Some(previewed) = previews::preview_instrument(self.pattern) {
            return says_words(previewed);
        }
        let of_track =
            |placed: &PlacedClip<'_>| instrument_key(self.setlist, placed.song_name, placed.track);
        self.clips.iter().filter_map(of_track).any(|key| says_words(&key))
    }
}

/// The clips of a set by the pattern they play, found in one walk of the set for a question asked of every pattern.
pub struct ClipsByPattern<'a> {
    setlist: &'a Setlist,
    clips: HashMap<String, Vec<PlacedClip<'a>>>,
}

impl<'a> ClipsByPattern<'a> {
    pub fn of(setlist: &'a Setlist) -> ClipsByPattern<'a> {
        let mut clips: HashMap<String, Vec<PlacedClip<'a>>> = HashMap::new();
        for placed in placed_clips(setlist) {
            for name in placed.clip.played_patterns() {
                clips.entry(name).or_default().push(placed);
            }
        }
        ClipsByPattern { setlist, clips }
    }

    /// The clips that play the pattern of a name.
    pub fn playing(&self, pattern: &'a str) -> PlayingClips<'a> {
        let clips = self.clips.get(pattern).cloned().unwrap_or_default();
        PlayingClips { setlist: self.setlist, pattern, clips }
    }
}
