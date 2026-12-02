// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Realizer's caches for one render, so that nothing is played twice: for the draws, each scene's timeline and the
//! plays that work it out; for the clips, each finished clip and what other clips ask of it. Each cache lives as long
//! as the Realizer, one render, during which the set does not change, so that no entry can go stale.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use llamatron_math::{MersenneTwister, Rational};

use crate::clip::Clip;
use crate::pattern_player::step_values::PatternSteps;
use crate::realizer::chains::{ChainStep, EndState, GeneratorKey};
use crate::registers::{Change, DrawPlay, Timeline, Values};
use crate::timing::NoteEvent;

/// A clip played to count what its steps draw, with what they draw.
pub(crate) type CountingRun = (Clip, Vec<Change>);

/// What a Hocket deals out in a scene: the notes each track takes, by the track.
pub(crate) type HocketParts = Vec<(String, Vec<NoteEvent>)>;

/// The cache of the patterns: each one's steps as a pass plays them, worked out the first time a pass plays it and
/// shared by every pass after. A set does not change while it is rendered, so that a pattern's values are its name's
/// for the whole render.
#[derive(Default)]
pub(crate) struct PatternCache {
    steps: RefCell<HashMap<String, Rc<PatternSteps>>>,
}

impl PatternCache {
    /// A pattern's steps as a pass plays them, where a pass has played it.
    pub(crate) fn steps(&self, pattern: &str) -> Option<Rc<PatternSteps>> {
        self.steps.borrow().get(pattern).cloned()
    }

    pub(crate) fn cache_steps(&self, pattern: &str, steps: Rc<PatternSteps>) {
        let mut cache = self.steps.borrow_mut();
        cache.insert(pattern.to_string(), steps);
    }
}

/// A written scene's number and a track's name: the key of most cache entries.
type SceneTrack = (i64, String);

/// How a scene still being settled guesses the draws its clips read: as if no other track drew, or from the timeline the
/// last round made.
#[derive(Clone)]
pub(crate) enum Guess {
    Solo {
        start: Values,
        draws: Option<Box<DrawPlay>>,
        chooser: Rc<RefCell<MersenneTwister>>,
    },
    Trial(Rc<Timeline>),
}

/// The cache of the draws: what draws their random values for the whole render, each written scene's
/// timeline of their values, each clip played to count what it draws, how long each clip the draws can cut short lasts,
/// and how a scene still being settled guesses.
pub(crate) struct DrawCache {
    chooser: RefCell<MersenneTwister>,
    timelines: RefCell<HashMap<i64, Rc<Timeline>>>,
    counted: RefCell<HashMap<SceneTrack, CountingRun>>,
    decided: RefCell<HashMap<SceneTrack, Rational>>,
    guesses: RefCell<HashMap<i64, Guess>>,
}

impl DrawCache {
    /// An empty cache, the draws' random values drawn by a chooser.
    pub(crate) fn new(chooser: MersenneTwister) -> DrawCache {
        DrawCache {
            chooser: RefCell::new(chooser),
            timelines: RefCell::new(HashMap::new()),
            counted: RefCell::new(HashMap::new()),
            decided: RefCell::new(HashMap::new()),
            guesses: RefCell::new(HashMap::new()),
        }
    }

    /// A written scene's timeline of the draws' values, where worked out.
    pub(crate) fn timeline(&self, scene: i64) -> Option<Rc<Timeline>> {
        self.timelines.borrow().get(&scene).cloned()
    }

    pub(crate) fn cache_timeline(&self, scene: i64, timeline: Rc<Timeline>) {
        self.timelines.borrow_mut().insert(scene, timeline);
    }

    /// A timeline made from a scene's changes, its random values drawn by the render's chooser.
    pub(crate) fn timeline_from(
        &self,
        start: Values,
        changes: &[Change],
        draws: Option<&DrawPlay>,
    ) -> Timeline {
        Timeline::new(start, changes, &mut self.chooser.borrow_mut(), draws)
    }

    /// Where the render's chooser stands, for every round of deciding a scene to start its random values from.
    pub(crate) fn chooser_snapshot(&self) -> MersenneTwister {
        self.chooser.borrow().clone()
    }

    /// Set the render's chooser back to where it stood.
    pub(crate) fn set_chooser(&self, chooser: MersenneTwister) {
        *self.chooser.borrow_mut() = chooser;
    }

    /// A track's clip in a scene played to count what it draws, where played.
    pub(crate) fn counting_run(&self, scene: i64, track: &str) -> Option<CountingRun> {
        self.counted
            .borrow()
            .get(&(scene, track.to_string()))
            .cloned()
    }

    pub(crate) fn cache_counting_run(&self, scene: i64, track: &str, counted: CountingRun) {
        self.counted
            .borrow_mut()
            .insert((scene, track.to_string()), counted);
    }

    /// Evict every clip of a scene played to count what it draws, for a round of deciding it to play them again.
    pub(crate) fn evict_counting_runs(&self, scene: i64) {
        self.counted
            .borrow_mut()
            .retain(|(cached_scene, _), _| *cached_scene != scene);
    }

