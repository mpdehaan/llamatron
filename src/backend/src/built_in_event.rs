// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a MIDI message is to a built-in instrument: the engine's kind of event with its pitch and velocity, the same
//! for the live sender and the offline renderer.

use llamatron_midi::{control, CONTROL_CHANGE, ENDING_CONTROLS, NOTE_OFF, NOTE_ON};

use crate::constants::wire::event;

/// An event of the built-in engine as a MIDI message makes it: its kind (`wire::event`), its pitch, a controller's
/// number in its place, and its velocity, a controller's value in its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltInEvent {
    pub kind: i64,
    pub pitch: f64,
    pub velocity: f64,
}

impl BuiltInEvent {
    /// The event a message makes, by its kind, the status byte without its channel, and its data bytes: a note's start
    /// or end, or a controller's; none for any other message, such as a program change, which no built-in instrument
    /// plays.
    pub fn from_midi(kind: u8, number: u8, value: u8) -> Option<BuiltInEvent> {
        let (pitch, velocity) = (f64::from(number), f64::from(value));
        match kind {
            NOTE_ON if value > 0 => Some(BuiltInEvent { kind: event::NOTE_ON, pitch, velocity }),
            NOTE_ON | NOTE_OFF => {
                Some(BuiltInEvent { kind: event::NOTE_OFF, pitch, velocity: 0.0 })
            }
            CONTROL_CHANGE => Some(BuiltInEvent::from_controller(number, value)),
            _ => None,
        }
    }

    /// The event a CC makes: every note's end; one of llamatron's own controllers as its event, carrying its value
    /// where it has one; any other CC a value the Mod Matrix's CC sources may read.
    fn from_controller(number: u8, value: u8) -> BuiltInEvent {
        let velocity = f64::from(value);
        let (kind, pitch, velocity) = match number {
            _ if ENDING_CONTROLS.contains(&number) => (event::ALL_OFF, 0.0, 0.0),
            control::SCENE_STARTED => (event::SCENE_STARTED, 0.0, 0.0),
            control::TEMPO_COARSE => (event::TEMPO_COARSE, 0.0, velocity),
            control::TEMPO_FINE => (event::TEMPO_FINE, 0.0, velocity),
            control::FADE_COARSE => (event::FADE_COARSE, 0.0, velocity),
            control::FADE_FINE => (event::FADE_FINE, 0.0, velocity),
            control::PLAY_STARTED => (event::PLAY_STARTED, 0.0, 0.0),
            control::PLAY_STOPPED => (event::PLAY_STOPPED, 0.0, 0.0),
            control::RINGING_STOPPED => (event::RINGING_STOPPED, 0.0, 0.0),
            _ => (event::CONTROL, f64::from(number), velocity),
        };
        BuiltInEvent { kind, pitch, velocity }
    }
}
