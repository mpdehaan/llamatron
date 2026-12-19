// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard as one person's input: the computer's input the set chooses, opened once it is chosen, its keys
//! sent where the program's start said; and the keys held down on the channel the set hears, gathered into what they
//! play together, which is written once all of them are let go.

use std::sync::mpsc::Sender;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::setlist::midi_input::MIDI_INPUT;
use llamatron_playback::realtime::keyboard::{KeyMessage, KeyMotion, KeyboardInput};

use crate::set_session::SetSession;

/// The keyboard as the session holds it: where its keys go, the input opened, the keys held down and those pressed
/// together since none was held.
#[derive(Default)]
pub struct MidiKeyboard {
    keys: Option<Sender<KeyMessage>>,
    input: Option<KeyboardInput>,
    held: Vec<i64>,
    together: Vec<i64>,
}

impl MidiKeyboard {
    /// A key pressed or let go: every key pressed since none was held, from the first pressed, once all of them are let
    /// go, so that a chord played a key at a time is one entry (MIDI-1.14); nothing until then.
    fn take(&mut self, key: KeyMessage) -> Option<Vec<i64>> {
        let note = i64::from(key.note);
        match key.motion {
            KeyMotion::Pressed => {
                if !self.held.contains(&note) {
                    self.held.push(note);
                }
                if !self.together.contains(&note) {
                    self.together.push(note);
                }
                None
            }
            KeyMotion::Released => {
                let was_held = self.held.contains(&note);
                self.held.retain(|held| *held != note);
                if !was_held || !self.held.is_empty() {
                    return None;
                }
                Some(std::mem::take(&mut self.together))
            }
        }
    }
}

impl SetSession {
    /// Send the keyboard's keys to `keys` from now on, as the program's start asks, the input the set chooses opened.
    pub fn send_keyboard_keys_to(&mut self, keys: Sender<KeyMessage>) {
        self.keyboard.keys = Some(keys);
        self.keyboard.input = None;
        self.open_chosen_keyboard();
    }

    /// Open the input the set chooses where it is not the one open, closing the one open; none where the set chooses
    /// none, or nothing was told where its keys go.
    pub fn open_chosen_keyboard(&mut self) {
        let chosen = self.document.setlist().own(&MIDI_INPUT);
        let open = self.keyboard.input.as_ref().map(KeyboardInput::name);
        if chosen.as_deref() == open {
            return;
        }
        let keys = self.keyboard.keys.clone();
        self.keyboard.input = chosen.zip(keys).map(|(name, keys)| KeyboardInput::open(&name, keys));
    }

    /// A key of the keyboard pressed or let go, on a channel the set hears: the keys played together, from the first
    /// pressed, once all of them are let go; nothing until then, nor for a key on another channel.
    pub fn take_key(&mut self, key: KeyMessage) -> Option<Vec<i64>> {
        if !self.document.setlist().hears_midi_channel(key.channel) {
            return None;
        }
        self.keyboard.take(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANNEL: u8 = 0;
    const C: u8 = 60;
    const E: u8 = 64;

    fn key(note: u8, motion: KeyMotion) -> KeyMessage {
        KeyMessage { channel: CHANNEL, note, motion }
    }

    /// One key is played once it is let go; a key pressed while another is held joins it, and both are played once
    /// the last is let go.
    #[test]
    fn keys_pressed_while_others_are_held_are_played_once_all_are_let_go() {
        let mut keyboard = MidiKeyboard::default();
        assert_eq!(keyboard.take(key(C, KeyMotion::Pressed)), None);
        assert_eq!(keyboard.take(key(C, KeyMotion::Released)), Some(vec![i64::from(C)]));
        keyboard.take(key(C, KeyMotion::Pressed));
        keyboard.take(key(E, KeyMotion::Pressed));
        assert_eq!(keyboard.take(key(C, KeyMotion::Released)), None);
        assert_eq!(
            keyboard.take(key(E, KeyMotion::Released)),
            Some(vec![i64::from(C), i64::from(E)])
        );
        assert_eq!(keyboard.take(key(E, KeyMotion::Released)), None);
    }
}
