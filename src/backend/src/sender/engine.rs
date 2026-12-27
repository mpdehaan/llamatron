// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sender's engine: holds the events still to send, sends each when its time comes, and knows which notes sound, so
//! that stopping anything silences it.
//!
//! Two drivers, as before. Scheduled, where every port takes a moment with each event (CoreMIDI, the built-in synths,
//! FluidSynth): each event is handed to its port HANDING_MARGIN_SECONDS before the sound card's output works its moment
//! out, stamped with that moment, so that it lands on time however late this thread wakes. What is handed can be taken
//! back: a stop or an edit flushes the ports with dropped events, undoes, latest first, what handing every event did to
//! the notes counted as sounding, and hands back the events that are not dropped. One instant is uncertain, an event due
//! within GUARD_SECONDS of a flush: a note off is sent there whether it is dropped or not, since a second one is harmless
//! and a lost one leaves a note stuck. Immediate, elsewhere: each event is sent as its moment comes, the loop sleeping and
//! then spinning up to it.
//!
//! Every event has its play's tag, its scene and track, so that one clip's events can be dropped from a time on. Where
//! several tags sound one note of a channel, as tracks that play one instrument do, it ends with the last of them.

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

    fn key(&self) -> NoteKey {
        (self.port, self.channel, self.number)
    }
}

/// A note's port, by its place, its channel and its number.
type NoteKey = (usize, u8, u8);

/// The tags that sound a note, and how many ends of it wait for the last of them, so that a port is sent an end for
/// each start.
#[derive(Default)]
struct NoteTags {
    tags: Vec<u32>,
    waiting_ends: usize,
}

impl NoteTags {
    /// How many ends its port is sent once its last tag has ended it.
    fn ends_with_last(&self) -> usize {
        self.waiting_ends + 1
    }
}

/// The notes that sound.
#[derive(Default)]
struct SoundingNotes {
    notes: HashMap<NoteKey, NoteTags>,
}

impl SoundingNotes {
    /// Whether a tag sounds a note.
    fn is_sounded_by(&self, key: NoteKey, tag: u32) -> bool {
        self.notes.get(&key).is_some_and(|note| note.tags.contains(&tag))
    }

    /// Whether any tag sounds a note on a port's channel.
    fn is_channel_sounding(&self, (port, channel): (usize, u8)) -> bool {
        self.notes.keys().any(|key| (key.0, key.1) == (port, channel))
    }

    /// A tag starts to sound a note.
    fn start(&mut self, key: NoteKey, tag: u32) {
        let tags = &mut self.notes.entry(key).or_default().tags;
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }

    /// A tag's start of a note is undone.
    fn undo_start(&mut self, key: NoteKey, tag: u32) {
        if let Some(note) = self.notes.get_mut(&key) {
            note.tags.retain(|sounding| *sounding != tag);
            if note.tags.is_empty() {
                self.notes.remove(&key);
            }
        }
    }

    /// A tag sounds a note no more; how many ends its port is sent: none while another tag sounds the note, and with
    /// the last tag's every one that waited for it.
    fn end(&mut self, key: NoteKey, tag: u32) -> usize {
        let Some(note) = self.notes.get_mut(&key) else {
            return 1;
        };
        let was_sounding = note.tags.contains(&tag);
        note.tags.retain(|sounding| *sounding != tag);
        if note.tags.is_empty() {
            let ends = note.ends_with_last();
            self.notes.remove(&key);
            return ends;
        }
        note.waiting_ends += usize::from(was_sounding);
        0
    }

    /// A tag's end of a note, with which its port was sent some ends, is undone.
    fn undo_end(&mut self, key: NoteKey, tag: u32, ends: usize) {
        let note = self.notes.entry(key).or_default();
        note.waiting_ends = match ends {
            0 => note.waiting_ends.saturating_sub(1),
            _ => ends - 1,
        };
        self.start(key, tag);
    }

    /// No tag sounds a note any more.
    fn end_for_all(&mut self, key: NoteKey) {
        self.notes.remove(&key);
    }

