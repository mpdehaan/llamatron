// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ports the sender sends through, each taking an event now or stamped with a moment ahead, and taking back what it
//! holds whose moment has not come:
//!
//! - Recording: keeps every message with its moment, for the tests and the recorders, as a recording
//!   outputs do; the scheduled kind forgets on a flush what was still to come.
//! - Built in: sixteen built-in instruments a port, one a channel, played by the daemon's own engine; a note's moment
//!   reaches the engine less the delay every instrument is held back by, since the timeline starts that delay later.
//! - Outside: FluidSynth's MIDI, or a plugin's, played by the daemon's own engine, likewise.
//! - CoreMIDI, on macOS: a destination of the computer's, each event stamped with the moment CoreMIDI delivers it; taken
//!   back by giving the port up and opening another, never by CoreMIDI's own flush, which reaches another program's
//!   destination as a system reset.
//! - midir, elsewhere: a destination sent each event as its moment comes.

use std::sync::{Arc, Mutex};

use llamatron_midi::{CHANNEL_MASK, KIND_MASK};
use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::audio::clock;
use crate::audio::player::{self, AudioCommand, Commands};
use crate::built_in_event::BuiltInEvent;
use crate::constants::wire::{event, INSTRUMENTS_PER_PORT};
use crate::daemon::{DrumHitRequest, HitStore};
use crate::engine::recording::RecordingTap;
use crate::engine::MidiTarget;
#[cfg(any(test, feature = "testing"))]
use crate::input::testing;
use crate::sender::engine::TimedEvent;

const MIDI_BYTES: usize = 3;

/// What a built-in or FluidSynth port shares with the rest of the daemon: the player and the drums' hits.
#[derive(Clone)]
pub struct Shared {
    pub commands: Commands,
    pub hits: Arc<Mutex<HitStore>>,
    pub delay: f64,
    pub rate: f64,
}

impl Shared {
    fn send(&self, command: AudioCommand) {
        player::send(&self.commands, command);
    }

    /// Record what a tap is on from the moment heard at a reading of the clock, or nothing.
    pub(crate) fn record(&self, at: f64, tap: Option<Box<RecordingTap>>) {
        self.send(AudioCommand::Record { when: at - self.delay, tap });
    }

    fn forget_after(&self) -> f64 {
        clock::now() - self.delay
    }

    /// The samples a drum's hit plays for a note struck; none for an instrument with no drums, or where the store is
    /// out of reach.
    fn drum_hit(&self, struck: &DrumHitRequest) -> Option<HitSamples> {
        self.hits.lock().ok().and_then(|mut hits| hits.hit(struck, self.rate))
    }
}

/// What a port that only records was given: its name, each message with its moment, and whether a message is given ahead of
/// its moment.
pub struct RecordedPort {
    /// The name by which a stand-in synth of a test hears it.
    #[cfg(any(test, feature = "testing"))]
    name: String,
    sent: Vec<(f64, Vec<u8>)>,
    scheduled: bool,
}

impl RecordedPort {
    pub(crate) fn new(name: &str, scheduled: bool) -> RecordedPort {
        #[cfg(not(any(test, feature = "testing")))]
        let _ = name;
        RecordedPort {
            #[cfg(any(test, feature = "testing"))]
            name: name.to_string(),
            sent: Vec::new(),
            scheduled,
        }
    }

    /// Record a message at its moment, or now where that has passed or messages are sent as they come.
    fn record(&mut self, data: &[u8], at: f64) {
        let now = clock::now();
        let moment = if self.scheduled { at.max(now) } else { now };
        #[cfg(any(test, feature = "testing"))]
        testing::hear(&self.name, moment, data);
        self.sent.push((moment, data.to_vec()));
    }

    /// Forget each message whose moment has not come.
    fn forget_coming(&mut self) {
        let now = clock::now();
        #[cfg(any(test, feature = "testing"))]
        testing::forget_after(&self.name, now);
        self.sent.retain(|(moment, _)| *moment <= now);
    }
}

pub enum PortOutput {
    Recording(RecordedPort),
    BuiltIn {
        first: usize,
        shared: Shared,
    },
    /// FluidSynth, a plugin, or a sound input's fades: MIDI played by the daemon's own engine.
    Outside {
        target: MidiTarget,
        shared: Shared,
    },
    #[cfg(target_os = "macos")]
    CoreMidi(crate::sender::coremidi::CoreMidiOutput),
    #[cfg(not(target_os = "macos"))]
    Midir(midir::MidiOutputConnection),
}

impl PortOutput {
    /// Send a message now.
    pub fn send(&mut self, data: &[u8]) {
        match self {
            #[cfg(target_os = "macos")]
            PortOutput::CoreMidi(port) => port.send_now(data),
            #[cfg(not(target_os = "macos"))]
            PortOutput::Midir(connection) => {
                if let Err(problem) = connection.send(data) {
                    log::warn!("a MIDI message could not be sent: {problem}");
                }
            }
            _ => self.send_at(data, clock::now()),
        }
    }

    /// Send a timed event now: to a built-in instrument with its note's details, to any other port as its bytes.
    pub(crate) fn send_event(&mut self, event: &TimedEvent) {
        match self {
            PortOutput::BuiltIn { .. } => self.send_event_at(event, clock::now()),
            _ => self.send(event.data().as_slice()),
        }
    }

