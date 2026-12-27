// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sender's engine: holds the events still to send, sends each when its time comes, and knows which notes sound, so
//! that stopping anything silences it.
//!
//! Two drivers, as before. Scheduled, where every port takes a moment with each event (CoreMIDI, the built-in synths,
//! FluidSynth): each event is handed to its port HANDING_MARGIN_SECONDS before the sound card's output works its moment
//! out, stamped with that moment, so that it lands on time however late this thread wakes. What is handed can be taken
//! back: a stop or an edit flushes the ports holding dropped events, hands back what they keep, and undoes, latest first,
//! what handing the dropped ones did to the notes counted as sounding. One instant is uncertain, an event due within
//! GUARD_SECONDS of a flush: a note off is sent there kept or forgotten, since a second one is harmless and a lost one
//! leaves a note stuck. Immediate, elsewhere: each event is sent as its moment comes, the loop sleeping and then spinning
//! up to it.
//!
//! Every event carries its play's tag, its scene and track, so that one clip's events can be dropped from a time on.

use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap, HashMap};

use llamatron_midi::{CONTROL_CHANGE, ENDING_CONTROLS, NOTE_OFF, NOTE_ON, PROGRAM_CHANGE};
use llamatron_synthesis::dsp::HIGHEST_NOTE;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::audio::clock;
use crate::constants::wire::NO_VELOCITY;
use crate::engine::recording::RecordingTap;
use crate::instant_place::InstantPlace;
use crate::protocol::live::SendTiming;
use crate::sender::outputs::PortOutput;

/// How long before the sound of a moment is worked out its events are handed to their ports.
const HANDING_MARGIN_SECONDS: f64 = 0.1;
const GUARD_SECONDS: f64 = 0.001;

/// The most bytes an event is sent as, and the bytes of a program change, which has no value.
const MOST_BYTES: usize = 3;
const PROGRAM_CHANGE_BYTES: usize = 2;

/// An event's bytes as they are sent: held in place, with how many of them count, so that sending an event asks the
/// heap for nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EventBytes {
    bytes: [u8; MOST_BYTES],
    count: usize,
}

impl EventBytes {
    /// The bytes that count, in the order they are sent.
    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.count]
    }
}

/// One event: its seconds on the timeline, its play's tag, its port's place, its channel, kind, number and value, and
/// what a note carries to a built-in synth, which no MIDI message holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedEvent {
    pub seconds: f64,
    pub tag: u32,
    pub port: usize,
    pub channel: u8,
    pub kind: u8,
    pub number: u8,
    pub value: u8,
    pub details: NoteDetails,
}

impl TimedEvent {
    /// The event's bytes: two for a program change, which has no value, three for the rest.
    pub(crate) fn data(&self) -> EventBytes {
        let count = if self.kind == PROGRAM_CHANGE { PROGRAM_CHANGE_BYTES } else { MOST_BYTES };
        EventBytes { bytes: [self.kind | self.channel, self.number, self.value], count }
    }

    fn key(&self) -> (usize, u8, u8) {
        (self.port, self.channel, self.number)
    }
}

struct QueuedEvent {
    place: InstantPlace,
    count: u64,
    event: TimedEvent,
}

impl QueuedEvent {
    fn key(&self) -> (f64, InstantPlace, u64) {
        (self.event.seconds, self.place, self.count)
    }
}

