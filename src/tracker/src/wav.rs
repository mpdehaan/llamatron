// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export: the tracks that play through
//! FluidSynth, written as the General MIDI export writes them and played by FluidSynth's program faster than real time, and
//! the tracks on built-in instruments, read back in seconds and rendered by the backend's renderer here, mixed into one 16-bit file,
//! then normalized, its loudest moment 1 dB below full scale, as the demos' WAV files are.

use std::path::{Path, PathBuf};
use std::process::Command;

use llamatron_engine::realizer::Grid;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::{
    InstrumentSetting, Section, TrackSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_names::name_templates;
use llamatron_names::{file_format, fill, wav, words};
use llamatron_strings::{errors, named};

use crate::document::Document;
use crate::instrument_sound::Sound;
use crate::sound_spec::synth_spec;

/// Where install_fluidsynth.sh puts FluidSynth, the Apple Silicon Homebrew's and then an Intel Mac's, and its SoundFont.
const HOMEBREW_FLUIDSYNTHS: [&str; 2] =
    ["/opt/homebrew/bin/fluidsynth", "/usr/local/bin/fluidsynth"];
const FLUIDSYNTH_COMMAND: &str = words::FLUIDSYNTH;
const SOUNDFONT: &str = "soundfonts/GeneralUser-GS.sf2";
/// What turns FluidSynth off for a computer where it does not work.
const DISABLED_VARIABLE: &str = "NO_FLUIDSYNTH";
const SWITCHED_ON: &str = "1";
/// How FluidSynth's program plays a MIDI file into a WAV file, faster than real time.
const SAMPLE_RATE: u32 = 44100;
const RENDER_OPTIONS: [&str; 6] = ["-n", "-i", "-q", "-r", "44100", "-F"];
/// How long the built-in tracks ring on after the song's end.
const TAIL_SECONDS: f64 = 3.0;
/// What the backend's notes are, by their kind, and the instrument kind that is built in.
const NOTE_ON: i64 = 0;
const NOTE_OFF: i64 = 1;
const ALL_OFF: i64 = 2;
const SCENE_STARTED: i64 = 4;
const CONTROL: i64 = 5;
/// The song's tempo in two parts, coarse then fine, for a built-in instrument's LFOs that follow it (the backend's
/// engine/mod.rs).
const TEMPO_COARSE: i64 = 6;
const TEMPO_FINE: i64 = 7;
/// Playback starting, at the export's start, so that a built-in instrument's modulators run (the backend's PLAY_STARTED).
const PLAY_STARTED: i64 = 8;
const BUILT_IN: &str = TrackSetting::BUILT_IN;
/// A 16-bit sample's most, and the level a normalized file peaks at, 1 dB below full scale.
const HIGHEST_SAMPLE: f64 = 32767.0;
const LOWEST_SAMPLE: f64 = -32768.0;
const PEAK_DECIBELS: f64 = -1.0;
const CHANNELS: usize = 2;
/// The bytes of a 16-bit sample, a 32-bit float sample and a rate; and decibels as an amplitude, ten to the power of a
/// twentieth of them.
const PCM_BYTES: usize = 2;
const FLOAT_BYTES: usize = 4;
const RATE_BYTES: usize = 4;
const DECIBEL_BASE: f64 = 10.0;
const DECIBELS_A_DECADE: f64 = 20.0;

/// Where FluidSynth's program is: the Mac's own Homebrew's, else wherever PATH finds it.
pub fn fluidsynth_path() -> Option<PathBuf> {
    if let Some(found) = HOMEBREW_FLUIDSYNTHS
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
    {
        return Some(found);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|folder| folder.join(FLUIDSYNTH_COMMAND))
        .find(|path| path.is_file())
}

/// Where FluidSynth's SoundFont is.
pub fn soundfont_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(SOUNDFONT)
}

/// Whether FluidSynth and its SoundFont are both installed and FluidSynth is not turned off.
pub fn fluidsynth_installed() -> bool {
    if std::env::var(DISABLED_VARIABLE).is_ok_and(|value| value == SWITCHED_ON) {
        return false;
    }
    fluidsynth_path().is_some() && soundfont_path().is_file()
}

