// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song played offline, for the WAV export: its built-in and FluidSynth tracks, read back in seconds and rendered by
//! the backend's renderer here through the song's mixers as playing it does, into samples, its tail ended gently; and
//! where FluidSynth and its SoundFont are found.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use llamatron_backend::constants::audio::STEREO;
use llamatron_backend::constants::wire::event::{
    ALL_OFF, CONTROL, FADE_COARSE, FADE_FINE, NOTE_OFF, NOTE_ON, PLAY_STARTED, SCENE_STARTED,
    TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_backend::daemon::{render, OnBackendAnswer};
use llamatron_backend::protocol::answers::{BackendAnswer, BackendError};
use llamatron_backend::protocol::offline::{RenderRequest, ScheduledNote, TimedMidi};
use llamatron_backend::protocol::FluidSetup;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_document::saving::HOME;
use llamatron_document::Document;
use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::song_events::{song_seconds, timed_track, TimedTrack};
use llamatron_midi::{
    control, ALL_NOTES_OFF, CHANNEL_MASK, CONTROL_CHANGE, KIND_MASK, NOTE_OFF as NOTE_OFF_STATUS,
    NOTE_ON as NOTE_ON_STATUS, PAN_CONTROL, PROGRAM_CHANGE,
};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::track::{self, Track};
use llamatron_strings::{errors, fill, named};
use llamatron_synthesis::dsp::PlaySeed;

use crate::constants::environment;
use crate::realtime::backend::{fluidsynth_library, FLUIDSYNTH_GAIN};
use crate::realtime::timeline::{fade_parts, tempo_parts, TrackOutput};
use crate::realtime::transport::{fluid_channels, fluidsynth_port, routes};
use crate::sound_spec::{mixers_spec, sound_seed, synth_spec, SetGiven};

/// Where install_fluidsynth.sh puts FluidSynth, the Apple Silicon Homebrew's and then an Intel Mac's, and its SoundFont.
const HOMEBREW_FLUIDSYNTHS: [&str; 2] =
    ["/opt/homebrew/bin/fluidsynth", "/usr/local/bin/fluidsynth"];
const SOUNDFONT: &str = "soundfonts/GeneralUser-GS.sf2";
/// What turns FluidSynth off for a computer where it does not work.
const DISABLED_VARIABLE: &str = "NO_FLUIDSYNTH";
const SWITCHED_ON: &str = "1";
/// The rate the song is rendered at.
const SAMPLE_RATE: u32 = 44100;
/// The longest the sound rings on after the song's end, its level fading to nothing over that time, so that a tail
/// never ends in a click; it is cut sooner, right after the last sample still heard.
const TAIL_SECONDS: f64 = 10.0;
/// Quieter than this, a 16-bit file's last step below a half, a sample of the tail is no longer heard.
const HEARD_LEVEL: f64 = 1.0 / 65536.0;

/// A song played offline: its rate, and its samples from -1 to 1, left and right in turn.
pub struct RenderedSound {
    pub rate: u32,
    pub samples: Vec<f64>,
}

/// Where FluidSynth's program is: the Mac's own Homebrew's, else wherever PATH finds it.
pub(crate) fn fluidsynth_path() -> Option<PathBuf> {
    if let Some(found) = HOMEBREW_FLUIDSYNTHS.iter().map(PathBuf::from).find(|path| path.is_file())
    {
        return Some(found);
    }
    // The program's name, as Homebrew's places end in it.
    let program = HOMEBREW_FLUIDSYNTHS.first().and_then(|place| Path::new(place).file_name())?;
    let path = std::env::var_os(environment::PATH)?;
    std::env::split_paths(&path).map(|folder| folder.join(program)).find(|path| path.is_file())
}

/// Where FluidSynth's SoundFont is: where LLAMATRON_SOUNDFONT says, else in the soundfonts folder of the home folder.
pub(crate) fn soundfont_path() -> PathBuf {
    chosen_soundfont(std::env::var_os(environment::LLAMATRON_SOUNDFONT), std::env::var_os(HOME))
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

/// The current song played offline from the seed its grid was played into clips from: its FluidSynth tracks and its
/// built-in tracks through its mixers, its tail ended gently.
pub fn render_song(
    document: &Document,
    grid: &ExportedSong,
    seed: i64,
) -> Result<RenderedSound, String> {
    let setlist = document.setlist();
    let instrument_of = |track: TrackId| instrument_of(document, track);
    let sounding: Vec<TrackId> =
        grid.columns.iter().filter(|column| !column.mute).map(|column| column.id).collect();
    let on_fluidsynth: Vec<TrackId> =
        sounding.iter().copied().filter(|track| plays_on_fluidsynth(document, *track)).collect();
    let mut built_in = Vec::new();
    for track in sounding.iter().copied() {
        let Some(instrument) = instrument_of(track) else {
            continue;
        };
        if !instrument.is_built_in() {
            continue;
        }
        let given = SetGiven::of(setlist, instrument);
        let spec = synth_spec(instrument, given).map_err(ValueError::into_message)?;
        if let Some(timed) = timed_track(grid, track).map_err(refusal)? {
            built_in.push((spec, timed));
        }
    }
    let (through_fluidsynth, _) =
        what_sounds(!on_fluidsynth.is_empty(), !built_in.is_empty(), fluidsynth_installed())?;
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
    let mixers = mixers_spec(document.song(), &fluid_channels(document.song(), &routes));
    let song = OfflineSong {
        seed: sound_seed(seed),
        built_in,
        fluid,
        mixers: mixers.map_err(ValueError::into_message)?,
        seconds: song_seconds + TAIL_SECONDS,
    };
    let mut samples = render_offline(&song)?;
    end_tail_gently(&mut samples, SAMPLE_RATE, song_seconds);
    Ok(RenderedSound { rate: SAMPLE_RATE, samples })
}

/// Fade what rings on after the song's end smoothly to nothing over the tail's longest time, and cut the samples right
/// after the last one still heard, so that a tail runs only as long as there is sound, never past its longest, and
/// never ends in a click. Samples are a stereo file's, left and right in turn.
pub(crate) fn end_tail_gently(samples: &mut Vec<f64>, rate: u32, song_seconds: f64) {
    let song_end = (song_seconds * f64::from(rate)).round() as usize * STEREO;
    let tail = (TAIL_SECONDS * f64::from(rate)) as usize * STEREO;
    let last_heard = samples.len().min(song_end + tail);
    for (place, sample) in samples.iter_mut().enumerate().take(last_heard).skip(song_end) {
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
fn instrument_of(document: &Document, track: TrackId) -> Option<&Instrument> {
    document.song().track_instrument(track)
}

/// Whether a track's instrument plays through FluidSynth.
fn plays_on_fluidsynth(document: &Document, track: TrackId) -> bool {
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

/// The names of the current song's unmuted tracks whose instrument passes a test.
fn unmuted_tracks_where(
    document: &Document,
    passes: fn(&Document, TrackId) -> bool,
) -> Vec<String> {
    let song = document.song();
    song.tracks()
        .iter()
        .filter(|held| !held.get(&track::MUTE))
        .filter(|held| passes(document, held.id()))
        .map(Track::name)
        .collect()
}

/// Whether a track's instrument is one of the built-in synths.
fn plays_on_built_in_synth(document: &Document, track: TrackId) -> bool {
    instrument_of(document, track).is_some_and(Instrument::is_built_in)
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

/// What the WAV export plays, as the backend's renderer takes it: the seed of its sound, the built-in tracks' sounds and
/// notes, the FluidSynth tracks' MIDI, the song's mixers and how long to render.
struct OfflineSong {
    seed: PlaySeed,
    built_in: Vec<(Data, TimedTrack)>,
    fluid: Option<FluidPart>,
    mixers: Data,
    seconds: f64,
}

/// FluidSynth's library, which the renderer loads, and the MIDI its tracks send it, in the order it plays.
struct FluidPart {
    library: PathBuf,
    midi: Vec<TimedMidi>,
}

/// Why a WAV export with FluidSynth tracks cannot play them.
fn needs_fluidsynth() -> String {
    errors::ERR_WAV_NEEDS_FLUIDSYNTH.to_string()
}

/// The requests that tell the backend's renderer the song and render it: the mixers, each built-in track's sound and
/// notes, FluidSynth with its SoundFont and MIDI, then the render.
fn offline_requests(song: &OfflineSong) -> Vec<RenderRequest> {
    let mut requests =
        vec![RenderRequest::PlaySeed(song.seed), RenderRequest::Mixers(song.mixers.clone())];
    for (number, (sound, timed)) in song.built_in.iter().enumerate() {
        requests.push(RenderRequest::Instrument { number, sound: sound.clone() });
        requests.push(RenderRequest::Notes(offline_notes(number, timed)));
    }
    if let Some(fluid) = &song.fluid {
        requests.push(RenderRequest::SoundFont(FluidSetup {
            library: fluid.library.display().to_string(),
            soundfont: soundfont_path().display().to_string(),
            gain: FLUIDSYNTH_GAIN,
        }));
        requests.push(RenderRequest::Midi(fluid.midi.clone()));
    }
    requests.push(RenderRequest::Render { seconds: song.seconds });
    requests.push(RenderRequest::Close);
    requests
}

/// Render the song through the backend's renderer, run here on this thread, as fast as it can: its samples, left and
/// right in turn; refused if the renderer answers that anything failed.
fn render_offline(song: &OfflineSong) -> Result<Vec<f64>, String> {
    let failed = |answer: &str| {
        named(errors::ERR_SYNTH_DAEMON_RENDER_FAILED, &[(fill::ANSWER, answer.into())])
    };
    let (to_renderer, inbox) = std::sync::mpsc::channel::<RenderRequest>();
    for request in offline_requests(song) {
        let _ = to_renderer.send(request);
    }
    drop(to_renderer);
    let answers = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = answers.clone();
    let callback: OnBackendAnswer = std::sync::Arc::new(move |answer: BackendAnswer| {
        if let Ok(mut kept) = kept.lock() {
            kept.push(answer);
        }
    });
    render(SAMPLE_RATE as f64, &callback, &inbox);
    let answers: Vec<BackendAnswer> =
        answers.lock().map(|mut held| std::mem::take(&mut *held)).unwrap_or_default();
    if let Some(failure) = answers.iter().find_map(failure_of) {
        return Err(failed(&failure.reason));
    }
    let rendered = answers.iter().find_map(|answer| match answer {
        BackendAnswer::Rendered(report) => Some(report.samples()),
        _ => None,
    });
    let samples = rendered.ok_or_else(|| failed(""))?;
    Ok(samples.iter().map(|sample| f64::from(*sample)).collect())
}

/// The failure an answer of the renderer reports, or None for an answer that reports none.
fn failure_of(answer: &BackendAnswer) -> Option<&BackendError> {
    match answer {
        BackendAnswer::Failed(failure) => Some(failure),
        _ => None,
    }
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

impl MidiOrder {
    /// Where a message stands among the messages of its moment.
    fn of(message: &TimedMidi) -> MidiOrder {
        match message.status & KIND_MASK {
            NOTE_OFF_STATUS => MidiOrder::NoteOff,
            NOTE_ON_STATUS => MidiOrder::NoteOn,
            PROGRAM_CHANGE => MidiOrder::Program,
            _ if message.first == ALL_NOTES_OFF => MidiOrder::Ending,
            _ => MidiOrder::Control,
        }
    }
}

/// The FluidSynth tracks' MIDI, on the channels their routes give them, in the order it plays.
fn fluid_midi(
    grid: &ExportedSong,
    tracks: &[TrackId],
    routes: &[(TrackId, TrackOutput)],
) -> Result<Vec<TimedMidi>, String> {
    let port = fluidsynth_port();
    let mut midi = Vec::new();
    for (track, route) in routes {
        if route.port != port || !tracks.contains(track) {
            continue;
        }
        if let Some(timed) = timed_track(grid, *track).map_err(refusal)? {
            midi.extend(track_midi(route, &timed));
        }
    }
    midi.sort_by(|one, other| {
        one.seconds.total_cmp(&other.seconds).then(MidiOrder::of(one).cmp(&MidiOrder::of(other)))
    });
    Ok(midi)
}

/// One FluidSynth track's MIDI, as playing the song sends it: its program and pan at each clip's start, its notes and
/// CCs, every note ended where a clip ends, and the gain its clips' fades set, which the renderer keeps from FluidSynth.
fn track_midi(route: &TrackOutput, timed: &TimedTrack) -> Vec<TimedMidi> {
    let channel = u8::try_from(route.channel).unwrap_or(0) & CHANNEL_MASK;
    // Each data byte is held to a byte's range, as the renderer takes it.
    let byte = |value: i64| value.clamp(0, i64::from(u8::MAX)) as u8;
    let at = |seconds: f64, kind: u8, first: i64, second: i64| TimedMidi {
        seconds,
        status: kind | channel,
        first: byte(first),
        second: byte(second),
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
    // A note saying a line of Words is a speech synth's alone.
    for note in timed.notes.iter().filter(|note| note.words_line.is_none()) {
        let kind = if note.velocity == 0 { NOTE_OFF_STATUS } else { NOTE_ON_STATUS };
        midi.push(at(note.seconds, kind, note.pitch, note.velocity));
    }
    for (seconds, number, value) in &timed.controls {
        midi.push(at(*seconds, CONTROL_CHANGE, *number, *value));
    }
    let all_notes_off = i64::from(ALL_NOTES_OFF);
    for seconds in &timed.endings {
        midi.push(at(*seconds, CONTROL_CHANGE, all_notes_off, 0));
    }
    for (seconds, gain) in &timed.gains {
        let (coarse, fine) = fade_parts(*gain);
        midi.push(at(*seconds, CONTROL_CHANGE, i64::from(control::FADE_COARSE), coarse));
        midi.push(at(*seconds, CONTROL_CHANGE, i64::from(control::FADE_FINE), fine));
    }
    midi
}

/// A track's clip starts, notes, endings, tempos and fades' gains as the backend takes notes: seconds, kind,
/// instrument, pitch and velocity, and a note's start the line of Words it says.
fn offline_notes(instrument: usize, timed: &TimedTrack) -> Vec<ScheduledNote> {
    let note = |seconds: f64, kind: i64, pitch: i64, velocity: i64| ScheduledNote {
        seconds,
        kind,
        instrument,
        pitch: pitch as f64,
        velocity: velocity as f64,
        words_line: None,
    };
    let song_start = 0.0;
    let mut notes = vec![note(song_start, PLAY_STARTED, 0, 0)];
    notes.extend(timed.scene_starts.iter().map(|when| note(*when, SCENE_STARTED, 0, 0)));
    for timed_note in &timed.notes {
        let kind = if timed_note.velocity == 0 { NOTE_OFF } else { NOTE_ON };
        let struck = note(timed_note.seconds, kind, timed_note.pitch, timed_note.velocity);
        notes.push(ScheduledNote { words_line: timed_note.words_line, ..struck });
    }
    notes.extend(timed.endings.iter().map(|when| note(*when, ALL_OFF, 0, 0)));
    notes.extend(
        timed.controls.iter().map(|(when, number, value)| note(*when, CONTROL, *number, *value)),
    );
    for (when, tempo) in &timed.tempos {
        let (coarse, fine) = tempo_parts(*tempo);
        notes.push(note(*when, TEMPO_COARSE, 0, coarse));
        notes.push(note(*when, TEMPO_FINE, 0, fine));
    }
    for (when, gain) in &timed.gains {
        let (coarse, fine) = fade_parts(*gain);
        notes.push(note(*when, FADE_COARSE, 0, coarse));
        notes.push(note(*when, FADE_FINE, 0, fine));
    }
    notes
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
        assert_eq!(what_sounds(fluidsynth_tracks, built_in_tracks, installed), Ok((false, true)));
        let only_built_in = (false, true, false);
        assert_eq!(
            what_sounds(only_built_in.0, only_built_in.1, only_built_in.2),
            Ok((false, true))
        );
    }

    #[test]
    fn fluidsynth_tracks_sound_where_it_is_installed() {
        let (fluidsynth_tracks, built_in_tracks, installed) = (true, false, true);
        assert_eq!(what_sounds(fluidsynth_tracks, built_in_tracks, installed), Ok((true, false)));
    }

    #[test]
    fn an_export_where_nothing_can_sound_is_refused_saying_why() {
        let (fluidsynth_tracks, built_in_tracks, installed) = (true, false, false);
        let only_fluidsynth_missing = what_sounds(fluidsynth_tracks, built_in_tracks, installed);
        assert_eq!(only_fluidsynth_missing, Err(errors::ERR_WAV_NEEDS_FLUIDSYNTH.to_string()));
        let (fluidsynth_tracks, built_in_tracks, installed) = (false, false, true);
        let no_instrument_sounds = what_sounds(fluidsynth_tracks, built_in_tracks, installed);
        assert_eq!(no_instrument_sounds, Err(errors::ERR_NO_FLUIDSYNTH_TRACKS.to_string()));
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
        assert!((long[halfway] - half_level).abs() < near, "{}", long[halfway]);
        let rings_for = 2.0;
        let mut short = ringing(rate, song_seconds, rings_for);
        let stops = short.len();
        short.extend(vec![0.0; (TAIL_SECONDS * f64::from(rate)) as usize * STEREO]);
        end_tail_gently(&mut short, rate, song_seconds);
        assert_eq!(short.len(), stops, "cut where the sound stops");
    }
}
