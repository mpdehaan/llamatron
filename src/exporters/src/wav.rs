// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export: the current song played offline by playback, written as one 16-bit stereo file and normalized, its
//! loudest moment at the output's ceiling, 3 dB below full scale, as the demos' WAV files are; one at a time in a
//! process.

use std::path::Path;
use std::sync::{Mutex, TryLockError};

use llamatron_document::Document;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_playback::offline::render_song;
use llamatron_strings::errors::ERR_WAV_EXPORT_RUNNING;
use llamatron_synthesis::dsp::CEILING;

use crate::constants::wav::{
    CHANNELS, DATA_CHUNK, FORMAT_CHUNK_SIZE, HEADER_AFTER_SIZE, HEADER_BYTES, HIGHEST_SAMPLE,
    LOWEST_SAMPLE, PCM_BITS, PCM_BYTES, PCM_FORMAT, RIFF_CHUNK, WAVE_AND_FORMAT_CHUNK,
};
use crate::error::ExportError;

/// Held while a WAV export runs in this process. FluidSynth's library crashes playing two songs at once in one process
/// (1618), so a second export is refused while one runs (1620 A).
static RUNNING_EXPORT: Mutex<()> = Mutex::new(());

/// Write the current song's WAV file at a path, played from the seed its grid was played into clips from: its
/// FluidSynth tracks and its built-in tracks, mixed and normalized; refused while another WAV export runs.
pub fn export(
    document: &Document,
    grid: &ExportedSong,
    seed: i64,
    path: &Path,
) -> Result<(), ExportError> {
    let _running = match RUNNING_EXPORT.try_lock() {
        Ok(running) => running,
        // An export that ended in a panic leaves nothing running: the next one goes ahead.
        Err(TryLockError::Poisoned(ended)) => ended.into_inner(),
        Err(TryLockError::WouldBlock) => {
            return Err(ExportError::new(ERR_WAV_EXPORT_RUNNING.to_string()))
        }
    };
    let sound = render_song(document, grid, seed)?;
    write_wav(path, sound.rate, &sound.samples)
}

/// Write samples, two to a frame, as a 16-bit stereo WAV file at full level, then normalize it so that its loudest
/// moment is at the output's ceiling, 3 dB below full scale: the whole file moves by one amount, so that its quiet and
/// loud parts keep their difference.
fn write_wav(path: &Path, rate: u32, samples: &[f64]) -> Result<(), ExportError> {
    let mut mix = samples[..samples.len() - samples.len() % CHANNELS].to_vec();
    let loudest = mix.iter().fold(0.0f64, |most, sample| most.max(sample.abs()));
    if loudest > 1.0 {
        for sample in mix.iter_mut() {
            *sample /= loudest;
        }
    }
    let whole: Vec<i16> =
        mix.iter().map(|sample| (sample * HIGHEST_SAMPLE).round_ties_even() as i16).collect();
    let normalized = normalized(whole);
    let mut bytes = Vec::with_capacity(HEADER_BYTES + normalized.len() * PCM_BYTES);
    let body = (normalized.len() * PCM_BYTES) as u32;
    bytes.extend(RIFF_CHUNK);
    bytes.extend((HEADER_AFTER_SIZE + body).to_le_bytes());
    bytes.extend(WAVE_AND_FORMAT_CHUNK);
    bytes.extend(FORMAT_CHUNK_SIZE.to_le_bytes());
    bytes.extend(PCM_FORMAT.to_le_bytes());
    bytes.extend((CHANNELS as u16).to_le_bytes());
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * CHANNELS as u32 * PCM_BYTES as u32).to_le_bytes());
    bytes.extend((CHANNELS as u16 * PCM_BYTES as u16).to_le_bytes());
    bytes.extend(PCM_BITS.to_le_bytes());
    bytes.extend(DATA_CHUNK);
    bytes.extend(body.to_le_bytes());
    for sample in normalized {
        bytes.extend(sample.to_le_bytes());
    }
    let partial = path.with_extension("wav.part");
    std::fs::write(&partial, bytes).map_err(|error| ExportError::of_file(&partial, &error))?;
    std::fs::rename(&partial, path).map_err(|error| ExportError::of_file(path, &error))
}

/// 16-bit samples moved by one amount so that the loudest is at the output's ceiling; silence as it is.
fn normalized(whole: Vec<i16>) -> Vec<i16> {
    let peak = whole.iter().map(|sample| (*sample as i32).abs()).max().unwrap_or(0);
    if peak == 0 {
        return whole;
    }
    let factor = HIGHEST_SAMPLE * CEILING / peak as f64;
    whole
        .iter()
        .map(|sample| {
            (*sample as f64 * factor).round_ties_even().clamp(LOWEST_SAMPLE, HIGHEST_SAMPLE) as i16
        })
        .collect()
}
