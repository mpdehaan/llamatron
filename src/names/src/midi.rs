// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bytes of MIDI, as the standard defines them: the status of each kind of message, the meta events a file holds,
//! the seven-bit data bytes, and the chunks of a Standard MIDI File.

/// The status bytes of the channel messages, each joined with its channel in the low four bits.
pub const NOTE_OFF: u8 = 0x80;
pub const NOTE_ON: u8 = 0x90;
pub const CONTROL_CHANGE: u8 = 0xB0;
pub const PROGRAM_CHANGE: u8 = 0xC0;
pub const CHANNEL_PRESSURE: u8 = 0xD0;
pub const PITCH_BEND: u8 = 0xE0;

/// A meta event's first byte in a file, and the meta events written and read: a track's name, a tempo, a time
/// signature and a track's end, with the lengths of the three whose lengths are fixed.
pub const META: u8 = 0xFF;
pub const TRACK_NAME: u8 = 0x03;
pub const SET_TEMPO: u8 = 0x51;
pub const SET_TEMPO_LENGTH: u8 = 0x03;
pub const TIME_SIGNATURE: u8 = 0x58;
pub const TIME_SIGNATURE_LENGTH: u8 = 0x04;
pub const END_OF_TRACK: u8 = 0x2F;
pub const END_OF_TRACK_LENGTH: u8 = 0x00;

/// A data byte's seven bits, and the high bit a variable-length number sets on every byte but its last.
pub const DATA_BITS: u32 = 7;
pub const DATA_MASK: u64 = 0x7F;
pub const MORE_BYTES: u8 = 0x80;

/// A file's header chunk and its length, and a track's chunk.
pub const HEADER_CHUNK: &[u8] = b"MThd";
pub const HEADER_LENGTH: u32 = 6;
pub const TRACK_CHUNK: &[u8] = b"MTrk";

/// The microseconds of a second, which a file's tempo counts a quarter note in.
pub const MICROSECONDS_A_SECOND: f64 = 1e6;
