// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The events a sender was given to send, less those it was told to forget before their moment, for a test of what is
//! heard of something played.

use llamatron_backend::built_in_event::BuiltInEvent;
use llamatron_backend::protocol::offline::ScheduledNote;

use crate::realtime::timeline::{ClipTag, TimelineEvent};
use crate::realtime::transport::built_in_place;

/// Every event given to a sender and not forgotten since, in the order given.
#[derive(Debug, Default)]
pub(crate) struct SentEvents {
    events: Vec<TimelineEvent>,
}

impl SentEvents {
    /// Take the events the sender is given now, those whose moment has passed as sent now.
    pub(crate) fn add(&mut self, events: &[TimelineEvent], now: f64) {
        let sent = |event: &TimelineEvent| TimelineEvent {
            seconds: event.seconds.max(now),
            ..event.clone()
        };
        self.events.extend(events.iter().map(sent));
    }

    /// Forget a tag's events from a moment on.
    pub(crate) fn forget(&mut self, tag: &ClipTag, after: f64) {
        self.events.retain(|event| event.tag != *tag || event.seconds < after);
    }

    /// Forget every event still to come at a moment.
    pub(crate) fn forget_all(&mut self, now: f64) {
        self.events.retain(|event| event.seconds <= now);
    }

    /// The events sent to built-in instruments, in the order given, as the offline renderer takes them.
    pub(crate) fn to_scheduled_notes(&self) -> Vec<ScheduledNote> {
        let scheduled = |event: &TimelineEvent| {
            let instrument = built_in_place(&event.port, event.channel)?;
            let (kind, number, value) = (event.kind as u8, event.number as u8, event.value as u8);
            let BuiltInEvent { kind, pitch, velocity } =
                BuiltInEvent::from_midi(kind, number, value)?;
            let (seconds, details) = (event.seconds, event.details);
            Some(ScheduledNote { seconds, kind, instrument, pitch, velocity, details })
        };
        self.events.iter().filter_map(scheduled).collect()
    }

    /// The events, in the order given.
    pub(crate) fn as_slice(&self) -> &[TimelineEvent] {
        &self.events
    }
}
