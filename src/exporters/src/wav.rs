// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export: the current song played offline by playback, or recorded by it as it is heard, written as one 16-bit
//! stereo file and normalized, its loudest sample 3 dB below full scale, as the demos' WAV files are; one at a time in a
//! process.

use std::path::Path;
use std::sync::{Mutex, TryLockError};

use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_playback::realtime::heard_inputs::has_heard_inputs;
use llamatron_playback::song_recording::record_song;
use llamatron_strings::errors::ERR_WAV_EXPORT_RUNNING;
use llamatron_strings::messages::MSG_EXPORT_CANCELLED;
use llamatron_synthesis::dsp::whole_sample;

use crate::constants::wav::{
    CHANNELS, DATA_CHUNK, FORMAT_CHUNK_SIZE, HEADER_AFTER_SIZE, HEADER_BYTES, HIGHEST_SAMPLE,
    LOUDEST_SAMPLE, PCM_BITS, PCM_BYTES, PCM_FORMAT, RIFF_CHUNK, WAVE_AND_FORMAT_CHUNK,
};
use crate::error::ExportError;

/// What a WAV file is written as beside its place before it takes it, so that a file there is never cut short.
const PARTIAL_EXTENSION: &str = "wav.part";

/// Held while a WAV export runs in this process. FluidSynth's library crashes playing two songs at once in one process
/// (1618), so a second export is refused while one runs (1620 A).
static RUNNING_EXPORT: Mutex<()> = Mutex::new(());

/// Write a song's WAV file at a path: its tracks mixed and normalized, recorded in real time where a synth is heard
/// through an audio input, how far it has got said as it goes; refused while another WAV export runs, and, with no file
/// written, once it is cancelled.
pub fn export(
    song: &SongToRender<'_>,
    path: &Path,
    progress: &ExportProgress,
) -> Result<(), ExportError> {
    let _running = match RUNNING_EXPORT.try_lock() {
        Ok(running) => running,
        // An export that ended in a panic leaves nothing running: the next one goes ahead.
        Err(TryLockError::Poisoned(ended)) => ended.into_inner(),
        Err(TryLockError::WouldBlock) => {
            return Err(ExportError::new(ERR_WAV_EXPORT_RUNNING.to_string()))
        }
    };
    let bytes = file_bytes(song, progress)?;
    let partial = path.with_extension(PARTIAL_EXTENSION);
    std::fs::write(&partial, bytes).map_err(|error| ExportError::of_file(&partial, &error))?;
    if !progress.finish() {
        std::fs::remove_file(&partial).map_err(|error| ExportError::of_file(&partial, &error))?;
        return Err(ExportError::new(MSG_EXPORT_CANCELLED.to_string()));
    }
    std::fs::rename(&partial, path).map_err(|error| ExportError::of_file(path, &error))
}

/// The bytes of a song's WAV file, its tracks mixed and normalized, recorded in real time where a synth is heard through
/// an audio input. Songs with no FluidSynth track can be made side by side in one process.
pub fn file_bytes(
    song: &SongToRender<'_>,
    progress: &ExportProgress,
) -> Result<Vec<u8>, ExportError> {
    let sound = match has_heard_inputs(song.document) {
        true => record_song(song, progress)?,
        false => render_song(song, progress)?,
    };
    Ok(wav_bytes(sound.rate, &sound.samples))
}

/// Samples, two to a frame, as the bytes of a 16-bit stereo WAV file, normalized.
fn wav_bytes(rate: u32, samples: &[f64]) -> Vec<u8> {
    let normalized = normalized(&samples[..samples.len() - samples.len() % CHANNELS]);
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
    bytes
}

/// Samples in 16 bits, the loudest 3 dB below full scale: all moved by one amount, so that the
/// quiet and the loud parts keep their difference, and rounded once, after it, so that a quiet song is written as finely
/// as a loud one. A song too quiet for 16 bits to hold is silence.
fn normalized(samples: &[f64]) -> Vec<i16> {
    let loudest = samples.iter().fold(0.0f64, |most, sample| most.max(sample.abs()));
    if whole_sample(loudest, HIGHEST_SAMPLE) == 0.0 {
        return vec![0; samples.len()];
    }
    let factor = HIGHEST_SAMPLE * LOUDEST_SAMPLE / loudest;
    samples.iter().map(|sample| whole_sample(*sample, factor) as i16).collect()
}
