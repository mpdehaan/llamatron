// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The events Listen's player sends on a plugin's port, set aside to go into the song's engine, which alone plays every
//! plugin, as a MIDI keyboard's notes do (4056 A).

use crate::realtime::backend::BackendSender;
use crate::realtime::player::Sender;
use crate::realtime::timeline::{is_plugin_port, ClipTag, TimelineEvent};

/// One request of a player for the song's engine, its times on the clock of the engine it was made on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RelayedRequest {
    Add(Vec<TimelineEvent>),
    /// Forget a tag's events after a time, those on the plugin's port its events went to.
    Forget {
        tag: ClipTag,
        port: String,
        after: f64,
    },
    StopTag(ClipTag),
    /// Stop these tags as a Stop stops what plays, the channels they used ended where nothing else sounds.
    StopAll(Vec<ClipTag>),
}

/// The requests set aside for the song's engine since last taken, in order, and every tag whose events went there, with
/// the plugin's port they went to.
#[derive(Debug, Default)]
pub(crate) struct Relay {
    requests: Vec<RelayedRequest>,
    tags: Vec<(ClipTag, String)>,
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

    /// Set a tag's events aside, under a tag of Listen's own, so that none is taken for one of the song's clips.
    fn add(&mut self, events: Vec<TimelineEvent>) {
        let mut relayed = events;
        for event in &mut relayed {
            event.tag = ClipTag::from_listen(&event.tag);
            if self.relayed(&event.tag).is_none() {
                self.tags.push((event.tag.clone(), event.port.clone()));
            }
        }
        self.requests.push(RelayedRequest::Add(relayed));
    }

    /// The port a relayed tag's events went to, where any went.
    fn relayed(&self, relayed: &ClipTag) -> Option<&String> {
        self.tags.iter().find(|(tag, _)| tag == relayed).map(|(_, port)| port)
    }

    /// The tag a tag's events went to the song's engine under, where they went there.
    fn relayed_tag(&self, tag: &ClipTag) -> Option<ClipTag> {
        let relayed = ClipTag::from_listen(tag);
        self.relayed(&relayed).is_some().then_some(relayed)
    }
}

/// A sender that sends a player's events on a plugin's port into a relay, where it has one, and every other into the
/// engine's own sender.
pub(crate) struct RelayingSender<'a> {
    pub(crate) own: &'a mut BackendSender,
    pub(crate) relay: Option<&'a mut Relay>,
}

impl Sender for RelayingSender<'_> {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        let Some(relay) = self.relay.as_deref_mut() else {
            return self.own.add(events);
        };
        let (relayed, own): (Vec<TimelineEvent>, Vec<TimelineEvent>) =
            events.into_iter().partition(|event| is_plugin_port(&event.port));
        if !relayed.is_empty() {
            relay.add(relayed);
        }
        self.own.add(own);
    }

    fn forget(&mut self, tag: &ClipTag, after: f64) {
        self.own.forget(tag, after);
        let Some(relay) = self.relay.as_deref_mut() else { return };
        let relayed = ClipTag::from_listen(tag);
        if let Some(port) = relay.relayed(&relayed).cloned() {
            relay.requests.push(RelayedRequest::Forget { tag: relayed, port, after });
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