impl PartialEq for QueuedEvent {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for QueuedEvent {}

impl PartialOrd for QueuedEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueuedEvent {
    // Reversed, so that the heap's top is the next event to send.
    fn cmp(&self, other: &Self) -> Ordering {
        let (mine, theirs) = (self.key(), other.key());
        theirs.0.total_cmp(&mine.0).then(theirs.1.cmp(&mine.1)).then(theirs.2.cmp(&mine.2))
    }
}

/// An event handed to its port, with the tag that sounded on its note before it, to undo the handing.
struct DeliveredEvent {
    event: TimedEvent,
    before: Option<u32>,
}

pub struct SenderLoop {
    outputs: Vec<PortOutput>,
    scheduled: bool,
    /// How many seconds ahead of its moment a scheduled event is handed to its port.
    horizon: f64,
    pending: BinaryHeap<QueuedEvent>,
    count: u64,
    started: Option<f64>,
    sounding: HashMap<(usize, u8, u8), u32>,
    channels_used: BTreeSet<(usize, u8)>,
    handed: Vec<DeliveredEvent>,
    heard_channels: BTreeSet<(usize, u8)>,
}

impl SenderLoop {
    /// An engine sending through its outputs, each event stamped ahead of its time or sent at its moment; delay is how
    /// many seconds before a moment is heard the sound card's output works its sound out.
    pub(crate) fn new(outputs: Vec<PortOutput>, timing: SendTiming, delay: f64) -> SenderLoop {
        SenderLoop {
            outputs,
            scheduled: timing != SendTiming::Immediate,
            horizon: delay + HANDING_MARGIN_SECONDS,
            pending: BinaryHeap::new(),
            count: 0,
            started: None,
            sounding: HashMap::new(),
            channels_used: BTreeSet::new(),
            handed: Vec::new(),
            heard_channels: BTreeSet::new(),
        }
    }

    /// Take a reading of the clock as the timeline's zero.
    pub(crate) fn start(&mut self, at: f64) {
        self.started = Some(at);
    }

    /// Record what a tap is on from a moment on the timeline on, or nothing.
    pub(crate) fn record(&self, start: f64, tap: Option<Box<RecordingTap>>) {
        let at = self.started.unwrap_or_else(clock::now) + start;
        if let Some(shared) = self.outputs.iter().find_map(PortOutput::shared) {
            shared.record(at, tap);
        }
    }

    pub(crate) fn is_started(&self) -> bool {
        self.started.is_some()
    }

    /// How many seconds the timeline has run.
    pub(crate) fn elapsed(&self) -> f64 {
        clock::now() - self.started.unwrap_or_else(clock::now)
    }

    /// Queue events, in any order, to be sent at their seconds.
    pub(crate) fn add(&mut self, events: Vec<TimedEvent>) {
        for event in events {
            self.count += 1;
            let place = InstantPlace::from_midi(event.kind, event.number);
            self.pending.push(QueuedEvent { place, count: self.count, event });
        }
    }

    fn next_due(&self) -> Option<f64> {
        self.pending.peek().map(|pending| pending.event.seconds)
    }

    /// When the loop next has something to do: the next event's moment, or the horizon before it when scheduled.
    pub(crate) fn next_action(&self) -> Option<f64> {
        let due = self.next_due()?;
        if self.scheduled {
            return Some(due - self.horizon);
        }
        Some(due)
    }

    /// Whether the loop spins up to the next action, for an event sent the moment it is due.
    pub(crate) fn spins(&self) -> bool {
        !self.scheduled
    }

    /// Send, or hand, every event whose time has come.
    pub(crate) fn send_due(&mut self) {
        let now = self.elapsed();
        if !self.scheduled {
            self.send_until(now);
            return;
        }
        if self.handed.first().is_some_and(|handed| handed.event.seconds < now - GUARD_SECONDS) {
            self.let_go_before(now);
        }
        self.send_until(now + self.horizon);
    }

    fn send_until(&mut self, seconds: f64) {
        while self.pending.peek().is_some_and(|pending| pending.event.seconds <= seconds) {
            let Some(pending) = self.pending.pop() else {
                break;
            };
            self.send(pending.event);
        }
    }

    /// Forget a tag's queued events from a time on, leaving what sounds alone.
    pub(crate) fn forget(&mut self, tag: u32, after: f64) {
        self.pending
            .retain(|pending| !(pending.event.tag == tag && pending.event.seconds >= after));
        if self.scheduled {
            self.take_back(|event| event.tag == tag && event.seconds >= after);
        }
    }

