// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords that sound under a pattern where a clip plays it, read from another track of its scene, and the tracks of
//! the scene that play any. A track is read as its Chords generator leaves it, so that a chord which its Style or its
//! Arpeggiator plays a note at a time is read whole.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::pattern::chord_spans::SoundingChord;
use llamatron_model::objects::pattern::STEP_SIZE;
use llamatron_model::objects::track::Track;

use crate::chord_source::{ChordSource, HeardChord};
use crate::pattern_plays::PatternPlay;
use crate::realizer::{SceneRepeat, SongRealizer};

/// The parts of a step: a chord that starts nearer to a step than to the one before it sounds from that step.
const HALVES: i128 = 2;

/// The scene a clip is in, as the scene's first time through plays it: what the tracks beside the clip sound there.
pub struct ClipSurroundings<'a> {
    realizer: SongRealizer<'a>,
    scope: ReadScope<'a>,
    scene: usize,
    track: TrackId,
}

impl<'a> ClipSurroundings<'a> {
    /// The surroundings of a clip of a scope's song, its random parts drawn from a seed; None where the song has no such
    /// clip or never plays its scene.
    pub fn of(scope: ReadScope<'a>, clip: ClipId, seed: i64) -> Option<ClipSurroundings<'a>> {
        let (setlist, song) = (scope.setlist(), scope.song());
        let index = song.clip_scene(clip.scene, clip.track)?;
        let realizer = SongRealizer::new(setlist, song, Some(seed)).looping_scenes_go_round();
        let scene = realizer.rows_of_scene(index).first().copied()?;
        Some(ClipSurroundings { realizer, scope, scene, track: clip.track })
    }

    fn scene(&self) -> &SceneRepeat<'a> {
        &self.realizer.scenes[self.scene]
    }

    /// What a track strikes in the scene; None where it plays nothing there or cannot be played.
    fn struck_by(&self, track: TrackId) -> Option<ChordSource> {
        let clip = self.realizer.clip_after_chords(self.scene(), track).ok()??;
        ChordSource::of(&clip).ok()
    }

    /// The tracks beside the clip that play a chord with a name in the scene, in Arrange's order; never a drum's.
    pub fn chord_tracks(&self) -> Vec<TrackId> {
        let is_named =
            |(first, notes): &HeardChord| SoundingChord::new(0..0, *first, notes).is_some();
        let plays_chords = |track: &TrackId| {
            *track != self.track
                && !self.realizer.plays_drums(self.scene(), *track)
                && self.struck_by(*track).is_some_and(|struck| struck.chords().any(is_named))
        };
        let tracks = self.scope.song().shown_tracks().into_iter().map(Track::id);
        tracks.filter(plays_chords).collect()
    }

    /// The chords a track plays under a pattern the first time the clip plays it, each over the steps it sounds on; none
    /// under a step the clip never comes to.
    pub fn chords_under(&self, pattern: &str, source: TrackId) -> Vec<SoundingChord> {
        let Some(struck) = self.struck_by(source) else { return Vec::new() };
        let Ok(Some(clip)) = self.realizer.realized_clip(self.scene(), self.track) else {
            return Vec::new();
        };
        let (Some(play), Some(pattern)) =
            (clip.plays.first_of(pattern), self.scope.setlist().pattern(pattern))
        else {
            return Vec::new();
        };
        let half = pattern.get(&STEP_SIZE) / Rational::whole(HALVES);
        let steps = chord_of_each_step(play, pattern.step_count() as usize, |start| {
            struck.sounding_at(start, half)
        });
        spans(&steps)
    }
}

/// The chord that sounds the first time a play comes to each of a pattern's steps, found by when the step starts in the
/// clip; None for a step it does not come to.
fn chord_of_each_step<'c>(
    play: &PatternPlay,
    step_count: usize,
    chord_at: impl Fn(Rational) -> Option<&'c HeardChord>,
) -> Vec<Option<&'c HeardChord>> {
    let mut chords = vec![None; step_count];
    let mut is_played = vec![false; step_count];
    for played in &play.steps {
        let start = play.place.start + played.start;
        if start >= play.place.end || is_played.get(played.step) != Some(&false) {
            continue;
        }
        is_played[played.step] = true;
        chords[played.step] = chord_at(start);
    }
    chords
}

/// Steps next to each other on which one chord sounds, as one span each; none where what sounds is no chord with a name.
fn spans(steps: &[Option<&HeardChord>]) -> Vec<SoundingChord> {
    let mut start = 0;
    let runs = steps.chunk_by(|one, next| one == next).map(|run| {
        let range = start..start + run.len();
        start = range.end;
        run[0].and_then(|(first, notes)| SoundingChord::new(range, *first, notes))
    });
    runs.flatten().collect()
}
