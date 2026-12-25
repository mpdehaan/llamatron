// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The events Listen's player sends while Listen plays an instrument that only the song's engine plays whole, set aside
//! to go into the song's engine, which alone plays every plugin, synth or effect, as a MIDI keyboard's notes do (4056 A,
//! 4271).

use crate::realtime::backend::BackendSender;
use crate::realtime::player::Sender;
use crate::realtime::timeline::{ClipTag, TimelineEvent, TrackOutput};

/// The port and channel a relayed tag's events went to, which the song's engine plays through one track's route.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RelayedRoute {
    pub(crate) port: String,
    pub(crate) channel: i64,
}

impl RelayedRoute {
    /// The port and channel an event goes to.
    pub(crate) fn of(event: &TimelineEvent) -> RelayedRoute {
        RelayedRoute { port: event.port.clone(), channel: event.channel }
    }

    /// The port and channel of a track's route.
    pub(crate) fn from_output(route: &TrackOutput) -> RelayedRoute {
        RelayedRoute { port: route.port.clone(), channel: route.channel }
    }
}

/// One request of a player for the song's engine, its times on the clock of the engine it was made on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RelayedRequest {
    Add(Vec<TimelineEvent>),
    /// Forget a tag's events after a time, those on the route its events went to.
    Forget {
        tag: ClipTag,
        route: RelayedRoute,
        after: f64,
    },
    StopTag(ClipTag),
    /// Stop these tags as a Stop stops what plays, the channels they used ended where nothing else sounds.
    StopAll(Vec<ClipTag>),
}

/// The requests set aside for the song's engine since last taken, in order, every tag whose events went there with the
/// route they went to, and the route of the song's engine the events added now go to, where they go there.
#[derive(Debug, Default)]
pub(crate) struct Relay {
    requests: Vec<RelayedRequest>,
    tags: Vec<(ClipTag, RelayedRoute)>,
    onto: Option<RelayedRoute>,
}

/// The requests taken from a relay, with the time on the clock of the engine they were made on as they were taken.
#[derive(Debug)]
pub(crate) struct RelayedRequests {
    pub(crate) requests: Vec<RelayedRequest>,
    pub(crate) now: f64,
}

impl Relay {
    /// Take the requests set aside, the clock of the engine they were made on reading now; none where there are none.
    pub(crate) fn take(&mut self, now: f64) -> Option<RelayedRequests> {
        let requests = std::mem::take(&mut self.requests);
        (!requests.is_empty()).then_some(RelayedRequests { requests, now })
    }

    /// Set every event added from now on aside for the song's engine, on the route that engine plays the instrument
    /// through, or with none send it into the engine's own sender; a tag whose events went to the song's engine is
    /// stopped and forgotten there either way.
    pub(crate) fn relay_events(&mut self, onto: Option<RelayedRoute>) {
        self.onto = onto;
    }

    /// Whether the events added now go to the song's engine.
    pub(crate) fn is_relaying(&self) -> bool {
        self.onto.is_some()
    }

    /// Set a tag's events aside, under a tag of Listen's own, so that none is taken for one of the song's clips, each
    /// moved to the route the song's engine plays the instrument through, which Listen's own engine numbers apart.
    fn add(&mut self, events: Vec<TimelineEvent>) {
        let Some(onto) = self.onto.clone() else { return };
        let mut relayed = events;
        for event in &mut relayed {
            event.tag = ClipTag::from_listen(&event.tag);
            (event.port, event.channel) = (onto.port.clone(), onto.channel);
            if self.relayed(&event.tag).is_none() {
                self.tags.push((event.tag.clone(), RelayedRoute::of(event)));
            }
        }
        self.requests.push(RelayedRequest::Add(relayed));
    }

    /// The route a relayed tag's events went to, where any went.
    fn relayed(&self, relayed: &ClipTag) -> Option<&RelayedRoute> {
        self.tags.iter().find(|(tag, _)| tag == relayed).map(|(_, route)| route)
    }

    /// The tag a tag's events went to the song's engine under, where they went there.
    fn relayed_tag(&self, tag: &ClipTag) -> Option<ClipTag> {
        let relayed = ClipTag::from_listen(tag);
        self.relayed(&relayed).is_some().then_some(relayed)
    }
}

/// A sender that sends a player's events into a relay, where it has one that relays now, and else into the engine's
/// own sender.
pub(crate) struct RelayingSender<'a> {
    pub(crate) own: &'a mut BackendSender,
    pub(crate) relay: Option<&'a mut Relay>,
}

impl Sender for RelayingSender<'_> {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        match self.relay.as_deref_mut() {
            Some(relay) if relay.is_relaying() && !events.is_empty() => relay.add(events),
            _ => self.own.add(events),
        }
    }

    fn forget(&mut self, tag: &ClipTag, after: f64) {
        self.own.forget(tag, after);
        let Some(relay) = self.relay.as_deref_mut() else { return };
        let relayed = ClipTag::from_listen(tag);
        if let Some(route) = relay.relayed(&relayed).cloned() {
            relay.requests.push(RelayedRequest::Forget { tag: relayed, route, after });
        }
    }

    fn stop_tag(&mut self, tag: &ClipTag) {
        self.own.stop_tag(tag);
        let Some(relay) = self.relay.as_deref_mut() else { return };
        if let Some(tag) = relay.relayed_tag(tag) {
            relay.requests.push(RelayedRequest::StopTag(tag));
        }
    }

    fn stop_all(&mut self) {
        self.own.stop_all();
        let Some(relay) = self.relay.as_deref_mut() else { return };
        let stopped: Vec<ClipTag> =
            std::mem::take(&mut relay.tags).into_iter().map(|(tag, _)| tag).collect();
        if !stopped.is_empty() {
            relay.requests.push(RelayedRequest::StopAll(stopped));
        }
    }
}