    /// Forget a tag's events and silence its sounding notes.
    pub(crate) fn stop_tag(&mut self, tag: u32) {
        if self.scheduled {
            self.take_back(|event| event.tag == tag);
        }
        self.pending.retain(|pending| pending.event.tag != tag);
        let keys: Vec<(usize, u8, u8)> = self
            .sounding
            .iter()
            .filter(|(_, sounding)| **sounding == tag)
            .map(|(key, _)| *key)
            .collect();
        for key in keys {
            self.note_off(key);
        }
    }

    /// Forget everything but the events of the tags kept, silence every sounding note but theirs, send all notes off
    /// and all sound off on every channel used where none of their notes sounds (4055 A), and return every fade's gain
    /// to full.
    pub(crate) fn stop_all(&mut self, kept: &[u32]) {
        let is_kept = |tag: u32| kept.contains(&tag);
        if self.scheduled {
            let now = self.elapsed();
            self.let_go_before(now);
            let handed_channels: BTreeSet<(usize, u8)> = self
                .handed
                .iter()
                .filter(|handed| handed.event.seconds <= now)
                .map(|handed| (handed.event.port, handed.event.channel))
                .collect();
            self.channels_used = self.heard_channels.union(&handed_channels).copied().collect();
            self.take_back(|event| !is_kept(event.tag));
            self.heard_channels.clear();
        }
        self.pending.retain(|pending| is_kept(pending.event.tag));
        let ended: Vec<(usize, u8, u8)> =
            self.sounding.iter().filter(|(_, tag)| !is_kept(**tag)).map(|(key, _)| *key).collect();
        for key in ended {
            self.note_off(key);
        }
        let still_sounding: BTreeSet<(usize, u8)> =
            self.sounding.keys().map(|(port, channel, _)| (*port, *channel)).collect();
        let used = std::mem::take(&mut self.channels_used);
        for (port, channel) in used.into_iter().filter(|place| !still_sounding.contains(place)) {
            for number in ENDING_CONTROLS {
                self.outputs[port].send(&[CONTROL_CHANGE | channel, number, 0]);
            }
        }
        self.return_gains_to_full();
    }

    /// Return every fade's gain to full on every port that has them.
    fn return_gains_to_full(&mut self) {
        for output in &mut self.outputs {
            output.return_gains_to_full();
        }
    }

    /// The emergency stop: a note off for every note, then all notes off and all sound off, on each (port, channel), and
    /// every built-in and FluidSynth voice stopped, an output the safety guard muted sounding again.
    pub(crate) fn silence(&mut self, channels: &[(usize, u8)]) {
        for output in &mut self.outputs {
            output.silence_voices();
        }
        for (port, channel) in channels {
            if *port >= self.outputs.len() {
                continue;
            }
            for number in 0..=HIGHEST_NOTE {
                self.sounding.remove(&(*port, *channel, number));
                self.outputs[*port].send(&[NOTE_OFF | channel, number, NO_VELOCITY]);
            }
            for number in ENDING_CONTROLS {
                self.outputs[*port].send(&[CONTROL_CHANGE | channel, number, 0]);
            }
        }
        if self.scheduled {
            let now = self.elapsed();
            let later: Vec<TimedEvent> = self
                .handed
                .iter()
                .filter(|handed| {
                    handed.event.seconds > now
                        && channels.contains(&(handed.event.port, handed.event.channel))
                })
                .map(|handed| handed.event)
                .collect();
            for event in later {
                self.note_sounding(&event);
            }
        }
    }

    /// Stop everything and close the outputs.
    pub(crate) fn close(&mut self) {
        self.stop_all(&[]);
        for output in self.outputs.iter_mut() {
            output.close();
        }
    }

    /// What each recording output was given, in the order of the ports: every (seconds, bytes).
    pub(crate) fn recordings(&self) -> Vec<Vec<(f64, Vec<u8>)>> {
        self.outputs.iter().map(PortOutput::recorded).collect()
    }