    /// Hand a timed event over to be sent at a reading of the clock: to a built-in instrument with its note's details,
    /// to any other port as its bytes.
    pub(crate) fn send_event_at(&mut self, event: &TimedEvent, at: f64) {
        match self {
            PortOutput::BuiltIn { first, shared } => {
                let data = event.data();
                let message = BuiltInMessage { bytes: data.as_slice(), details: event.details };
                built_in_note(*first, shared, message, at);
            }
            _ => self.send_at(event.data().as_slice(), at),
        }
    }

    /// Hand a message over to be sent at a reading of the clock, or at once when that moment has passed.
    pub fn send_at(&mut self, data: &[u8], at: f64) {
        match self {
            PortOutput::Recording(port) => port.record(data, at),
            PortOutput::BuiltIn { first, shared } => {
                built_in_note(
                    *first,
                    shared,
                    BuiltInMessage { bytes: data, details: NoteDetails::default() },
                    at,
                );
            }
            PortOutput::Outside { target, shared } => {
                let [status, first, second] = padded(data);
                let when = at - shared.delay;
                shared.send(AudioCommand::Midi { when, target: *target, status, first, second });
            }
            #[cfg(target_os = "macos")]
            PortOutput::CoreMidi(port) => port.send_at(data, at),
            #[cfg(not(target_os = "macos"))]
            PortOutput::Midir(_) => self.send(data),
        }
    }

    /// Take back every message held whose moment has not come.
    pub fn flush(&mut self) {
        match self {
            PortOutput::Recording(port) => port.forget_coming(),
            PortOutput::BuiltIn { first, shared } => {
                let last = *first + INSTRUMENTS_PER_PORT - 1;
                shared.send(AudioCommand::Forget {
                    when: shared.forget_after(),
                    first: *first,
                    last,
                });
            }
            PortOutput::Outside { target, shared } => {
                let when = shared.forget_after();
                shared.send(AudioCommand::ForgetMidi { when, target: *target });
            }
            #[cfg(target_os = "macos")]
            PortOutput::CoreMidi(port) => port.flush(),
            #[cfg(not(target_os = "macos"))]
            PortOutput::Midir(_) => {}
        }
    }

    /// Return every fade's gain the daemon's own engine plays to full, as stopping everything does; a port to a device
    /// has none.
    pub fn return_gains_to_full(&mut self) {
        if let Some(shared) = self.shared() {
            shared.send(AudioCommand::FullGain);
        }
    }

    /// What the ports the daemon's own engine plays share; none for a port to a device.
    pub(crate) fn shared(&self) -> Option<&Shared> {
        match self {
            PortOutput::BuiltIn { shared, .. } | PortOutput::Outside { shared, .. } => Some(shared),
            _ => None,
        }
    }

    /// Stop every voice the daemon's own engine plays and clear its safety guard's mute; a port to a device has none.
    pub(crate) fn silence_voices(&mut self) {
        if let Some(shared) = self.shared() {
            shared.send(AudioCommand::Silence);
        }
    }

    /// Close the port; a recording keeps only what was delivered, in the order of its moments.
    pub fn close(&mut self) {
        if let PortOutput::Recording(port) = self {
            if port.scheduled {
                port.forget_coming();
                port.sent.sort_by(|first, second| first.0.total_cmp(&second.0));
            }
        }
    }

    /// What a recording output was given, empty for any other.
    pub fn recorded(&self) -> Vec<(f64, Vec<u8>)> {
        match self {
            PortOutput::Recording(port) => port.sent.clone(),
            _ => Vec::new(),
        }
    }
}

/// A message to a built-in instrument: its MIDI bytes, and what a note carries beside them, which no MIDI message holds.
#[derive(Clone, Copy)]
struct BuiltInMessage<'a> {
    bytes: &'a [u8],
    details: NoteDetails,
}

/// Send a MIDI message to a built-in instrument as the event it makes (`BuiltInEvent`), a note carrying its details; a
/// message that makes none is not sent.
fn built_in_note(first: usize, shared: &Shared, message: BuiltInMessage<'_>, at: f64) {
    let BuiltInMessage { bytes, details } = message;
    let [status, number, value] = padded(bytes);
    let instrument = first + (status & CHANNEL_MASK) as usize;
    let when = at - shared.delay;
    let Some(event) = BuiltInEvent::from_midi(status & KIND_MASK, number, value) else {
        return;
    };
    let BuiltInEvent { kind, pitch, velocity } = event;
    let hit = (kind == event::NOTE_ON)
        .then(|| shared.drum_hit(&DrumHitRequest { instrument, pitch, velocity }))
        .flatten();
    // A note's end carries its line too, so that an instrument that says no Words passes it over as it did the start.
    shared.send(AudioCommand::Note { when, kind, instrument, pitch, velocity, hit, details });
}

/// A message's three bytes, a two-byte one, such as a program change, given a zero third.
fn padded(data: &[u8]) -> [u8; MIDI_BYTES] {
    let mut bytes = [0u8; MIDI_BYTES];
    for (place, byte) in data.iter().take(MIDI_BYTES).enumerate() {
        bytes[place] = *byte;
    }
    bytes
}
