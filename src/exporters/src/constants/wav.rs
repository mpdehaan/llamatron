// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bytes of the WAV file the WAV export writes, as the format defines them: its chunks' ids, its header's sizes,
//! its sample format and channels, and the levels of a 16-bit sample.

/// The file's own chunk, its kind with the format chunk that follows it, and the samples' chunk.
pub(crate) const RIFF_CHUNK: &[u8] = b"RIFF";
pub(crate) const WAVE_AND_FORMAT_CHUNK: &[u8] = b"WAVEfmt ";
pub(crate) const DATA_CHUNK: &[u8] = b"data";
/// The whole header's bytes, the bytes after its size field before the samples, and the format chunk's size.
pub(crate) const HEADER_BYTES: usize = 44;
pub(crate) const HEADER_AFTER_SIZE: u32 = 36;
pub(crate) const FORMAT_CHUNK_SIZE: u32 = 16;
/// The sample format, whole numbers, of 16 bits in two bytes, and the file's channels, left and right interleaved.
pub(crate) const PCM_FORMAT: u16 = 1;
pub(crate) const PCM_BITS: u16 = 16;
pub(crate) const PCM_BYTES: usize = 2;
pub(crate) const CHANNELS: usize = 2;
/// A 16-bit sample's most and least, and the level a normalized file peaks at, 1 dB below full scale.
pub(crate) const HIGHEST_SAMPLE: f64 = 32767.0;
pub(crate) const LOWEST_SAMPLE: f64 = -32768.0;
pub(crate) const PEAK_DECIBELS: f64 = -1.0;