/// Write the current song's WAV file at a path: its FluidSynth tracks and its built-in tracks, mixed and normalized.
pub fn export(document: &Document, grid: &Grid, path: &Path) -> Result<(), String> {
    let setlist = document.get_setlist();
    let instrument_of = |track: &str| instrument_of(document, track);
    let sounding: Vec<&str> = grid
        .columns
        .iter()
        .filter(|column| !column.mute)
        .map(|column| column.name.as_str())
        .collect();
    let on_fluidsynth: Vec<String> = sounding
        .iter()
        .filter(|track| plays_on_fluidsynth(document, track))
        .map(|track| track.to_string())
        .collect();
    let drums_from = crate::settings::drums_from(setlist);
    let mut built_in = Vec::new();
    for track in &sounding {
        let Some(instrument) = instrument_of(track) else {
            continue;
        };
        if instrument
            .get_written(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            != Some(BUILT_IN)
        {
            continue;
        }
        let spec = synth_spec(&Sound::of(instrument), drums_from);
        if let Some(timed) = llamatron_exporters::midi::timed_track(grid, track).map_err(refusal)? {
            built_in.push((spec, timed));
        }
    }
    let (through_fluidsynth, _) = what_sounds(
        !on_fluidsynth.is_empty(),
        !built_in.is_empty(),
        fluidsynth_installed(),
    )?;

    let scratch = Scratch::new()?;
    let mut parts = Vec::new();
    if through_fluidsynth {
        let kept =
            |column: &llamatron_engine::realizer::GridColumn| on_fluidsynth.contains(&column.name);
        let (_, midi) =
            llamatron_exporters::midi::song_file_of(grid, &document.export_name(), true, &kept)
                .map_err(refusal)?;
        parts.push(read_wave(&render_fluidsynth(&scratch.folder, &midi)?)?);
    }
    if !built_in.is_empty() {
        let seconds =
            llamatron_exporters::midi::song_seconds(grid).map_err(refusal)? + TAIL_SECONDS;
        let rendered = scratch.folder.join("built_in.wav");
        render_built_in(&built_in, seconds, &rendered)?;
        parts.push(read_wave(&rendered)?);
    }
    write_mix(path, &parts)
}

/// A track's instrument in the current song, or None for a track with none.
fn instrument_of<'a>(
    document: &'a Document,
    track: &str,
) -> Option<&'a llamatron_model::objects::setlist::Instrument> {
    let name = document
        .song()
        .get_track(track)?
        .get_written(TrackSetting::INSTRUMENT)?
        .as_str()?
        .to_string();
    match document.get_setlist().get_item(Section::INSTRUMENTS, &name) {
        Some(Item::Instrument(instrument)) => Some(instrument),
        _ => None,
    }
}

/// Whether a track's instrument plays through FluidSynth.
fn plays_on_fluidsynth(document: &Document, track: &str) -> bool {
    instrument_of(document, track)
        .and_then(|held| held.get_written(InstrumentSetting::DEVICE))
        .and_then(Data::as_str)
        == Some(FLUIDSYNTH_DEVICE)
}

/// The current song's unmuted tracks whose instrument plays through FluidSynth, which a WAV export leaves silent where
/// FluidSynth is not installed.
pub fn fluidsynth_tracks(document: &Document) -> Vec<String> {
    unmuted_tracks_where(document, plays_on_fluidsynth)
}

/// The current song's unmuted tracks whose instrument is one of the built-in synths.
pub fn built_in_tracks(document: &Document) -> Vec<String> {
    unmuted_tracks_where(document, plays_on_built_in_synth)
}

/// The current song's unmuted tracks whose instrument passes a test.
fn unmuted_tracks_where(document: &Document, passes: fn(&Document, &str) -> bool) -> Vec<String> {
    let song = document.song();
    song.track_names()
        .into_iter()
        .filter(|track| {
            song.get_track(track).is_some_and(|held| {
                !held
                    .get_written(TrackSetting::MUTE)
                    .is_some_and(Data::is_true)
            })
        })
        .filter(|track| passes(document, track))
        .map(str::to_string)
        .collect()
}

/// Whether a track's instrument is one of the built-in synths.
fn plays_on_built_in_synth(document: &Document, track: &str) -> bool {
    instrument_of(document, track)
        .and_then(|held| held.get_written(InstrumentSetting::KIND))
        .and_then(Data::as_str)
        == Some(BUILT_IN)
}

