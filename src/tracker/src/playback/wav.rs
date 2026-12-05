// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export: the song's built-in and FluidSynth tracks, read back in seconds and rendered by the backend's renderer
//! here through the song's mixers as playing it does, into one 16-bit file, then normalized, its loudest moment 1 dB
//! below full scale, as the demos' WAV files are.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use llamatron_backend::daemon::{render, Output};
use llamatron_backend::dsp::{DECIBELS_A_DECADE, DECIBEL_BASE};
use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::Grid;
use llamatron_exporters::midi::{song_seconds, timed_track, TimedTrack};
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_names::file_format::{InstrumentSetting, TrackSetting};
use llamatron_names::midi::{
    ALL_NOTES_OFF, CHANNEL_MASK, CONTROL_CHANGE, KIND_MASK, NOTE_OFF as NOTE_OFF_STATUS,
    NOTE_ON as NOTE_ON_STATUS, PAN_CONTROL, PROGRAM_CHANGE,
};
use llamatron_names::wav::STEREO;
use llamatron_names::wire::event::{
    ALL_OFF, CONTROL, NOTE_OFF, NOTE_ON, PLAY_STARTED, SCENE_STARTED, TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_names::{
    command_names, environment, file_format, fill, name_templates, page_names, playback_names, wav,
    wire,
};
use llamatron_strings::{errors, named};

use crate::document::Document;
use crate::playback::instrument_sound::Sound;
use crate::playback::msgpack::value_of;
use crate::playback::realtime::backend::{fluidsynth_library, FLUIDSYNTH_GAIN};
use crate::playback::realtime::timeline::{tempo_parts, Route};
use crate::playback::realtime::transport::{fluid_channels, fluidsynth_port, routes};
use crate::playback::sound_spec::{mixers_spec, synth_spec};

/// Where install_fluidsynth.sh puts FluidSynth, the Apple Silicon Homebrew's and then an Intel Mac's, and its SoundFont.
const HOMEBREW_FLUIDSYNTHS: [&str; 2] =
    ["/opt/homebrew/bin/fluidsynth", "/usr/local/bin/fluidsynth"];
const SOUNDFONT: &str = "soundfonts/GeneralUser-GS.sf2";
/// What turns FluidSynth off for a computer where it does not work.
const DISABLED_VARIABLE: &str = "NO_FLUIDSYNTH";
const SWITCHED_ON: &str = "1";
/// The rate the WAV export renders at.
const SAMPLE_RATE: u32 = 44100;
/// The longest the sound rings on after the song's end, its level fading to nothing over that time, so that a tail
/// never ends in a click; it is cut sooner, right after the last sample still heard.
const TAIL_SECONDS: f64 = 10.0;
/// Quieter than this, a 16-bit file's last step below a half, a sample of the tail is no longer heard.
const HEARD_LEVEL: f64 = 1.0 / 65536.0;

/// A 16-bit sample's most, and the level a normalized file peaks at, 1 dB below full scale.
const HIGHEST_SAMPLE: f64 = 32767.0;
const LOWEST_SAMPLE: f64 = -32768.0;
const PEAK_DECIBELS: f64 = -1.0;
/// The bytes of a 16-bit sample, a 32-bit float sample and a rate; and decibels as an amplitude, ten to the power of a
/// twentieth of them.
const PCM_BYTES: usize = 2;
const FLOAT_BYTES: usize = 4;
const RATE_BYTES: usize = 4;

/// Where FluidSynth's program is: the Mac's own Homebrew's, else wherever PATH finds it.
pub fn fluidsynth_path() -> Option<PathBuf> {
    if let Some(found) = HOMEBREW_FLUIDSYNTHS
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
    {
        return Some(found);
    }
    let path = std::env::var_os(environment::PATH)?;
    std::env::split_paths(&path)
        .map(|folder| folder.join(page_names::FLUIDSYNTH))
        .find(|path| path.is_file())
}

/// Where FluidSynth's SoundFont is: where LLAMATRON_SOUNDFONT says, else in the soundfonts folder of the home folder.
pub fn soundfont_path() -> PathBuf {
    chosen_soundfont(
        std::env::var_os(environment::LLAMATRON_SOUNDFONT),
        std::env::var_os(environment::HOME),
    )
}

/// The SoundFont a given one names, else the one in the soundfonts folder of a home folder.
fn chosen_soundfont(given: Option<OsString>, home: Option<OsString>) -> PathBuf {
    match given {
        Some(given) => PathBuf::from(given),
        None => home.map(PathBuf::from).unwrap_or_default().join(SOUNDFONT),
    }
}

/// Whether FluidSynth's library and its SoundFont are both installed and FluidSynth is not turned off.
pub fn fluidsynth_installed() -> bool {
    if std::env::var(DISABLED_VARIABLE).is_ok_and(|value| value == SWITCHED_ON) {
        return false;
    }
    fluidsynth_library().is_some() && soundfont_path().is_file()
}

/// Write the current song's WAV file at a path: its FluidSynth tracks and its built-in tracks, mixed and normalized.
pub fn export(document: &Document, grid: &Grid, path: &Path) -> Result<(), String> {
    let setlist = document.setlist();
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
    let drums_from = crate::document::settings::drums_from(setlist);
    let mut built_in = Vec::new();
    for track in &sounding {
        let Some(instrument) = instrument_of(track) else {
            continue;
        };
        if instrument
            .stored_value(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            != Some(TrackSetting::BUILT_IN)
        {
            continue;
        }
        let spec = synth_spec(&Sound::of(instrument), drums_from);
        if let Some(timed) = timed_track(grid, track).map_err(refusal)? {
            built_in.push((spec, timed));
        }
    }
    let (through_fluidsynth, _) = what_sounds(
        !on_fluidsynth.is_empty(),
        !built_in.is_empty(),
        fluidsynth_installed(),
    )?;
    // The FluidSynth tracks take the channels, submixers and effects that playing the song gives them.
    let routes = routes(document);
    let fluid = if through_fluidsynth {
        Some(FluidPart {
            library: fluidsynth_library().ok_or_else(needs_fluidsynth)?,
            midi: fluid_midi(grid, &on_fluidsynth, &routes)?,
        })
    } else {
        None
    };
    let song_seconds = song_seconds(grid).map_err(refusal)?;
    let song = OfflineSong {
        built_in,
        fluid,
        mixers: mixers_spec(document.song(), &fluid_channels(document.song(), &routes)),
        seconds: song_seconds + TAIL_SECONDS,
    };
    let scratch = Scratch::new()?;
    let rendered = scratch.folder.join("song.wav");
    render_offline(&song, &rendered)?;
    let (rate, mut samples) = read_wave(&rendered)?;
    end_tail_gently(&mut samples, rate, song_seconds);
    write_mix(path, &[(rate, samples)])
}

/// Fade what rings on after the song's end smoothly to nothing over the tail's longest time, and cut the samples right
/// after the last one still heard, so that a tail runs only as long as there is sound, never past its longest, and
/// never ends in a click. Samples are a stereo file's, left and right in turn.
pub(crate) fn end_tail_gently(samples: &mut Vec<f64>, rate: u32, song_seconds: f64) {
    let song_end = (song_seconds * f64::from(rate)).round() as usize * STEREO;
    let tail = (TAIL_SECONDS * f64::from(rate)) as usize * STEREO;
    let last_heard = samples.len().min(song_end + tail);
    for (place, sample) in samples
        .iter_mut()
        .enumerate()
        .take(last_heard)
        .skip(song_end)
    {
        let gone = (place - song_end) as f64 / tail as f64;
        *sample *= 0.5 * (1.0 + (std::f64::consts::PI * gone).cos());
    }
    let heard_until = samples[..last_heard]
        .iter()
        .rposition(|sample| sample.abs() >= HEARD_LEVEL)
        .map_or(0, |place| place + 1);
    let kept = heard_until.max(song_end.min(last_heard));
    let whole_frames = kept.div_ceil(STEREO) * STEREO;
    samples.truncate(whole_frames.min(last_heard));
}

/// A track's instrument in the current song, or None for a track with none.
fn instrument_of<'a>(document: &'a Document, track: &str) -> Option<&'a Instrument> {
    document.song().track_instrument(track)
}

