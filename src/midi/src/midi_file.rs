// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bytes of MIDI, as the standard defines them: the status of each kind of message, the meta events a file holds,
//! the seven-bit data bytes, and the chunks of a Standard MIDI File.

/// The system exclusive message and its escape, which a file holds with a length.
pub const SYSTEM_EXCLUSIVE: u8 = 0xF0;
pub const ESCAPE: u8 = 0xF7;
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
/// The key signature meta event and its length: the sharps, negative for flats, from the most flats to the most
/// sharps; and its second byte, which is one in a minor key.
pub const KEY_SIGNATURE: u8 = 0x59;
pub const KEY_SIGNATURE_LENGTH: usize = 2;
pub const MOST_SHARPS: i8 = 7;
pub const MINOR_KEY: u8 = 1;
/// A data byte's seven bits, the high bit a variable-length number sets on every byte but its last, and the most bytes
/// one takes.
pub const DATA_BITS: u32 = 7;
pub const DATA_MASK: u64 = 0x7F;
pub const MORE_BYTES: u8 = 0x80;
pub const MOST_LENGTH_BYTES: usize = 4;
/// A file's header chunk and its length, and a track's chunk.
pub const HEADER_CHUNK: &[u8] = b"MThd";
pub const HEADER_LENGTH: u32 = 6;
pub const TRACK_CHUNK: &[u8] = b"MTrk";
/// A chunk's id and its length field, four bytes each, and where the ticks of a beat stand in the header.
pub const CHUNK_ID_BYTES: usize = 4;
pub const CHUNK_LENGTH_BYTES: usize = 4;
pub const TICKS_PER_BEAT_PLACE: usize = 4;
/// The microseconds of a second, which a file's tempo counts a quarter note in, and the tempo a file plays at until it
/// sets one, half a second a quarter note.
pub const MICROSECONDS_A_SECOND: f64 = 1e6;
pub const STARTING_TEMPO: i64 = 500_000;