/// Which parts of a WAV export sound: the FluidSynth tracks, where there are any and FluidSynth is installed, and the
/// built-in synths' tracks, where there are any; refused where neither sounds. A track with no instrument is silent and
/// asks nothing.
fn what_sounds(
    fluidsynth_tracks: bool,
    built_in_tracks: bool,
    installed: bool,
) -> Result<(bool, bool), String> {
    let through_fluidsynth = fluidsynth_tracks && installed;
    if through_fluidsynth || built_in_tracks {
        return Ok((through_fluidsynth, built_in_tracks));
    }
    if fluidsynth_tracks {
        return Err(errors::ERR_WAV_NEEDS_FLUIDSYNTH.to_string());
    }
    Err(errors::ERR_NO_FLUIDSYNTH_TRACKS.to_string())
}

/// A refused render's reason.
fn refusal(error: llamatron_engine::error::RenderError) -> String {
    match error {
        llamatron_engine::error::RenderError::Refused(problem) => problem,
    }
}

/// A folder of the export's own for its passing files, removed when the export is done.
struct Scratch {
    folder: PathBuf,
}

impl Scratch {
    /// A new, empty folder in the computer's temporary folder.
    fn new() -> Result<Scratch, String> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let folder = std::env::temp_dir().join(named(
            name_templates::WAV_SCRATCH_FOLDER,
            &[
                (fill::PROCESS, (std::process::id()).to_string().into()),
                (fill::STAMP, (stamp).to_string().into()),
            ],
        ));
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        Ok(Scratch { folder })
    }
}

