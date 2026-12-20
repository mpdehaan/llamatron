// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A key pressed or let go on a MIDI keyboard, read from a message's bytes; every other message is passed over.

use llamatron_midi::{CHANNEL_MASK, KIND_MASK, NOTE_OFF, NOTE_ON};

/// The bytes of a note's message: its status, its note number and its velocity.
const NOTE_MESSAGE_BYTES: usize = 3;

/// Whether a key went down or came up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyMotion {
    Pressed,
    Released,
}

/// A key pressed or let go: its note number, its channel counted from 0, and how hard it was struck or let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyMessage {
    pub channel: u8,
    pub note: u8,
    pub velocity: u8,
    pub motion: KeyMotion,
}

impl KeyMessage {
    /// The key a message presses or lets go, a note on of velocity 0 letting it go as a note off does; none for any
    /// other message.
    pub fn from_bytes(bytes: &[u8]) -> Option<KeyMessage> {
        let [status, note, velocity] = *bytes.get(..NOTE_MESSAGE_BYTES)? else {
            return None;
        };
        let motion = match status & KIND_MASK {
            NOTE_ON if velocity > 0 => KeyMotion::Pressed,
            NOTE_ON | NOTE_OFF => KeyMotion::Released,
            _ => return None,
        };
        Some(KeyMessage { channel: status & CHANNEL_MASK, note, velocity, motion })
    }
}

#[cfg(test)]
mod tests {
    use llamatron_midi::CONTROL_CHANGE;

    use super::*;

    const CHANNEL: u8 = 2;
    const NOTE: u8 = 60;
    const VELOCITY: u8 = 100;

    /// A note on presses its key on its channel, as hard as it was struck.
    #[test]
    fn a_note_on_presses_its_key_at_its_velocity() {
        let pressed = KeyMessage::from_bytes(&[NOTE_ON | CHANNEL, NOTE, VELOCITY]);
        let key = KeyMessage {
            channel: CHANNEL,
            note: NOTE,
            velocity: VELOCITY,
            motion: KeyMotion::Pressed,
        };
        assert_eq!(pressed, Some(key));
    }

    /// A note off, and a note on at velocity 0, let the key go.
    #[test]
    fn a_note_off_or_a_silent_note_on_lets_the_key_go() {
        let released = |velocity| {
            Some(KeyMessage { channel: CHANNEL, note: NOTE, velocity, motion: KeyMotion::Released })
        };
        let silent = 0;
        assert_eq!(
            KeyMessage::from_bytes(&[NOTE_OFF | CHANNEL, NOTE, VELOCITY]),
            released(VELOCITY)
        );
        assert_eq!(KeyMessage::from_bytes(&[NOTE_ON | CHANNEL, NOTE, silent]), released(silent));
    }

    /// A controller, and a message cut short, are passed over.
    #[test]
    fn any_other_message_is_passed_over() {
        assert_eq!(KeyMessage::from_bytes(&[CONTROL_CHANGE, NOTE, VELOCITY]), None);
        assert_eq!(KeyMessage::from_bytes(&[NOTE_ON, NOTE]), None);
    }
}