    /// How long a track's clip that the draws can cut short lasts in a scene, where decided.
    pub(crate) fn decided_length(&self, scene: i64, track: &str) -> Option<Rational> {
        self.decided
            .borrow()
            .get(&(scene, track.to_string()))
            .copied()
    }

    pub(crate) fn cache_decided_length(&self, scene: i64, track: &str, length: Rational) {
        self.decided
            .borrow_mut()
            .insert((scene, track.to_string()), length);
    }

    /// Whether a scene is being settled, its clips reading a guess of the draws.
    pub(crate) fn is_guessing(&self, scene: i64) -> bool {
        self.guesses.borrow().contains_key(&scene)
    }

    /// How a scene being settled guesses the draws, where it is.
    pub(crate) fn guess(&self, scene: i64) -> Option<Guess> {
        self.guesses.borrow().get(&scene).cloned()
    }

    /// A better guess for a scene being settled, from a round of deciding it.
    pub(crate) fn revise_guess(&self, scene: i64, guess: Guess) {
        self.guesses.borrow_mut().insert(scene, guess);
    }

    /// Settle a scene: its clips read a first guess of the draws while the work runs, and the guess is gone once it
    /// ends, whatever it ends with.
    pub(crate) fn with_guess<T>(&self, scene: i64, first: Guess, work: impl FnOnce() -> T) -> T {
        self.guesses.borrow_mut().insert(scene, first);
        let result = work();
        self.guesses.borrow_mut().remove(&scene);
        result
    }
}

/// One generator of a track's clip in a written scene.
pub(crate) struct GeneratorOfClip<'a> {
    pub(crate) scene: i64,
    pub(crate) track: &'a str,
    pub(crate) key: GeneratorKey,
}

/// The cache of the clips: each finished clip, the state each generator left it in, what each Hocket deals
/// out, how many chords each finished clip holds, and how long each scene lasts; nothing at first.
#[derive(Default)]
pub(crate) struct ClipCache {
    clips: RefCell<HashMap<SceneTrack, Rc<Clip>>>,
    end_states: RefCell<HashMap<(i64, String, GeneratorKey), EndState>>,
    dealt: RefCell<HashMap<SceneTrack, HocketParts>>,
    chord_counts: RefCell<HashMap<SceneTrack, i64>>,
    chains: RefCell<HashMap<SceneTrack, Rc<Vec<ChainStep>>>>,
    lengths: RefCell<HashMap<i64, Rational>>,
}

impl ClipCache {
    /// A track's finished clip in a scene, where played.
    pub(crate) fn clip(&self, scene: i64, track: &str) -> Option<Rc<Clip>> {
        self.clips
            .borrow()
            .get(&(scene, track.to_string()))
            .cloned()
    }

    pub(crate) fn cache_clip(&self, scene: i64, track: &str, clip: Rc<Clip>) {
        self.clips
            .borrow_mut()
            .insert((scene, track.to_string()), clip);
    }

    /// The state a generator left a track's clip in, in a scene, where it left one.
    pub(crate) fn end_state(
        &self,
        scene: i64,
        track: &str,
        key: &GeneratorKey,
    ) -> Option<EndState> {
        let place = (scene, track.to_string(), key.clone());
        self.end_states.borrow().get(&place).cloned()
    }

    pub(crate) fn cache_end_state(&self, generator: GeneratorOfClip<'_>, state: EndState) {
        let GeneratorOfClip { scene, track, key } = generator;
        self.end_states
            .borrow_mut()
            .insert((scene, track.to_string(), key), state);
    }

    /// What a Hocket, by its name, deals out in a scene, where worked out.
    pub(crate) fn hocket_parts(&self, scene: i64, hocket: &str) -> Option<HocketParts> {
        self.dealt
            .borrow()
            .get(&(scene, hocket.to_string()))
            .cloned()
    }

    pub(crate) fn cache_hocket_parts(&self, scene: i64, hocket: &str, dealt: HocketParts) {
        self.dealt
            .borrow_mut()
            .insert((scene, hocket.to_string()), dealt);
    }

    /// How many chords a track's finished clip holds in a scene, none where it has not finished one.
    pub(crate) fn chord_count(&self, scene: i64, track: &str) -> i64 {
        let counts = self.chord_counts.borrow();
        counts
            .get(&(scene, track.to_string()))
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn cache_chord_count(&self, scene: i64, track: &str, count: i64) {
        self.chord_counts
            .borrow_mut()
            .insert((scene, track.to_string()), count);
    }

    /// The chain a track's clip runs its notes through in a scene, where worked out.
    pub(crate) fn chain(&self, scene: i64, track: &str) -> Option<Rc<Vec<ChainStep>>> {
        let chains = self.chains.borrow();
        chains.get(&(scene, track.to_string())).cloned()
    }

    pub(crate) fn cache_chain(&self, scene: i64, track: &str, chain: Rc<Vec<ChainStep>>) {
        let mut chains = self.chains.borrow_mut();
        chains.insert((scene, track.to_string()), chain);
    }

    /// How long a scene lasts, where worked out.
    pub(crate) fn length(&self, scene: i64) -> Option<Rational> {
        self.lengths.borrow().get(&scene).copied()
    }

    pub(crate) fn cache_length(&self, scene: i64, length: Rational) {
        self.lengths.borrow_mut().insert(scene, length);
    }
}