/// Whether a track's instrument plays through FluidSynth.
fn plays_on_fluidsynth(document: &Document, track: &str) -> bool {
    instrument_of(document, track).is_some_and(Instrument::uses_fluidsynth)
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
            song.track(track).is_some_and(|held| {
                !held
                    .stored_value(TrackSetting::MUTE)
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
        .and_then(|held| held.stored_value(InstrumentSetting::KIND))
        .and_then(Data::as_str)
        == Some(TrackSetting::BUILT_IN)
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
fn refusal(error: RenderError) -> String {
    match error {
        RenderError::Refused(problem) => problem,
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

/// What the WAV export plays, as the backend's renderer takes it: the built-in tracks' sounds and notes, the FluidSynth
/// tracks' MIDI, the song's mixers and how long to render.
struct OfflineSong {
    built_in: Vec<(Data, TimedTrack)>,
    fluid: Option<FluidPart>,
    mixers: Data,
    seconds: f64,
}

/// FluidSynth's library, which the renderer loads, and the MIDI its tracks send it, in the order it plays.
struct FluidPart {
    library: PathBuf,
    midi: Vec<Data>,
}

/// Why a WAV export with FluidSynth tracks cannot play them.
fn needs_fluidsynth() -> String {
    errors::ERR_WAV_NEEDS_FLUIDSYNTH.to_string()
}

/// The messages that tell the backend's renderer the song and render it into a file: the mixers, each built-in track's
/// sound and notes, FluidSynth with its SoundFont and MIDI, then the render.
fn offline_messages(song: &OfflineSong, path: &Path) -> Vec<rmpv::Value> {
    let message = |items: Vec<Data>| value_of(&Data::List(items));
    let mut messages = vec![message(vec![Data::text(wire::MIXERS), song.mixers.clone()])];
    for (number, (spec, timed)) in song.built_in.iter().enumerate() {
        let number = Data::Whole(number as i128);
        messages.push(message(vec![
            Data::text(TrackSetting::INSTRUMENT),
            number.clone(),
            spec.clone(),
        ]));
        messages.push(message(vec![
            Data::text(file_format::SetlistSetting::NOTES),
            Data::List(offline_notes(&number, timed)),
        ]));
    }
    if let Some(fluid) = &song.fluid {
        messages.push(message(vec![
            Data::text(wire::SOUNDFONT),
            Data::text(&fluid.library.display().to_string()),
            Data::text(&soundfont_path().display().to_string()),
            Data::Float(FLUIDSYNTH_GAIN),
        ]));
        messages.push(message(vec![
            Data::text(wire::MIDI),
            Data::List(fluid.midi.clone()),
        ]));
    }
    messages.push(message(vec![
        Data::text(command_names::RENDER),
        Data::text(&path.display().to_string()),
        Data::Float(song.seconds),
    ]));
    messages.push(message(vec![Data::text(playback_names::CLOSE)]));
    messages
}

/// Render the song through the backend's renderer, run here on this thread, into a WAV file of floats, as fast as it
/// can; refused if the renderer answers that anything failed.
fn render_offline(song: &OfflineSong, path: &Path) -> Result<(), String> {
    let failed = |answer: &str| {
        named(
            errors::ERR_SYNTH_DAEMON_RENDER_FAILED,
            &[(fill::ANSWER, answer.into())],
        )
    };
    let (to_renderer, mut inbox) = std::sync::mpsc::channel::<rmpv::Value>();
    for message in offline_messages(song, path) {
        let _ = to_renderer.send(message);
    }
    drop(to_renderer);
    let answers = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = answers.clone();
    let output: Output = std::sync::Arc::new(move |answer: &rmpv::Value| {
        if let Ok(mut kept) = kept.lock() {
            kept.push(answer.clone());
        }
    });
    render(SAMPLE_RATE as f64, &output, &mut inbox);
    let answers = answers.lock().map(|held| held.clone()).unwrap_or_default();
    if let Some(failure) = answers
        .iter()
        .find(|answer| answer_kind(answer) == Some(wire::FAILED))
    {
        return Err(failed(&failure.to_string()));
    }
    let rendered = answers
        .iter()
        .any(|answer| answer_kind(answer) == Some(playback_names::RENDERED));
    if !rendered {
        let said = answers.last().map(ToString::to_string).unwrap_or_default();
        return Err(failed(&said));
    }
    Ok(())
}

/// The kind an answer of the renderer names first.
fn answer_kind(answer: &rmpv::Value) -> Option<&str> {
    answer
        .as_array()
        .and_then(|items| items.first())
        .and_then(rmpv::Value::as_str)
}

/// The order messages of one moment are sent to FluidSynth in: a clip's end before the next clip's start, a note's end
/// before a note that starts, and a program and CCs before the notes they change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MidiOrder {
    Ending,
    NoteOff,
    Program,
    Control,
    NoteOn,
}

/// One MIDI message for FluidSynth, timed in seconds from the song's start.
struct TimedMidi {
    seconds: f64,
    status: u8,
    first: i64,
    second: i64,
}

impl TimedMidi {
    /// Where the message stands among the messages of its moment.
    fn order(&self) -> MidiOrder {
        match self.status & KIND_MASK {
            NOTE_OFF_STATUS => MidiOrder::NoteOff,
            NOTE_ON_STATUS => MidiOrder::NoteOn,
            PROGRAM_CHANGE => MidiOrder::Program,
            _ if self.first == i64::from(ALL_NOTES_OFF) => MidiOrder::Ending,
            _ => MidiOrder::Control,
        }
    }

    /// The message as the renderer takes it: seconds, status and two data bytes.
    fn to_data(&self) -> Data {
        Data::List(vec![
            Data::Float(self.seconds),
            Data::whole(i64::from(self.status)),
            Data::whole(self.first),
            Data::whole(self.second),
        ])
    }
}

/// The FluidSynth tracks' MIDI, on the channels their routes give them, in the order it plays.
fn fluid_midi(
    grid: &Grid,
    tracks: &[String],
    routes: &[(String, Route)],
) -> Result<Vec<Data>, String> {
    let port = fluidsynth_port();
    let mut midi = Vec::new();
    for (track, route) in routes {
        if route.port != port || !tracks.contains(track) {
            continue;
        }
        if let Some(timed) = timed_track(grid, track).map_err(refusal)? {
            midi.extend(track_midi(route, &timed));
        }
    }
    midi.sort_by(|one, other| {
        one.seconds
            .total_cmp(&other.seconds)
            .then(one.order().cmp(&other.order()))
    });
    Ok(midi.iter().map(TimedMidi::to_data).collect())
}

/// One FluidSynth track's MIDI, as playing the song sends it: its program and pan at each clip's start, its notes and
/// CCs, and every note ended where a clip ends.
fn track_midi(route: &Route, timed: &TimedTrack) -> Vec<TimedMidi> {
    let channel = u8::try_from(route.channel).unwrap_or(0) & CHANNEL_MASK;
    let at = |seconds: f64, kind: u8, first: i64, second: i64| TimedMidi {
        seconds,
        status: kind | channel,
        first,
        second,
    };
    let mut midi = Vec::new();
    for start in &timed.scene_starts {
        if let Some(program) = route.program {
            midi.push(at(*start, PROGRAM_CHANGE, program, 0));
        }
        if let Some(pan) = route.pan {
            midi.push(at(*start, CONTROL_CHANGE, i64::from(PAN_CONTROL), pan));
        }
    }
    for (seconds, pitch, velocity) in &timed.notes {
        let kind = if *velocity == 0 {
            NOTE_OFF_STATUS
        } else {
            NOTE_ON_STATUS
        };
        midi.push(at(*seconds, kind, *pitch, *velocity));
    }
    for (seconds, number, value) in &timed.controls {
        midi.push(at(*seconds, CONTROL_CHANGE, *number, *value));
    }
    let all_notes_off = i64::from(ALL_NOTES_OFF);
    for seconds in &timed.endings {
        midi.push(at(*seconds, CONTROL_CHANGE, all_notes_off, 0));
    }
    midi
}

/// A track's clip starts, notes and endings as the backend takes notes: seconds, kind, instrument, pitch and velocity.
fn offline_notes(number: &Data, timed: &TimedTrack) -> Vec<Data> {
    let note = |when: f64, kind: i64, pitch: i64, velocity: i64| {
        Data::List(vec![
            Data::Float(when),
            Data::whole(kind),
            number.clone(),
            Data::whole(pitch),
            Data::whole(velocity),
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
        let (coarse, fine) = tempo_parts(*tempo);
        notes.push(note(*when, TEMPO_COARSE, 0, coarse));
        notes.push(note(*when, TEMPO_FINE, 0, fine));
    }
    notes
}

/// A WAV file's rate and samples as floats from -1 to 1, two to a frame: 16-bit PCM, as FluidSynth writes, or 32-bit
/// float, as llamatron-backend writes.
pub fn read_wave(path: &Path) -> Result<(u32, Vec<f64>), String> {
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
    let mut mix = vec![0.0; length - length % STEREO];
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
    bytes.extend((STEREO as u16).to_le_bytes());
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * STEREO as u32 * PCM_BYTES as u32).to_le_bytes());
    bytes.extend((STEREO as u16 * PCM_BYTES as u16).to_le_bytes());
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
    fn the_soundfont_variable_names_the_soundfont_and_the_home_folder_holds_it_otherwise() {
        let given = "/usr/share/sounds/sf2/FluidR3_GM.sf2";
        let home = "/home/someone";
        let chosen = chosen_soundfont(Some(given.into()), Some(home.into()));
        assert_eq!(chosen, PathBuf::from(given));
        let otherwise = chosen_soundfont(None, Some(home.into()));
        assert_eq!(otherwise, PathBuf::from(home).join(SOUNDFONT));
    }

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

    /// A stereo sound at full level for a song of some seconds, ringing on for some seconds more.
    fn ringing(rate: u32, song_seconds: f64, rings_for: f64) -> Vec<f64> {
        let frames = ((song_seconds + rings_for) * f64::from(rate)) as usize;
        vec![1.0; frames * STEREO]
    }

    /// What rings on after the song is faded to nothing over the tail's longest time and cut by then; a sound that stops
    /// sooner is cut where it stops; the song itself is never touched.
    #[test]
    fn a_tail_fades_to_nothing_within_its_longest_and_ends_where_its_sound_does() {
        let rate = 1000;
        let song_seconds = 1.0;
        let song_end = (song_seconds * f64::from(rate)) as usize * STEREO;
        let mut long = ringing(rate, song_seconds, 2.0 * TAIL_SECONDS);
        end_tail_gently(&mut long, rate, song_seconds);
        let longest = song_end + (TAIL_SECONDS * f64::from(rate)) as usize * STEREO;
        assert!(long.len() <= longest, "{} against {longest}", long.len());
        assert!(long[..song_end].iter().all(|sample| *sample == 1.0));
        let last = long.last().copied().unwrap_or_default();
        assert!(last.abs() < HEARD_LEVEL * 2.0, "it ends at {last}");
        let halfway = song_end + (longest - song_end) / 2;
        let (near, half_level) = (0.01, 0.5);
        assert!(
            (long[halfway] - half_level).abs() < near,
            "{}",
            long[halfway]
        );
        let rings_for = 2.0;
        let mut short = ringing(rate, song_seconds, rings_for);
        let stops = short.len();
        short.extend(vec![
            0.0;
            (TAIL_SECONDS * f64::from(rate)) as usize * STEREO
        ]);
        end_tail_gently(&mut short, rate, song_seconds);
        assert_eq!(short.len(), stops, "cut where the sound stops");
    }
}
