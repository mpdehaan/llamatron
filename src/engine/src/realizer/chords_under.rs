// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords that sound under a pattern where a clip plays it, read from another track of its scene as that track plays
//! them, its generators included; and the track of the scene a person expects them from.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::file::constants::file_format::GeneratorKind;
use llamatron_model::objects::generators::chords::{self, ChordsMode};
use llamatron_model::objects::generators::CHORDS_FROM;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::pattern::beat_steps::BeatSteps;
use llamatron_model::objects::pattern::chord_spans::SoundingChord;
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

    /// The chords a track plays in the scene; None where it plays nothing there or cannot be played.
    fn chords_of(&self, track: TrackId) -> Option<ChordSource> {
        let clip = self.realizer.realized_clip(self.scene(), track).ok()??;
        ChordSource::of(&clip).ok()
    }

    /// Whether the clip's own generators move its notes with chords, their own or another track's, so that the notes
    /// written are not those heard over them.
    fn follows_chords(&self) -> bool {
        let Ok(steps) = self.realizer.generator_steps(self.scene(), self.track) else {
            return false;
        };
        steps.iter().any(|step| match step.kind {
            GeneratorKind::Chords => matches!(
                step.settings.get(&chords::MODE),
                ChordsMode::Progression | ChordsMode::FollowProgression
            ),
            _ => step.settings.own(&CHORDS_FROM).is_some(),
        })
    }

    /// The track the chords under the clip are read from where a person chose none: the first of the scene's, in
    /// Arrange's order, that is not a drum's and strikes two or more different notes together; None where that is the
    /// clip's own track or no track does, and where the clip's own generators move its notes with the chords.
    pub fn first_chord_track(&self) -> Option<TrackId> {
        if self.realizer.plays_drums(self.scene(), self.track) || self.follows_chords() {
            return None;
        }
        let plays_chords = |track: &TrackId| {
            !self.realizer.plays_drums(self.scene(), *track)
                && self.chords_of(*track).is_some_and(|chords| chords.has_a_chord())
        };
        let first =
            self.scope.song().shown_tracks().into_iter().map(Track::id).find(plays_chords)?;
        (first != self.track).then_some(first)
    }

    /// The chords a track plays under a pattern the first time the clip plays it, each over the steps it sounds on, and
    /// its name from the step a musician reads it at; none under a step the clip never comes to.
    pub fn chords_under(&self, pattern: &str, source: TrackId) -> Vec<SoundingChord> {
        let Some(chords) = self.chords_of(source) else { return Vec::new() };
        let Ok(Some(clip)) = self.realizer.realized_clip(self.scene(), self.track) else {
            return Vec::new();
        };
        let (Some(play), Some(pattern)) =
            (clip.plays.first_of(pattern), self.scope.setlist().pattern(pattern))
        else {
            return Vec::new();
        };
        let half = self.scope.setlist().pattern_step_size(pattern) / Rational::whole(HALVES);
        let step_count = pattern.step_count() as usize;
        let steps = chord_of_each_step(play, step_count, |start| chords.chord_at(start + half));
        let late =
            chord_of_each_step(play, step_count, |start| chords.chord_after_silence(start, half));
        spans(&steps, |step| name_step(step, (&steps, &late), &BeatSteps::of(pattern, self.scope)))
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

/// The step the name of the chord that starts to sound at a step is at: the first of the step's bar, where nothing sounds
/// as the bar starts and this chord is the first struck in it, of the chords that sound on each step and those that come
/// in late after each; else its own.
fn name_step(
    step: usize,
    (steps, late): (&[Option<&HeardChord>], &[Option<&HeardChord>]),
    beats: &BeatSteps,
) -> usize {
    let bar = (0..step).rev().take_while(|before| beats.bar(*before) == beats.bar(step)).last();
    let comes_late = |bar: &usize| {
        late[*bar] == steps[step] && steps[*bar..step].iter().all(|chord| *chord == steps[*bar])
    };
    bar.filter(comes_late).unwrap_or(step)
}

/// Steps next to each other on which one chord sounds, as one span each, its name at the step given for its first.
fn spans(steps: &[Option<&HeardChord>], name_step: impl Fn(usize) -> usize) -> Vec<SoundingChord> {
    let mut start = 0;
    let runs = steps.chunk_by(|one, next| one == next).map(|run| {
        let range = start..start + run.len();
        start = range.end;
        let named_from = name_step(range.start);
        run[0].map(|(first, notes)| {
            SoundingChord::new(range, *first, notes).with_name_from(named_from)
        })
    });
    runs.flatten().collect()
}
