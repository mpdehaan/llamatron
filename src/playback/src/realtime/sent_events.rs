// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The events a sender was given to send, less those it was told to forget before their moment, for a test of what is
//! heard of something played.

use crate::realtime::timeline::{ClipTag, TimelineEvent};

/// Every event given to a sender and not forgotten since, in the order given.
#[derive(Debug, Default)]
pub(crate) struct SentEvents {
    events: Vec<TimelineEvent>,
}

impl SentEvents {
    /// Take the events the sender is given.
    pub(crate) fn add(&mut self, events: &[TimelineEvent]) {
        self.events.extend_from_slice(events);
    }

    /// Forget a tag's events from a moment on.
    pub(crate) fn forget(&mut self, tag: &ClipTag, after: f64) {
        self.events.retain(|event| event.tag != *tag || event.seconds < after);
    }

    /// Forget every event still to come at a moment.
    pub(crate) fn forget_all(&mut self, now: f64) {
        self.events.retain(|event| event.seconds <= now);
    }

    /// The events, in the order given.
    pub(crate) fn as_slice(&self) -> &[TimelineEvent] {
        &self.events
    }
}
