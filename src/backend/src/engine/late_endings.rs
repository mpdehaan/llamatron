// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a span's MIDI is cut down to where its plugin is too far behind to take it: the messages that end notes, sent
//! late with the next span, so that no note is left sounding.

use llamatron_midi::{
    CHANNELS, CHANNEL_MASK, CONTROL_CHANGE, DATA_TOP, ENDING_CONTROLS, KIND_MASK, NOTE_OFF,
    NOTE_ON, PEDAL_DOWN, SUSTAINING_PEDALS,
};
use llamatron_plugin_host::shared_block::{SpanEvent, MIDI_BYTES};

/// Cut a span's MIDI down to the messages that end notes, each once and at the next span's start; no memory is asked
/// for, since the audio callback runs it.
pub(crate) fn cut_to_endings(events: &mut Vec<SpanEvent>) {
    let mut found = FoundEndings::default();
    events.retain_mut(|event| {
        event.offset = 0;
        found.add(event.bytes)
    });
}

/// The messages found that end notes: on each channel, the pitches of the notes they end and the numbers of the
/// controllers, a bit each.
#[derive(Default)]
struct FoundEndings {
    notes: [u128; CHANNELS],
    controllers: [u128; CHANNELS],
}

impl FoundEndings {
    /// Add a message; whether it ends notes and is the first of its kind.
    fn add(&mut self, [status, number, value]: [u8; MIDI_BYTES]) -> bool {
        let channel = usize::from(status & CHANNEL_MASK);
        let found = match status & KIND_MASK {
            NOTE_OFF => &mut self.notes[channel],
            NOTE_ON if value == 0 => &mut self.notes[channel],
            CONTROL_CHANGE if is_controller_ending_notes(number, value) => {
                &mut self.controllers[channel]
            }
            _ => return false,
        };
        let bit = 1 << (number & DATA_TOP);
        let is_first = *found & bit == 0;
        *found |= bit;
        is_first
    }
}

/// Whether a controller's change ends notes: one that ends every note, or a pedal let go.
fn is_controller_ending_notes(number: u8, value: u8) -> bool {
    ENDING_CONTROLS.contains(&number) || SUSTAINING_PEDALS.contains(&number) && value < PEDAL_DOWN
}
