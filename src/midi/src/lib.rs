// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MIDI's numbers. The crate's root holds the messages' own: their status bytes, the ranges of their notes,
//! velocities, controllers and channels, and the controllers they turn every note off with. `midi_file` holds a
//! Standard MIDI File's, `control` the controllers llamatron marks a scene's start, its tempo and its playing
//! with, and `drums` the General MIDI drums.

pub mod control;
#[rustfmt::skip]
pub mod drums;
pub mod midi_file;

/// The status bytes of the channel messages, each joined with its channel in the low four bits.
pub const NOTE_OFF: u8 = 0x80;
pub const NOTE_ON: u8 = 0x90;
pub const CONTROL_CHANGE: u8 = 0xB0;
pub const PROGRAM_CHANGE: u8 = 0xC0;
pub const CHANNEL_PRESSURE: u8 = 0xD0;
pub const PITCH_BEND: u8 = 0xE0;
pub const POLY_PRESSURE: u8 = 0xA0;
/// A status byte's high bit, which no data byte has; the kind of message in a status's high four bits and its channel in
/// the low four; and the highest a data byte may be.
pub const STATUS_BIT: u8 = 0x80;
pub const KIND_MASK: u8 = 0xF0;
pub const CHANNEL_MASK: u8 = 0x0F;
pub const DATA_TOP: u8 = 0x7F;
/// The lowest and highest note number, velocity, controller number and controller value a message may carry, the
/// lowest and highest channel as people count them, from 1, and middle C's note number.
pub const MIN_MIDI_NUMBER: i64 = 0;
pub const MAX_MIDI_NUMBER: i64 = 127;
pub const MIN_VELOCITY: i64 = 1;
pub const MAX_VELOCITY: i64 = 127;
pub const MIN_CC_NUMBER: i64 = 0;
pub const MAX_CC_NUMBER: i64 = 127;
pub const MAX_CC_VALUE: i64 = 127;
pub const MIN_CHANNEL: i64 = 1;
pub const MAX_CHANNEL: i64 = 16;
pub const MIDDLE_C: i64 = 60;
/// How many channels, note numbers and controller numbers MIDI has.
pub const CHANNELS: usize = (MAX_CHANNEL - MIN_CHANNEL + 1) as usize;
pub const NOTE_NUMBERS: usize = (MAX_MIDI_NUMBER - MIN_MIDI_NUMBER + 1) as usize;
pub const CONTROLLER_NUMBERS: usize = (MAX_CC_NUMBER - MIN_CC_NUMBER + 1) as usize;
/// General MIDI's drums' channel, counted from 0, the melodic channels a General MIDI export gives its tracks in turn,
/// counted from 0, and the controller that pans a channel.
pub const DRUM_CHANNEL: u8 = 9;
pub const MELODIC_CHANNELS: [u8; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15];
pub const PAN_CONTROL: u8 = 10;
/// The controllers that end every note of a channel, and that silence it at once.
pub const ALL_NOTES_OFF: u8 = 123;
pub const ALL_SOUND_OFF: u8 = 120;
pub const ENDING_CONTROLS: [u8; 2] = [ALL_NOTES_OFF, ALL_SOUND_OFF];
/// The controllers of the pedals under which a channel's notes sound on once their keys are let go, and the lowest
/// value of a pedal that is down.
pub const SUSTAIN_PEDAL: u8 = 64;
pub const SOSTENUTO_PEDAL: u8 = 66;
pub const SUSTAINING_PEDALS: [u8; 2] = [SUSTAIN_PEDAL, SOSTENUTO_PEDAL];
pub const PEDAL_DOWN: u8 = 64;
