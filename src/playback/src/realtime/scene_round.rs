// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One time round a scene: each clip's events and the patterns it played, with how far these are in their step orders as
//! the round starts and as it ends, where the next round of a looping scene goes on.

use std::collections::HashMap;

use llamatron_engine::order::OrderPlaces;
use llamatron_engine::pattern_plays::PatternPlays;
use llamatron_model::objects::ids::TrackId;

use crate::realtime::timeline::{ClipTag, TimelineEvent, NOTE_OFF, NOTE_ON};

/// A clip's events played again from a moment: the moment, in seconds, their tag, and the moment before which they are
/// left out.
#[derive(Clone, Copy)]
pub(crate) struct Replay<'t> {
    pub(crate) start: f64,
    pub(crate) tag: &'t ClipTag,
    pub(crate) after: f64,
}

/// How far the patterns of each track of a scene are in their step orders.
pub(crate) type TrackPlaces = HashMap<TrackId, OrderPlaces>;

/// One time round a scene, every repeat of it.
#[derive(Debug)]
pub(crate) struct SceneRound {
    starts: TrackPlaces,
    ends: TrackPlaces,
    events: HashMap<TrackId, Vec<TimelineEvent>>,
    /// Where each pattern played in each row's clip, and the steps it played.
    plays: HashMap<(usize, TrackId), PatternPlays>,
}

impl SceneRound {
    /// A round in which nothing plays yet, from where the patterns are in their step orders.
    pub(crate) fn new(starts: TrackPlaces) -> SceneRound {
        let ends = starts.clone();
        SceneRound { starts, ends, events: HashMap::new(), plays: HashMap::new() }
    }

    /// Add what a track's clip played in the scene's next row.
    pub(crate) fn add_plays(&mut self, row: usize, track: TrackId, plays: &PatternPlays) {
        let end = self.ends.remove(&track).unwrap_or_default().after(plays);
        self.ends.insert(track, end);
        self.plays.insert((row, track), plays.clone());
    }

    /// Add a track's events after those it has.
    pub(crate) fn add_events(&mut self, track: TrackId, events: Vec<TimelineEvent>) {
        self.events.entry(track).or_default().extend(events);
    }

    pub(crate) fn starts(&self) -> &TrackPlaces {
        &self.starts
    }

    /// Where the round starts on the tracks that replace its own after an edit, a track that has gone left out.
    pub(crate) fn starts_on_tracks(
        &self,
        track_map: &dyn Fn(TrackId) -> Option<TrackId>,
    ) -> TrackPlaces {
        let moved =
            |(track, places): (&TrackId, &OrderPlaces)| Some((track_map(*track)?, places.clone()));
        self.starts.iter().filter_map(moved).collect()
    }

    /// Where the patterns are in their step orders as the round after this one starts.
    pub(crate) fn next_starts(&self) -> TrackPlaces {
        let next =
            |(track, places): (&TrackId, &OrderPlaces)| (*track, places.clone().in_next_round());
        self.ends.iter().map(next).collect()
    }

    /// A clip's events in time order, counted from its scene's start, tagged with play 0.
    pub(crate) fn events(&self, track: TrackId) -> &[TimelineEvent] {
        self.events.get(&track).map_or(&[], Vec::as_slice)
    }

    /// What a track's clip played in a row of the scene; none where it has no clip.
    pub(crate) fn plays(&self, row: usize, track: TrackId) -> Option<&PatternPlays> {
        self.plays.get(&(row, track))
    }

    /// A clip's events as a replay plays them, for a clip whose notes change while it plays: at its after the program and
    /// the value of each controller sent last before it, such as a fade's gain and the tempo, then the events from it on,
    /// without the note offs of notes that started before it.
    pub(crate) fn events_from(&self, track: TrackId, replay: Replay<'_>) -> Vec<TimelineEvent> {
        let Replay { start, tag, after } = replay;
        let moved_to = |event: &TimelineEvent, seconds: f64| TimelineEvent {
            seconds,
            tag: tag.clone(),
            ..event.clone()
        };
        let mut values: Vec<TimelineEvent> = Vec::new();
        let mut events = Vec::new();
        let mut started_before: Vec<(String, i64, i64)> = Vec::new();
        for event in self.events(track) {
            let seconds = start + event.seconds;
            let key = (event.port.clone(), event.channel, event.number);
            if seconds < after {
                if event.kind == NOTE_ON {
                    started_before.push(key);
                } else if event.kind == NOTE_OFF {
                    started_before.retain(|held| *held != key);
                } else if event.sets_a_value() {
                    values.retain(|value| !value.sets_the_same(event));
                    values.push(moved_to(event, after));
                }
                continue;
            }
            if event.kind == NOTE_OFF && started_before.contains(&key) {
                started_before.retain(|held| *held != key);
                continue;
            }
            events.push(moved_to(event, seconds));
        }
        values.extend(events);
        values
    }
}
