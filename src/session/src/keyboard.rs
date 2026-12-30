// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard as one person's input: the computer's input the global settings choose, opened once it is chosen, its
//! keys sent where the program's start said; and the keys held down on the channel they hear, each sounding the
//! instrument the page shown plays them on while it is held, and gathered into what they play together, which is
//! written once all of them are let go.

use std::sync::mpsc::Sender;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::global::midi_input::{AUDITION_NOTES, MIDI_INPUT};
use llamatron_model::objects::instrument::listened_instrument::{
    instrument_key, listened_instrument, ListenInstrument,
};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_playback::realtime::keyboard::{KeyMessage, KeyMotion, KeyboardInput};
use llamatron_playback::realtime::keys::SoundingKey;

use crate::navigation::page_address::PageAddress;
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
    /// Send the keyboard's keys to `keys` from now on, as the program's start asks, the input the global settings choose
    /// opened.
    pub fn send_keyboard_keys_to(&mut self, keys: Sender<KeyMessage>) {
        self.keyboard.keys = Some(keys);
        self.keyboard.input = None;
        self.open_chosen_keyboard();
    }

    /// Open the input the global settings choose where it is not the one open, closing the one open; none where they
    /// choose none, or nothing was told where its keys go.
    pub fn open_chosen_keyboard(&mut self) {
        let chosen = self.document.global().own(&MIDI_INPUT);
        let open = self.keyboard.input.as_ref().map(KeyboardInput::name);
        if chosen.as_deref() == open {
            return;
        }
        let keys = self.keyboard.keys.clone();
        self.keyboard.input = chosen.zip(keys).map(|(name, keys)| KeyboardInput::open(&name, keys));
    }

    /// A key of the keyboard pressed or let go, on a channel the global settings hear: sounded from its press to its release where
    /// the page shown sounds the keys; and the keys played together, from the first pressed, once all of them are let
    /// go; nothing until then, nor for a key on another channel.
    pub fn take_key(&mut self, key: KeyMessage) -> Option<Vec<i64>> {
        if !self.document.global().hears_midi_channel(key.channel) {
            return None;
        }
        self.sound_key(key);
        self.keyboard.take(key)
    }

    /// A key pressed sounding the instrument the page shown plays the keys on, as hard as it was struck or at Audition
    /// velocity where it is set (3556 A), whatever Recording is and whatever chord the keys held make (MIDI-1.10, 1.11,
    /// 1.16); a key let go ending, wherever it was pressed. A key that cannot sound, such as where no sound can play,
    /// says nothing, so that playing never stops for it; one heard through another sound output than the one chosen, and
    /// one not heard since the device chosen lacks the outputs chosen, say so on the status line. No key pressed sounds
    /// while an export records the song.
    fn sound_key(&mut self, key: KeyMessage) {
        match key.motion {
            KeyMotion::Pressed if self.is_recording_song() => {}
            KeyMotion::Pressed => {
                let Some(instrument) = self.keys_instrument() else { return };
                let velocity = self.document.global().sounded_velocity(key.velocity);
                let sounding = SoundingKey { note: key.note, velocity };
                match self.playback.press_key(&self.document, &instrument, sounding) {
                    Ok(()) => self.say_missing_output(),
                    Err(_) => self.say_output_refusal(),
                }
            }
            KeyMotion::Released => self.playback.release_key(key.note),
        }
    }

    /// The instrument the keyboard's keys sound on the page shown: in a pattern's editor, the one its Listen plays
    /// through, while the global Audition notes is on and the pattern is not a kit's; on a track's page, its Instrument
    /// side included, and on a clip's, that track's instrument, always (3490 B, 3491 A); on Arrange with its cursor on a
    /// track's header or a clip, that track's instrument, as on the track's page; in the window Global and on the set's
    /// page, on every tab, the one a MIDI input is tried on (3640 A); on the page of its own a setting is edited on,
    /// such as SID's Arpeggio, the one the page it was opened from sounds; in a window of a tab, the one the page under it
    /// sounds; none anywhere else.
    pub fn keys_instrument(&self) -> Option<ListenInstrument> {
        let visit = self.navigation.trail().page_under_editor();
        let scope = self.document.scope();
        let track = match visit.address.on_glass() {
            PageAddress::Item { mode: SidebarMode::Patterns, name } => {
                let is_kit = scope.setlist().pattern_type(&name) == Some(TrackType::Kit);
                let auditions = self.document.global().get(&AUDITION_NOTES);
                return (auditions && !is_kit)
                    .then(|| listened_instrument(scope, &name, visit.opened_track()));
            }
            PageAddress::Track { track, .. } | PageAddress::Clip { track, .. } => track,
            PageAddress::Arrange => visit.cursor.as_ref()?.column_track()?,
            PageAddress::SetFile | PageAddress::Global => return Some(ListenInstrument::Trial),
            _ => return None,
        };
        instrument_key(scope.setlist(), scope.song_name(), track).map(ListenInstrument::Held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANNEL: u8 = 0;
    const C: u8 = 60;
    const E: u8 = 64;
    const VELOCITY: u8 = 100;

    fn key(note: u8, motion: KeyMotion) -> KeyMessage {
        KeyMessage { channel: CHANNEL, note, velocity: VELOCITY, motion }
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
