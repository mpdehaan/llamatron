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
/// General MIDI's drums' channel, counted from 0, the melodic channels a General MIDI export gives its tracks in turn,
/// counted from 0, and the controller that pans a channel.
pub const DRUM_CHANNEL: u8 = 9;
pub const MELODIC_CHANNELS: [u8; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15];
pub const PAN_CONTROL: u8 = 10;
/// The controllers that end every note of a channel, and that silence it at once.
pub const ALL_NOTES_OFF: u8 = 123;
pub const ALL_SOUND_OFF: u8 = 120;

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

/// A data byte's seven bits, and the high bit a variable-length number sets on every byte but its last.
pub const DATA_BITS: u32 = 7;
pub const DATA_MASK: u64 = 0x7F;
pub const MORE_BYTES: u8 = 0x80;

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
pub const DEFAULT_TEMPO: i64 = 500_000;

/// The names of the MIDI ports llamatron opens: FluidSynth's, and the built-in synths', each followed by its number.
pub const FLUIDSYNTH_PORT_PREFIX: &str = "llamatron FluidSynth";
pub const BUILT_IN_PORT_PREFIX: &str = "llamatron built-in";

/// The controllers no MIDI device is sent, by which the timeline tells a built-in instrument its clip starting, the
/// song's tempo in two parts, and playback starting from silence and stopping.
pub mod control {
    pub const SCENE_STARTED: u8 = 102;
    pub const TEMPO_COARSE: u8 = 103;
    pub const TEMPO_FINE: u8 = 104;
    pub const PLAY_STARTED: u8 = 105;
    pub const PLAY_STOPPED: u8 = 106;
}