    /// The tags that end sound no note any more: the notes that no other tag sounds, each with how many ends its port is
    /// sent.
    fn end_tags(&mut self, ends: impl Fn(u32) -> bool) -> Vec<(NoteKey, usize)> {
        let mut ended = Vec::new();
        self.notes.retain(|key, note| {
            let sounding = note.tags.len();
            note.tags.retain(|tag| !ends(*tag));
            let ending = sounding - note.tags.len();
            note.waiting_ends += ending;
            if note.tags.is_empty() {
                ended.push((*key, note.waiting_ends));
            }
            !note.tags.is_empty()
        });
        ended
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

/// An event handed to its port, with whether its tag sounded its note before it and how many times it was sent, to undo
/// the handing.
struct DeliveredEvent {
    event: TimedEvent,
    was_sounding: bool,
    times_sent: usize,
}

impl DeliveredEvent {
    /// Whether it is due so soon after a moment that its port may have played it already.
    fn is_uncertain(&self, now: f64) -> bool {
        self.event.seconds <= now + GUARD_SECONDS
    }
}

pub struct SenderLoop {
    outputs: Vec<PortOutput>,
    scheduled: bool,
    /// How many seconds ahead of its moment a scheduled event is handed to its port.
    horizon: f64,
    pending: BinaryHeap<QueuedEvent>,
    count: u64,
    started: Option<f64>,
    sounding: SoundingNotes,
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
            sounding: SoundingNotes::default(),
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

    /// Forget a tag's events and silence its sounding notes, but for those that another tag sounds too.
    pub(crate) fn stop_tag(&mut self, tag: u32) {
        if self.scheduled {
            self.take_back(|event| event.tag == tag);
        }
        self.pending.retain(|pending| pending.event.tag != tag);
        self.silence_tags(|sounding| sounding == tag);
    }

    /// Send a note off for each note that only the tags that end sound.
    fn silence_tags(&mut self, ends: impl Fn(u32) -> bool) {
        for (key, ends) in self.sounding.end_tags(ends) {
            self.send_ends(key, ends);
        }
    }

    /// Send a note some ends.
    fn send_ends(&mut self, (port, channel, number): NoteKey, ends: usize) {
        for _ in 0..ends {
            self.outputs[port].send(&[NOTE_OFF | channel, number, NO_VELOCITY]);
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
        self.silence_tags(|tag| !is_kept(tag));
        let used = std::mem::take(&mut self.channels_used);
        for (port, channel) in used {
            if self.sounding.is_channel_sounding((port, channel)) {
                continue;
            }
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
                self.sounding.end_for_all((*port, *channel, number));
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
            let at = self.started.unwrap_or(0.0) + event.seconds;
            for _ in 0..self.hand(event) {
                self.outputs[event.port].send_event_at(&event, at);
            }
            return;
        }
        self.channels_used.insert((event.port, event.channel));
        for _ in 0..self.note_sounding(&event) {
            self.outputs[event.port].send_event(&event);
        }
    }

    /// Count a scheduled event as handed to its port; how many times it is sent there.
    fn hand(&mut self, event: TimedEvent) -> usize {
        let was_sounding = self.sounding.is_sounded_by(event.key(), event.tag);
        let times_sent = self.note_sounding(&event);
        self.handed.push(DeliveredEvent { event, was_sounding, times_sent });
        times_sent
    }

    /// Count a note that an event starts or ends for its tag; how many times the event is sent: once, but the end of a
    /// note as many times as the note's end is.
    fn note_sounding(&mut self, event: &TimedEvent) -> usize {
        match event.kind {
            NOTE_ON => self.sounding.start(event.key(), event.tag),
            NOTE_OFF => return self.sounding.end(event.key(), event.tag),
            _ => {}
        }
        1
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

    /// Flush the ports with a handed event dropped, undo what handing every event did to the notes sounding, and hand
    /// back those not dropped, which are sent as the notes sounding without the dropped ones ask.
    fn take_back(&mut self, drops: impl Fn(&TimedEvent) -> bool) {
        let now = self.elapsed();
        self.let_go_before(now);
        if !self.handed.iter().any(|handed| drops(&handed.event)) {
            return;
        }
        let handed = std::mem::take(&mut self.handed);
        for undone in handed.iter().rev() {
            self.undo(undone);
        }
        let (dropped, kept): (Vec<DeliveredEvent>, Vec<DeliveredEvent>) =
            handed.into_iter().partition(|handed| drops(&handed.event));
        let ports: BTreeSet<usize> = dropped.iter().map(|handed| handed.event.port).collect();
        for port in &ports {
            self.outputs[*port].flush();
        }
        let started = self.started.unwrap_or(0.0);
        for again in kept {
            let event = again.event;
            let times_sent = self.hand(event);
            let is_flushed = !again.is_uncertain(now) || event.kind == NOTE_OFF;
            if is_flushed && ports.contains(&event.port) {
                for _ in 0..times_sent {
                    self.outputs[event.port].send_event_at(&event, started + event.seconds);
                }
            }
        }
        for uncertain in dropped.iter().filter(|dropped| dropped.is_uncertain(now)) {
            self.end_uncertain_note(&uncertain.event);
        }
    }

    /// Undo what handing an event did to the notes sounding.
    fn undo(&mut self, handed: &DeliveredEvent) {
        let DeliveredEvent { event, was_sounding, times_sent } = handed;
        match (event.kind, was_sounding) {
            (NOTE_ON, false) => self.sounding.undo_start(event.key(), event.tag),
            (NOTE_OFF, true) => self.sounding.undo_end(event.key(), event.tag, *times_sent),
            _ => {}
        }
    }

    /// End the note that a dropped event of the uncertain instant starts or ends, where no other tag sounds it.
    fn end_uncertain_note(&mut self, event: &TimedEvent) {
        if !matches!(event.kind, NOTE_ON | NOTE_OFF) {
            return;
        }
        let ends = self.sounding.end(event.key(), event.tag);
        self.send_ends(event.key(), ends);
    }
}