    fn send(&mut self, event: TimedEvent) {
        if self.scheduled {
            self.handed
                .push(DeliveredEvent { event, before: self.sounding.get(&event.key()).copied() });
            self.note_sounding(&event);
            let at = self.started.unwrap_or(0.0) + event.seconds;
            self.outputs[event.port].send_event_at(&event, at);
            return;
        }
        self.note_sounding(&event);
        self.channels_used.insert((event.port, event.channel));
        self.outputs[event.port].send_event(&event);
    }

    fn note_sounding(&mut self, event: &TimedEvent) {
        if event.kind == NOTE_ON {
            self.sounding.insert(event.key(), event.tag);
        } else if event.kind == NOTE_OFF {
            self.sounding.remove(&event.key());
        }
    }

    fn note_off(&mut self, key: (usize, u8, u8)) {
        let (port, channel, number) = key;
        self.sounding.remove(&key);
        self.outputs[port].send(&[NOTE_OFF | channel, number, NO_VELOCITY]);
    }

    /// Let go of the handed events that have surely gone out, those due more than GUARD_SECONDS before now.
    fn let_go_before(&mut self, now: f64) {
        let mut kept = Vec::with_capacity(self.handed.len());
        for handed in self.handed.drain(..) {
            if handed.event.seconds >= now - GUARD_SECONDS {
                kept.push(handed);
            } else {
                self.heard_channels.insert((handed.event.port, handed.event.channel));
            }
        }
        self.handed = kept;
    }

    /// Flush the ports holding a handed event dropped, hand back again what is kept there, and undo, latest first, what
    /// handing the dropped events did.
    fn take_back(&mut self, drops: impl Fn(&TimedEvent) -> bool) {
        let now = self.elapsed();
        self.let_go_before(now);
        let (dropped, kept): (Vec<DeliveredEvent>, Vec<DeliveredEvent>) =
            self.handed.drain(..).partition(|handed| drops(&handed.event));
        self.handed = kept;
        if dropped.is_empty() {
            return;
        }
        let ports: BTreeSet<usize> = dropped.iter().map(|handed| handed.event.port).collect();
        for port in &ports {
            self.outputs[*port].flush();
        }
        let started = self.started.unwrap_or(0.0);
        for handed in &self.handed {
            let event = handed.event;
            if ports.contains(&event.port)
                && (event.seconds > now + GUARD_SECONDS || event.kind == NOTE_OFF)
            {
                let at = started + event.seconds;
                self.outputs[event.port].send_event_at(&event, at);
            }
        }
        for handed in dropped.iter().rev() {
            self.undo(handed, now);
        }
    }

    /// Undo what handing a dropped event did to the notes sounding, and send a note off for a note on or off of the
    /// uncertain instant.
    fn undo(&mut self, handed: &DeliveredEvent, now: f64) {
        let event = handed.event;
        let key = event.key();
        // A forgotten note on that still counts as sounding, or a forgotten note off whose note no longer does and whose moment
        // is surely still to come, gives the note back the tag it had before.
        let started_it = event.kind == NOTE_ON && self.sounding.get(&key) == Some(&event.tag);
        let ended_it = event.kind == NOTE_OFF
            && !self.sounding.contains_key(&key)
            && event.seconds > now + GUARD_SECONDS;
        if started_it || ended_it {
            self.restore_sounding(key, handed.before);
        }
        if (event.kind == NOTE_ON || event.kind == NOTE_OFF) && event.seconds <= now + GUARD_SECONDS
        {
            self.outputs[event.port].send(&[NOTE_OFF | event.channel, event.number, NO_VELOCITY]);
        }
    }

    fn restore_sounding(&mut self, key: (usize, u8, u8), tag: Option<u32>) {
        match tag {
            Some(tag) => {
                self.sounding.insert(key, tag);
            }
            None => {
                self.sounding.remove(&key);
            }
        }
    }
}
