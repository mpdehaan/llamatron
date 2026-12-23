// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order events at one instant play in, the same for a song's timeline, the sender and the engine, live and in a
//! WAV export: whatever ends first, then whatever sets a value, then the notes starting. Events of one place play in the
//! order they came. The order a MIDI file is written in is the engine crate's own (`SongEventKind`).

use llamatron_midi::{CONTROL_CHANGE, ENDING_CONTROLS, NOTE_OFF, PROGRAM_CHANGE};

use crate::constants::wire::event;

/// Where an event stands among those at one instant: what ends a note and a program change first, so that a note ending
/// never cuts the next starting; then what sets a value, such as a CC, a fade's gain or the tempo, so that a note
/// starting then sounds as it says (a fade from silence starts silent); then the notes starting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum InstantPlace {
    Ending,
    Controlling,
    Starting,
}

impl InstantPlace {
    /// A MIDI message's place, by its kind, the status byte without its channel, and its first data byte.
    pub fn from_midi(kind: u8, number: u8) -> InstantPlace {
        match kind {
            NOTE_OFF | PROGRAM_CHANGE => InstantPlace::Ending,
            CONTROL_CHANGE if ENDING_CONTROLS.contains(&number) => InstantPlace::Ending,
            CONTROL_CHANGE => InstantPlace::Controlling,
            _ => InstantPlace::Starting,
        }
    }

    /// The place of an event of the built-in engine, by its kind.
    pub(crate) fn from_engine_kind(kind: i64) -> InstantPlace {
        match kind {
            event::NOTE_OFF | event::ALL_OFF => InstantPlace::Ending,
            event::NOTE_ON => InstantPlace::Starting,
            _ => InstantPlace::Controlling,
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_midi::{CONTROL_CHANGE, DATA_TOP};

    use super::InstantPlace;
    use crate::built_in_event::BuiltInEvent;

    /// Every CC stands in the same place among an instant's events as the sender sends it and as the engine plays it.
    #[test]
    fn a_cc_stands_in_one_place_for_the_sender_and_the_engine() {
        for number in 0..=DATA_TOP {
            let played = BuiltInEvent::from_midi(CONTROL_CHANGE, number, 0).expect("an event");
            let sent = InstantPlace::from_midi(CONTROL_CHANGE, number);
            assert_eq!(InstantPlace::from_engine_kind(played.kind), sent, "controller {number}");
        }
    }
}
