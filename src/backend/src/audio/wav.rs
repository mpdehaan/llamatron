// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writing a WAV file: two channels of 32-bit floats, as the tracker's WAV export reads it.

use std::fs::File;
use std::io::{self, BufWriter, Write};

use llamatron_names::wav::STEREO;
use llamatron_names::wav::{
    BITS_A_BYTE, DATA_CHUNK, FLOAT_FORMAT, FORMAT_CHUNK_SIZE, HEADER_AFTER_SIZE, RIFF_CHUNK,
    WAVE_AND_FORMAT_CHUNK,
};

/// The channels the backend writes, left and right, and the bytes of each sample, a 32-bit float.
const CHANNELS: u16 = STEREO as u16;
const BYTES: u16 = 4;

/// Write two channels of samples as a WAV file of 32-bit floats at a rate.
pub fn write_stereo(path: &str, rate: u32, left: &[f32], right: &[f32]) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    let data = (left.len() * CHANNELS as usize * BYTES as usize) as u32;
    file.write_all(RIFF_CHUNK)?;
    file.write_all(&(HEADER_AFTER_SIZE + data).to_le_bytes())?;
    file.write_all(WAVE_AND_FORMAT_CHUNK)?;
    file.write_all(&FORMAT_CHUNK_SIZE.to_le_bytes())?;
    file.write_all(&FLOAT_FORMAT.to_le_bytes())?;
    file.write_all(&CHANNELS.to_le_bytes())?;
    file.write_all(&rate.to_le_bytes())?;
    file.write_all(&(rate * (CHANNELS * BYTES) as u32).to_le_bytes())?;
    file.write_all(&(CHANNELS * BYTES).to_le_bytes())?;
    file.write_all(&(BYTES * BITS_A_BYTE).to_le_bytes())?;
    file.write_all(DATA_CHUNK)?;
    file.write_all(&data.to_le_bytes())?;
    for (first, second) in left.iter().zip(right) {
        file.write_all(&first.to_le_bytes())?;
        file.write_all(&second.to_le_bytes())?;
    }
    file.flush()
}
