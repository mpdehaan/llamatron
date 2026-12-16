// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Realizer's caches for one render, so that nothing is played twice: for the draws, each scene's timeline and the
//! plays that work it out; for the clips, each finished clip and what other clips ask of it. Each cache lives as long
//! as the Realizer, one render, during which the set does not change, so that no entry can go stale.

use std::borrow::Borrow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;

use llamatron_math::{MersenneTwister, Rational};
use llamatron_model::objects::ids::TrackId;

use crate::clip::Clip;
use crate::pattern_player::step_values::PatternSteps;
use crate::realizer::generator_steps::{EndState, GeneratorRunId, GeneratorStep};
use crate::registers::{DrawPositions, StepDrawEvent, Timeline, Values};
use crate::timing::NoteEvent;

/// A clip played to count what its steps draw, with what they draw.
pub(crate) type CountingRun = (Clip, Vec<StepDrawEvent>);

/// What a Hocket deals out in a scene: the notes each track takes, by the track.
pub(crate) type HocketParts = Vec<(TrackId, Vec<NoteEvent>)>;

/// A written scene's number and a track's id: the key of most cache entries.
pub(crate) type SceneTrack = (i64, TrackId);

/// Values by key, each worked out once in a render and read back after: empty at first.
pub(crate) struct Memo<K, V> {
    entries: RefCell<HashMap<K, V>>,
}

impl<K, V> Default for Memo<K, V> {
    fn default() -> Memo<K, V> {
        Memo { entries: RefCell::new(HashMap::new()) }
    }
}

impl<K: Eq + Hash, V: Clone> Memo<K, V> {
    /// The value stored under a key, where one is.
    pub(crate) fn get<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.entries.borrow().get(key).cloned()
    }

    /// Store a value under a key, in place of any before it.
    pub(crate) fn put(&self, key: K, value: V) {
        self.entries.borrow_mut().insert(key, value);
    }

    /// Whether a value is stored under a key.
    pub(crate) fn contains(&self, key: &K) -> bool {
        self.entries.borrow().contains_key(key)
    }

    /// Take out the value stored under a key.
    pub(crate) fn remove(&self, key: &K) {
        self.entries.borrow_mut().remove(key);
    }

    /// Take out every value whose key fails a test.
    pub(crate) fn retain(&self, keep: impl Fn(&K) -> bool) {
        self.entries.borrow_mut().retain(|key, _| keep(key));
    }
}

/// The cache of the patterns: each one's steps as a pass plays them, worked out the first time a pass plays it and
/// shared by every pass after. A set does not change while it is rendered, so that a pattern's values are its name's
/// for the whole render.
#[derive(Default)]
pub(crate) struct PatternCache {
    pub(crate) steps: Memo<String, Rc<PatternSteps>>,
}

/// How a scene still being settled guesses the draws its clips read: as if no other track drew, or from the timeline the
/// last round made.
#[derive(Clone)]
pub(crate) enum Guess {
    Solo { start: Values, draws: Option<Box<DrawPositions>>, chooser: Rc<RefCell<MersenneTwister>> },
    Trial(Rc<Timeline>),
}

/// The cache of the draws: what draws their random values for the whole render, each written scene's
/// timeline of their values, each clip played to count what it draws, how long each clip the draws can cut short lasts,
/// and how a scene still being settled guesses.
pub(crate) struct DrawCache {
    chooser: RefCell<MersenneTwister>,
    pub(crate) timelines: Memo<i64, Rc<Timeline>>,
    pub(crate) counted: Memo<SceneTrack, CountingRun>,
    pub(crate) decided: Memo<SceneTrack, Rational>,
    pub(crate) guesses: Memo<i64, Guess>,
}

impl DrawCache {
    /// An empty cache, the draws' random values drawn by a chooser.
    pub(crate) fn new(chooser: MersenneTwister) -> DrawCache {
        DrawCache {
            chooser: RefCell::new(chooser),
            timelines: Memo::default(),
            counted: Memo::default(),
            decided: Memo::default(),
            guesses: Memo::default(),
        }
    }

    /// A timeline made from a scene's changes, its random values drawn by the render's chooser.
    pub(crate) fn timeline_from(
        &self,
        start: Values,
        changes: &[StepDrawEvent],
        draws: Option<&DrawPositions>,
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

    /// Settle a scene: its clips read a first guess of the draws while the work runs, and the guess is gone once it
    /// ends, whatever it ends with.
    pub(crate) fn with_guess<T>(&self, scene: i64, first: Guess, work: impl FnOnce() -> T) -> T {
        self.guesses.put(scene, first);
        let result = work();
        self.guesses.remove(&scene);
        result
    }
}

/// The cache of the clips: each finished clip, the state each generator left it in, what each Hocket deals
/// out, how many chords each finished clip holds, the generators each clip runs its notes through, and how long each
/// scene lasts; nothing at first.
#[derive(Default)]
pub(crate) struct ClipCache {
    pub(crate) clips: Memo<SceneTrack, Rc<Clip>>,
    pub(crate) end_states: Memo<(i64, TrackId, GeneratorRunId), EndState>,
    pub(crate) dealt: Memo<(i64, String), HocketParts>,
    pub(crate) chord_counts: Memo<SceneTrack, i64>,
    pub(crate) generator_steps: Memo<SceneTrack, Rc<Vec<GeneratorStep>>>,
    pub(crate) lengths: Memo<i64, Rational>,
}
