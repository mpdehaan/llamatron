// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bytes of a WAV file, as the format defines them: its chunks' ids, its header's sizes, the places of the format
//! chunk's fields, and the sample formats llamatron writes and reads.

/// The file's own chunk, its kind, the format chunk that follows its kind, and the samples' chunk.
pub const RIFF_CHUNK: &[u8] = b"RIFF";
pub const WAVE_AND_FORMAT_CHUNK: &[u8] = b"WAVEfmt ";
pub const FORMAT_CHUNK: &[u8] = b"fmt ";
pub const DATA_CHUNK: &[u8] = b"data";
/// The channels of a stereo file, left and right, interleaved.
pub const STEREO: usize = 2;
/// A chunk's id, four bytes, and the eight a chunk's id and size take before its body.
pub const CHUNK_ID_BYTES: usize = 4;
pub const CHUNK_HEADER_BYTES: usize = 8;
/// The whole header's bytes, the bytes after its size field before the samples, and the format chunk's size.
pub const HEADER_BYTES: usize = 44;
pub const HEADER_AFTER_SIZE: u32 = 36;
pub const FORMAT_CHUNK_SIZE: u32 = 16;
/// Where the format chunk's channels, rate and bits a sample stand, counted from the chunk's id.
pub const CHANNELS_AT: usize = 10;
pub const RATE_AT: usize = 12;
pub const BITS_AT: usize = 22;
/// The sample formats: whole numbers, and floats.
pub const PCM_FORMAT: u16 = 1;
pub(crate) const FLOAT_FORMAT: u16 = 3;
/// A byte's bits, and the bits of a 16-bit whole sample and of a 32-bit float one.
pub(crate) const BITS_A_BYTE: u16 = 8;
pub const PCM_BITS: u16 = 16;
pub const FLOAT_BITS: u16 = 32;