impl Drop for Scratch {
    /// Remove the folder and what is left in it.
    fn drop(&mut self) {
        // Nothing is left to report a failure to on the way out; the folder is the temporary folder's to clear.
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Play the FluidSynth tracks' MIDI file into a WAV file in the scratch folder, and return its path.
fn render_fluidsynth(folder: &Path, midi: &[u8]) -> Result<PathBuf, String> {
    let program = fluidsynth_path().ok_or_else(|| errors::ERR_WAV_NEEDS_FLUIDSYNTH.to_string())?;
    let file = folder.join("song.mid");
    let played = folder.join("fluidsynth.wav");
    std::fs::write(&file, midi).map_err(|error| error.to_string())?;
    let finished = Command::new(program)
        .args(RENDER_OPTIONS)
        .arg(&played)
        .arg(soundfont_path())
        .arg(&file)
        .output()
        .map_err(|error| {
            named(
                errors::ERR_FLUIDSYNTH_RENDER_FAILED,
                &[(fill::PROBLEM, error.to_string().as_str().into())],
            )
        })?;
    if !finished.status.success() || !played.is_file() {
        let said = if finished.stderr.is_empty() {
            &finished.stdout
        } else {
            &finished.stderr
        };
        let problem = String::from_utf8_lossy(said).trim().to_string();
        return Err(named(
            errors::ERR_FLUIDSYNTH_RENDER_FAILED,
            &[(fill::PROBLEM, problem.as_str().into())],
        ));
    }
    Ok(played)
}

/// Render the built-in tracks through the backend's renderer, run here on this thread, into a WAV file of floats, as
/// fast as it can.
fn render_built_in(
    tracks: &[(Data, llamatron_exporters::midi::TimedTrack)],
    seconds: f64,
    path: &Path,
) -> Result<(), String> {
    let failed = |answer: &str| {
        named(
            errors::ERR_SYNTH_DAEMON_RENDER_FAILED,
            &[(fill::ANSWER, answer.into())],
        )
    };
    let (to_renderer, mut inbox) = std::sync::mpsc::channel::<rmpv::Value>();
    let message = |items: Vec<Data>| crate::msgpack::value_of(&Data::List(items));
    for (number, (spec, timed)) in tracks.iter().enumerate() {
        let number = Data::Whole(number as i128);
        let _ = to_renderer.send(message(vec![
            Data::text(TrackSetting::INSTRUMENT),
            number.clone(),
            spec.clone(),
        ]));
        let _ = to_renderer.send(message(vec![
            Data::text(file_format::SetlistSetting::NOTES),
            Data::List(offline_notes(&number, timed)),
        ]));
    }
    let _ = to_renderer.send(message(vec![
        Data::text(words::RENDER),
        Data::text(&path.display().to_string()),
        Data::Float(seconds),
    ]));
    let _ = to_renderer.send(message(vec![Data::text(words::CLOSE)]));
    drop(to_renderer);
    let answers = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = answers.clone();
    let output: llamatron_backend::daemon::Output =
        std::sync::Arc::new(move |answer: &rmpv::Value| {
            if let Ok(mut kept) = kept.lock() {
                kept.push(answer.clone());
            }
        });
    llamatron_backend::daemon::render(SAMPLE_RATE as f64, &output, &mut inbox);
    let answers = answers.lock().map(|held| held.clone()).unwrap_or_default();
    let rendered = answers.iter().any(|answer| {
        answer
            .as_array()
            .and_then(|items| items.first())
            .and_then(rmpv::Value::as_str)
            == Some(words::RENDERED)
    });
    if !rendered {
        let said = answers.last().map(ToString::to_string).unwrap_or_default();
        return Err(failed(&said));
    }
    Ok(())
}

/// A track's clip starts, notes and endings as the backend takes notes: seconds, kind, instrument, pitch and velocity.
fn offline_notes(number: &Data, timed: &llamatron_exporters::midi::TimedTrack) -> Vec<Data> {
    let note = |when: f64, kind: i64, pitch: i64, velocity: i64| {
        Data::List(vec![
            Data::Float(when),
            Data::Whole(kind as i128),
            number.clone(),
            Data::Whole(pitch as i128),
            Data::Whole(velocity as i128),
        ])
    };
    let song_start = 0.0;
    let mut notes = vec![note(song_start, PLAY_STARTED, 0, 0)];
    notes.extend(
        timed
            .scene_starts
            .iter()
            .map(|when| note(*when, SCENE_STARTED, 0, 0)),
    );
    for (when, pitch, velocity) in &timed.notes {
        let kind = if *velocity == 0 { NOTE_OFF } else { NOTE_ON };
        notes.push(note(*when, kind, *pitch, *velocity));
    }
    notes.extend(timed.endings.iter().map(|when| note(*when, ALL_OFF, 0, 0)));
    notes.extend(
        timed
            .controls
            .iter()
            .map(|(when, number, value)| note(*when, CONTROL, *number, *value)),
    );
    for (when, tempo) in &timed.tempos {
        let (coarse, fine) = crate::realtime::timeline::tempo_parts(*tempo);
        notes.push(note(*when, TEMPO_COARSE, 0, coarse));
        notes.push(note(*when, TEMPO_FINE, 0, fine));
    }
    notes
}

/// A WAV file's rate and samples as floats from -1 to 1, two to a frame: 16-bit PCM, as FluidSynth writes, or 32-bit
/// float, as llamatron-backend writes.
fn read_wave(path: &Path) -> Result<(u32, Vec<f64>), String> {
    let data = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let find = |tag: &[u8]| {
        data.windows(wav::CHUNK_ID_BYTES)
            .position(|window| window == tag)
    };
    let (Some(format), Some(body)) = (find(wav::FORMAT_CHUNK), find(wav::DATA_CHUNK)) else {
        return Err(named(
            errors::ERR_NOT_A_WAV_FILE,
            &[(fill::PATH, (path.display()).to_string().into())],
        ));
    };
    let read_u16 = |at: usize| u16::from_le_bytes([data[at], data[at + 1]]);
    let channels = read_u16(format + wav::CHANNELS_AT) as usize;
    let rate_at = format + wav::RATE_AT;
    let mut rate_bytes = [0u8; RATE_BYTES];
    rate_bytes.copy_from_slice(&data[rate_at..rate_at + RATE_BYTES]);
    let rate = u32::from_le_bytes(rate_bytes);
    let bits = read_u16(format + wav::BITS_AT);
    let samples: Vec<f64> = match bits {
        wav::FLOAT_BITS => data[body + wav::CHUNK_HEADER_BYTES..]
            .as_chunks::<FLOAT_BYTES>()
            .0
            .iter()
            .map(|bytes| f32::from_le_bytes(*bytes) as f64)
            .collect(),
        wav::PCM_BITS => data[body + wav::CHUNK_HEADER_BYTES..]
            .as_chunks::<PCM_BYTES>()
            .0
            .iter()
            .map(|bytes| i16::from_le_bytes(*bytes) as f64 / HIGHEST_SAMPLE)
            .collect(),
        _ => {
            let words = [
                (fill::PATH, path.display().to_string().as_str().into()),
                (fill::BITS, (bits as i64).into()),
            ];
            return Err(named(errors::ERR_NOT_16_BIT_WAVE, &words));
        }
    };
    // A mono file is spread to both sides, so that every part mixes as two channels.
    let samples = if channels == 1 {
        samples
            .iter()
            .flat_map(|sample| [*sample, *sample])
            .collect()
    } else {
        samples
    };
    Ok((rate, samples))
}

/// Write the parts' mix as a 16-bit stereo WAV file at full level, then normalize it so that its loudest moment is 1 dB below
/// full scale: the whole file moves by one amount, so that its quiet and loud parts keep their difference.
fn write_mix(path: &Path, parts: &[(u32, Vec<f64>)]) -> Result<(), String> {
    let rate = parts.first().map_or(SAMPLE_RATE, |(rate, _)| *rate);
    let length = parts
        .iter()
        .map(|(_, samples)| samples.len())
        .max()
        .unwrap_or(0);
    let mut mix = vec![0.0; length - length % CHANNELS];
    for (_, samples) in parts {
        for (place, sample) in samples.iter().enumerate().take(mix.len()) {
            mix[place] += sample;
        }
    }
    let loudest = mix
        .iter()
        .fold(0.0f64, |most, sample| most.max(sample.abs()));
    if loudest > 1.0 {
        for sample in mix.iter_mut() {
            *sample /= loudest;
        }
    }
    let whole: Vec<i16> = mix
        .iter()
        .map(|sample| (sample * HIGHEST_SAMPLE).round_ties_even() as i16)
        .collect();
    let peak = whole
        .iter()
        .map(|sample| (*sample as i32).abs())
        .max()
        .unwrap_or(0);
    let normalized: Vec<i16> = if peak == 0 {
        whole
    } else {
        let factor =
            HIGHEST_SAMPLE * DECIBEL_BASE.powf(PEAK_DECIBELS / DECIBELS_A_DECADE) / peak as f64;
        whole
            .iter()
            .map(|sample| {
                (*sample as f64 * factor)
                    .round_ties_even()
                    .clamp(LOWEST_SAMPLE, HIGHEST_SAMPLE) as i16
            })
            .collect()
    };
    let mut bytes = Vec::with_capacity(wav::HEADER_BYTES + normalized.len() * PCM_BYTES);
    let body = (normalized.len() * PCM_BYTES) as u32;
    bytes.extend(wav::RIFF_CHUNK);
    bytes.extend((wav::HEADER_AFTER_SIZE + body).to_le_bytes());
    bytes.extend(wav::WAVE_AND_FORMAT_CHUNK);
    bytes.extend(wav::FORMAT_CHUNK_SIZE.to_le_bytes());
    bytes.extend(wav::PCM_FORMAT.to_le_bytes());
    bytes.extend((CHANNELS as u16).to_le_bytes());
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * CHANNELS as u32 * PCM_BYTES as u32).to_le_bytes());
    bytes.extend((CHANNELS as u16 * PCM_BYTES as u16).to_le_bytes());
    bytes.extend(wav::PCM_BITS.to_le_bytes());
    bytes.extend(wav::DATA_CHUNK);
    bytes.extend(body.to_le_bytes());
    for sample in normalized {
        bytes.extend(sample.to_le_bytes());
    }
    let partial = path.with_extension("wav.part");
    std::fs::write(&partial, bytes).map_err(|error| format!("{}: {error}", partial.display()))?;
    std::fs::rename(&partial, path).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_tracks_export_without_fluidsynth_and_its_tracks_stay_silent() {
        let (fluidsynth_tracks, built_in_tracks, installed) = (true, true, false);
        assert_eq!(
            what_sounds(fluidsynth_tracks, built_in_tracks, installed),
            Ok((false, true))
        );
        let only_built_in = (false, true, false);
        assert_eq!(
            what_sounds(only_built_in.0, only_built_in.1, only_built_in.2),
            Ok((false, true))
        );
    }

    #[test]
    fn fluidsynth_tracks_sound_where_it_is_installed() {
        let (fluidsynth_tracks, built_in_tracks, installed) = (true, false, true);
        assert_eq!(
            what_sounds(fluidsynth_tracks, built_in_tracks, installed),
            Ok((true, false))
        );
    }

    #[test]
    fn an_export_where_nothing_can_sound_is_refused_saying_why() {
        let only_fluidsynth_missing = what_sounds(true, false, false);
        assert_eq!(
            only_fluidsynth_missing,
            Err(errors::ERR_WAV_NEEDS_FLUIDSYNTH.to_string())
        );
        let no_instrument_sounds = what_sounds(false, false, true);
        assert_eq!(
            no_instrument_sounds,
            Err(errors::ERR_NO_FLUIDSYNTH_TRACKS.to_string())
        );
    }
}
