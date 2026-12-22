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
//! - FluidSynth: its MIDI played by the daemon's own FluidSynth, likewise.
//! - CoreMIDI, on macOS: a destination of the computer's, each event stamped with the moment CoreMIDI delivers it; taken
//!   back by giving the port up and opening another, never by CoreMIDI's own flush, which reaches another program's
//!   destination as a system reset.
//! - midir, elsewhere: a destination sent each event as its moment comes.

use std::sync::{Arc, Mutex};

use llamatron_midi::{
    control, ALL_NOTES_OFF, ALL_SOUND_OFF, CHANNEL_MASK, CONTROL_CHANGE, KIND_MASK, NOTE_OFF,
    NOTE_ON,
};
use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::audio::clock;
use crate::audio::player::{self, AudioCommand, Commands};
use crate::constants::wire::{event, INSTRUMENTS_PER_PORT};
use crate::daemon::{DrumHitRequest, HitStore};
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

    fn forget_after(&self) -> f64 {
        clock::now() - self.delay
    }

    /// The samples a drum's hit plays for a note struck; none for an instrument with no drums, or where the store is
    /// out of reach.
    fn drum_hit(&self, struck: &DrumHitRequest) -> Option<HitSamples> {
        self.hits.lock().ok().and_then(|mut hits| hits.hit(struck, self.rate))
    }
}

pub enum PortOutput {
    Recording {
        sent: Vec<(f64, Vec<u8>)>,
        scheduled: bool,
    },
    BuiltIn {
        first: usize,
        shared: Shared,
    },
    Fluid {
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
            PortOutput::Recording { sent, .. } => sent.push((clock::now(), data.to_vec())),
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
            PortOutput::Recording { sent, scheduled } => {
                let moment = if *scheduled { at.max(clock::now()) } else { clock::now() };
                sent.push((moment, data.to_vec()));
            }
            PortOutput::BuiltIn { first, shared } => {
                built_in_note(
                    *first,
                    shared,
                    BuiltInMessage { bytes: data, details: NoteDetails::default() },
                    at,
                );
            }
            PortOutput::Fluid { shared } => {
                let [status, first, second] = padded(data);
                shared.send(AudioCommand::Midi { when: at - shared.delay, status, first, second });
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
            PortOutput::Recording { sent, .. } => {
                let now = clock::now();
                sent.retain(|item| item.0 <= now);
            }
            PortOutput::BuiltIn { first, shared } => {
                let last = *first + INSTRUMENTS_PER_PORT - 1;
                shared.send(AudioCommand::Forget {
                    when: shared.forget_after(),
                    first: *first,
                    last,
                });
            }
            PortOutput::Fluid { shared } => {
                shared.send(AudioCommand::ForgetMidi { when: shared.forget_after() });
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
        if let PortOutput::BuiltIn { shared, .. } | PortOutput::Fluid { shared } = self {
            shared.send(AudioCommand::FullGain);
        }
    }

    /// Stop every voice the daemon's own engine plays and clear its safety guard's mute; a port to a device has none.
    pub(crate) fn silence_voices(&mut self) {
        if let PortOutput::BuiltIn { shared, .. } | PortOutput::Fluid { shared } = self {
            shared.send(AudioCommand::Silence);
        }
    }

    /// Close the port; a recording keeps only what was delivered, in the order of its moments.
    pub fn close(&mut self) {
        if let PortOutput::Recording { sent, scheduled: true } = self {
            let now = clock::now();
            sent.retain(|item| item.0 <= now);
            sent.sort_by(|first, second| first.0.total_cmp(&second.0));
        }
    }

    /// What a recording output was given, empty for any other.
    pub fn recorded(&self) -> Vec<(f64, Vec<u8>)> {
        match self {
            PortOutput::Recording { sent, .. } => sent.clone(),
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

/// A MIDI message as the built-in instruments take a note: a start, an end, every note of the instrument ending, its
/// clip starting, a part of the tempo or of a fade's gain, or a CC's value; any other message, such as a program
/// change, they do not play. A note carries its details.
fn built_in_note(first: usize, shared: &Shared, message: BuiltInMessage<'_>, at: f64) {
    let BuiltInMessage { bytes, details } = message;
    let [status, number, value] = padded(bytes);
    let kind = status & KIND_MASK;
    let instrument = first + (status & CHANNEL_MASK) as usize;
    let when = at - shared.delay;
    let (engine_kind, pitch, velocity) = match kind {
        NOTE_ON if value > 0 => (event::NOTE_ON, number as f64, value as f64),
        NOTE_ON | NOTE_OFF => (event::NOTE_OFF, number as f64, 0.0),
        CONTROL_CHANGE if number == ALL_NOTES_OFF || number == ALL_SOUND_OFF => {
            (event::ALL_OFF, 0.0, 0.0)
        }
        CONTROL_CHANGE => controller_event(number, value),
        _ => return,
    };
    let hit = (engine_kind == event::NOTE_ON)
        .then(|| shared.drum_hit(&DrumHitRequest { instrument, pitch, velocity }))
        .flatten();
    // A note's end carries its line too, so that an instrument that says no Words passes it over as it did the start.
    shared.send(AudioCommand::Note {
        when,
        kind: engine_kind,
        instrument,
        pitch,
        velocity,
        hit,
        details,
    });
}

/// A CC as the built-in instruments take it: one of llamatron's own controllers as its event, carrying its value
/// where it has one; any other CC a value the Mod Matrix's CC sources may read. Each as its kind, pitch and velocity.
fn controller_event(number: u8, value: u8) -> (i64, f64, f64) {
    let value = f64::from(value);
    match number {
        control::SCENE_STARTED => (event::SCENE_STARTED, 0.0, 0.0),
        control::TEMPO_COARSE => (event::TEMPO_COARSE, 0.0, value),
        control::TEMPO_FINE => (event::TEMPO_FINE, 0.0, value),
        control::FADE_COARSE => (event::FADE_COARSE, 0.0, value),
        control::FADE_FINE => (event::FADE_FINE, 0.0, value),
        control::PLAY_STARTED => (event::PLAY_STARTED, 0.0, 0.0),
        control::PLAY_STOPPED => (event::PLAY_STOPPED, 0.0, 0.0),
        _ => (event::CONTROL, f64::from(number), value),
    }
}

/// A message's three bytes, a two-byte one, such as a program change, given a zero third.
fn padded(data: &[u8]) -> [u8; MIDI_BYTES] {
    let mut bytes = [0u8; MIDI_BYTES];
    for (place, byte) in data.iter().take(MIDI_BYTES).enumerate() {
        bytes[place] = *byte;
    }
    bytes
}
