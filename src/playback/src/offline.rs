// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song played offline, for the WAV export: its built-in and FluidSynth tracks, read back in seconds and rendered by
//! the backend's renderer here through the song's mixers as playing it does, into samples, its tail ended gently; and
//! where FluidSynth and its SoundFont are found.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use llamatron_backend::built_in_event::BuiltInEvent;
use llamatron_backend::constants::audio::STEREO;
use llamatron_backend::constants::wire::event::{CONTROL, NOTE_OFF, NOTE_ON};
use llamatron_backend::daemon::{render, OnBackendAnswer};
use llamatron_backend::engine::MidiTarget;
use llamatron_backend::export_progress::ExportProgress;
use llamatron_backend::plugin_process::PluginProcess;
use llamatron_backend::protocol::answers::{BackendAnswer, BackendError, RenderReport};
use llamatron_backend::protocol::live::PortKind;
use llamatron_backend::protocol::offline::{RenderRequest, ScheduledNote, TimedMidi};
use llamatron_backend::protocol::FluidSetup;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::saving::HOME;
use llamatron_document::Document;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::song_events::{song_seconds, TimedTrack};
use llamatron_math::Rational;
use llamatron_midi::{
    ALL_NOTES_OFF, CHANNEL_MASK, CONTROL_CHANGE, NOTE_OFF as NOTE_OFF_STATUS,
    NOTE_ON as NOTE_ON_STATUS, PAN_CONTROL, PROGRAM_CHANGE,
};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::track::{self, Track};
use llamatron_plugin_host::commands::{PluginAnswer, ProcessingMode};
use llamatron_strings::utils::pairs::{lookup, lookup_mut};
use llamatron_strings::{errors, fill, messages, named};
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::app_files::{app_file, running_program, APP_SOUNDFONT};
use crate::constants::environment;
use crate::engine_setup::{
    instrument_key, routed_instruments, start_controls, EngineSetup, RoutedInstrument,
};
use crate::error::PlaybackError;
use crate::plugins::{
    song_effects, song_plugins, start_song_plugin, track_effects_delay, PlayingEffect, SongPlugin,
    PLUGIN_LOAD_DEADLINE,
};
use crate::realtime::backend::{fluidsynth_library, FLUIDSYNTH_GAIN};
use crate::realtime::timeline::{
    gain_controls, tempo_controls, ControlValue, TrackOutput, SCENE_STARTED,
};
use crate::realtime::transport::{
    built_in_route, fluidsynth_port, opened_port, plugin_port, routes,
};
use crate::shared_instrument::timed_instrument;

/// Where install_fluidsynth.sh puts FluidSynth, the Apple Silicon Homebrew's and then an Intel Mac's, and its SoundFont.
const HOMEBREW_FLUIDSYNTHS: [&str; 2] =
    ["/opt/homebrew/bin/fluidsynth", "/usr/local/bin/fluidsynth"];
const SOUNDFONT: &str = "soundfonts/GeneralUser-GS.sf2";
/// What turns FluidSynth off for a computer where it does not work.
const DISABLED_VARIABLE: &str = "NO_FLUIDSYNTH";
const SWITCHED_ON: u8 = 1;
/// The rate the song is rendered at.
pub(crate) const SAMPLE_RATE: u32 = 44100;
/// The longest the sound rings on after the song's end, its level fading to nothing over that time, so that a tail
/// never ends in a click; it is cut sooner, right after the last sample still heard.
pub(crate) const TAIL_SECONDS: f64 = 10.0;
/// Quieter than this, a 16-bit file's last step below a half, a sample of the tail is no longer heard.
const HEARD_LEVEL: f64 = 1.0 / 65536.0;

/// A song played offline: its rate, and its samples from -1 to 1, left and right in turn.
pub struct RenderedSound {
    pub rate: u32,
    pub samples: Vec<f64>,
}

/// What an export plays: a document's current song, that song played into clips, and the seed it was, which its sound
/// also takes.
#[derive(Clone, Copy)]
pub struct SongToRender<'a> {
    pub document: &'a Document,
    pub grid: &'a ExportedSong,
    pub seed: i64,
}

impl<'a> SongToRender<'a> {
    pub fn new(document: &'a Document, grid: &'a ExportedSong, seed: i64) -> SongToRender<'a> {
        SongToRender { document, grid, seed }
    }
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

/// Where FluidSynth's SoundFont is: where LLAMATRON_SOUNDFONT says, else inside the app llamatron runs from, else in the
/// soundfonts folder of the home folder.
pub(crate) fn soundfont_path() -> PathBuf {
    let given = std::env::var_os(environment::LLAMATRON_SOUNDFONT);
    chosen_soundfont(given, &running_program(), std::env::var_os(HOME))
}

/// The SoundFont a given one names, else the one of the app a program is in, else the one in the soundfonts folder of a
/// home folder.
fn chosen_soundfont(given: Option<OsString>, program: &Path, home: Option<OsString>) -> PathBuf {
    given
        .map(PathBuf::from)
        .or_else(|| app_file(program, APP_SOUNDFONT))
        .unwrap_or_else(|| home.map(PathBuf::from).unwrap_or_default().join(SOUNDFONT))
}

/// Whether FluidSynth's library and its SoundFont are both installed and FluidSynth is not turned off.
pub fn fluidsynth_installed() -> bool {
    let switch = std::env::var(DISABLED_VARIABLE)
        .ok()
        .and_then(|value| Rational::parse_whole::<u8>(&value).ok());
    if switch == Some(SWITCHED_ON) {
        return false;
    }
    fluidsynth_library().is_some() && soundfont_path().is_file()
}

/// The current song played offline from the seed its grid was played into clips from: its FluidSynth tracks and its
/// built-in tracks through its mixers, its tail ended gently. How far it has got is said as it goes, of the song with
/// its longest tail; refused once it is cancelled.
pub fn render_song(
    song: &SongToRender<'_>,
    progress: &ExportProgress,
) -> Result<RenderedSound, PlaybackError> {
    let SongToRender { document, grid, seed } = *song;
    let song_seconds = song_seconds(grid)?;
    let seconds = song_seconds + TAIL_SECONDS;
    progress.begin(Duration::from_secs_f64(seconds));
    let sounding: Vec<TrackId> =
        grid.columns.iter().filter(|column| !column.mute).map(|column| column.id).collect();
    let on_fluidsynth: Vec<TrackId> =
        sounding.iter().copied().filter(|track| plays_on_fluidsynth(document, *track)).collect();
    let is_installed = fluidsynth_installed();
    check_heard(document, &playing_clips(grid, &sounding), is_installed)?;
    // Each built-in instrument that sounds plays a synth of its own, numbered in the order of the tracks that play them.
    let mut played = Vec::new();
    let mut built_in = Vec::new();
    for tracks in tracks_by_instrument(document, &sounding) {
        let track = tracks[0];
        let Some(instrument) = instrument_of(document, track).filter(|held| held.is_built_in())
        else {
            continue;
        };
        if let Some(timed) = timed_instrument(grid, &tracks)? {
            let name = document.song().track_name(track);
            let route = built_in_route(&name, built_in.len());
            played.push(RoutedInstrument {
                route,
                instrument,
                key: instrument_key(document, track),
            });
            built_in.push((track, timed));
        }
    }
    // The FluidSynth and plugin tracks take the channels, slots, submixers and effects that playing the song gives them.
    let mut routes = routes(document);
    routes.retain(|(track, route)| {
        route.port == fluidsynth_port() || (is_plugin_route(route) && sounding.contains(track))
    });
    played.extend(routed_instruments(document, &routes));
    let plugins = OfflinePlugins::new(song, &routes, &sounding, progress)?;
    let library = fluidsynth_library().filter(|_| is_installed && !on_fluidsynth.is_empty());
    let fluid = match library {
        Some(library) => {
            let instruments = tracks_by_instrument(document, &on_fluidsynth);
            let midi = fluid_midi(grid, (&instruments, &routes), &plugins)?;
            Some(FluidPart { library, midi })
        }
        None => None,
    };
    let offline = OfflineSong {
        setup: EngineSetup::new(document, &played, seed, &plugins.playing_effects())?,
        built_in,
        fluid,
        seconds,
        plugins,
    };
    let mut samples = render_offline(&offline, progress)?;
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

/// Some tracks of the current song by the instrument they play, those that play one together, in the tracks' order.
fn tracks_by_instrument(document: &Document, tracks: &[TrackId]) -> Vec<Vec<TrackId>> {
    let mut instruments: Vec<(Option<TrackId>, Vec<TrackId>)> = Vec::new();
    for track in tracks {
        let owner = document.song().instrument_owner(*track);
        match lookup_mut(&mut instruments, &owner) {
            Some(together) => together.push(*track),
            None => instruments.push((owner, vec![*track])),
        }
    }
    instruments.into_iter().map(|(_, together)| together).collect()
}

/// Whether a track's instrument plays through FluidSynth.
fn plays_on_fluidsynth(document: &Document, track: TrackId) -> bool {
    instrument_of(document, track).is_some_and(Instrument::uses_fluidsynth)
}

/// The current song's unmuted tracks whose instrument plays through FluidSynth.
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

/// The tracks among some that play a clip in the song; the others add no sound to a WAV export.
fn playing_clips(grid: &ExportedSong, tracks: &[TrackId]) -> Vec<TrackId> {
    let plays_clip = |track: &TrackId| grid.rows.iter().any(|row| row.clip_of(*track).is_some());
    tracks.iter().copied().filter(plays_clip).collect()
}

/// Refused where a WAV export would leave tracks that play clips silent, saying how many need FluidSynth, which is not
/// installed (3692, 3694), or would hold no sound, none of them playing through FluidSynth or a built-in synth.
fn check_heard(
    document: &Document,
    playing: &[TrackId],
    is_installed: bool,
) -> Result<(), PlaybackError> {
    let on_fluidsynth =
        playing.iter().filter(|track| plays_on_fluidsynth(document, **track)).count();
    if on_fluidsynth > 0 && !is_installed {
        return Err(PlaybackError::new(counted(on_fluidsynth, errors::ERR_TRACKS_NOT_EXPORTED)));
    }
    let has_built_in = playing.iter().any(|track| {
        plays_on_built_in_synth(document, *track)
            || instrument_of(document, *track).and_then(Instrument::played_plugin).is_some()
    });
    if on_fluidsynth == 0 && !has_built_in {
        return Err(PlaybackError::new(errors::ERR_NO_FLUIDSYNTH_TRACKS.to_string()));
    }
    Ok(())
}

/// What the WAV export plays, as the backend's renderer takes it: what the engine is told before the first note, the
/// notes of the built-in instruments, each by its synth's number and with a track that plays it, the FluidSynth tracks'
/// MIDI and how long to render.
struct OfflineSong {
    setup: EngineSetup,
    built_in: Vec<(TrackId, TimedTrack)>,
    fluid: Option<FluidPart>,
    seconds: f64,
    plugins: OfflinePlugins,
}

/// The plugins of a WAV export: each plugin track's plugin's process, started offline from the state the set saves,
/// with its slot and its tracks' MIDI; each plugin effect's; each sounding track's delay in seconds, its plugin's and
/// those of the plugin effects on its way out; and how much earlier than the rest the song starts, the largest delay,
/// so that each track is sent its notes early by its own delay and every track lines up to the sample (3933 A, 3982;
/// Ardour's playback offset, `libs/ardour/route.cc`, GPL-2.0-or-later).
struct OfflinePlugins {
    plugins: Vec<OfflinePlugin>,
    /// Each plugin effect's process, started offline and loaded, and the effect as its sound crosses through it.
    effects: Vec<(PluginProcess, PlayingEffect)>,
    delays: Vec<(TrackId, f64)>,
    lead: f64,
}

/// One plugin of a WAV export, with the tracks that play it, the MIDI they send it together and its delay in seconds.
struct OfflinePlugin {
    process: PluginProcess,
    slot: usize,
    tracks: Vec<TrackId>,
    midi: Vec<TimedMidi>,
    delay: f64,
}

impl OfflinePlugins {
    /// Each sounding plugin track's plugin and each plugin effect started offline and waited for, with the plugin
    /// tracks' MIDI, and the delay of each sounding track; a plugin not installed, or that does not load in its role,
    /// adds no sound, nor one still loading as the export is cancelled.
    fn new(
        song: &SongToRender<'_>,
        routes: &[(TrackId, TrackOutput)],
        sounding: &[TrackId],
        progress: &ExportProgress,
    ) -> Result<OfflinePlugins, PlaybackError> {
        let document = song.document;
        let plugins = offline_synths(song, routes, progress)?;
        let effects = offline_effects(document, progress);
        let playing: Vec<PlayingEffect> =
            effects.iter().map(|(_, effect)| effect.clone()).collect();
        let delay_of = |track: &TrackId| {
            let own = plugins.iter().find(|plugin| plugin.tracks.contains(track));
            let own = own.map_or(0.0, |plugin| plugin.delay);
            (*track, own + track_effects_delay(document, *track, (&playing, 0.0)))
        };
        let delays: Vec<(TrackId, f64)> = sounding.iter().map(delay_of).collect();
        let lead = delays.iter().map(|(_, delay)| *delay).fold(0.0, f64::max);
        Ok(OfflinePlugins { plugins, effects, delays, lead })
    }

    /// How much later than its own time a track's notes are sent, so that it lines up with the track of the largest
    /// delay: the lead less its own delay.
    fn shift(&self, track: TrackId) -> f64 {
        let own = self.delays.iter().find(|(each, _)| *each == track);
        self.lead - own.map_or(0.0, |(_, delay)| *delay)
    }

    /// The plugin effects the export's sounds cross through.
    fn playing_effects(&self) -> Vec<PlayingEffect> {
        self.effects.iter().map(|(_, effect)| effect.clone()).collect()
    }

    /// The requests that put each plugin in its slot and send it its tracks' MIDI, shifted by their own delay.
    fn requests(&self) -> Vec<RenderRequest> {
        let mut requests = Vec::new();
        for plugin in &self.plugins {
            let block = plugin.process.block().to_path_buf();
            requests.push(RenderRequest::Plugin { slot: plugin.slot, block });
            requests
                .push(RenderRequest::Midi(later_by(&plugin.midi, self.shift(plugin.tracks[0]))));
        }
        requests
    }
}

/// How late a plugin started offline plays, in seconds, once it has loaded; none where it did not load in time or in its
/// role, or the export was cancelled first.
fn loaded_delay(process: &PluginProcess, progress: &ExportProgress) -> Option<f64> {
    match process.wait_for_answer(PLUGIN_LOAD_DEADLINE, progress) {
        Some(PluginAnswer::Loaded { delay, .. }) => Some(f64::from(delay) / f64::from(SAMPLE_RATE)),
        _ => None,
    }
}

/// Each sounding plugin track's plugin started offline and waited for, with its tracks' MIDI and its delay; a plugin
/// not installed, or that does not load as a synth, adds no sound.
fn offline_synths(
    song: &SongToRender<'_>,
    routes: &[(TrackId, TrackOutput)],
    progress: &ExportProgress,
) -> Result<Vec<OfflinePlugin>, PlaybackError> {
    let document = song.document;
    let mut plugins = Vec::new();
    for plugin in song_plugins(document) {
        let port = plugin_port(plugin.slot);
        let played: Vec<&(TrackId, TrackOutput)> =
            routes.iter().filter(|(_, route)| route.port == port).collect();
        let Some((_, route)) = played.first() else {
            continue;
        };
        let tracks: Vec<TrackId> = played.iter().map(|(track, _)| *track).collect();
        let rate = f64::from(SAMPLE_RATE);
        let Ok(process) = start_song_plugin(document, &plugin, rate, ProcessingMode::Offline)
        else {
            continue;
        };
        let Some(delay) = loaded_delay(&process, progress) else {
            continue;
        };
        let target = MidiTarget::Plugin(plugin.slot);
        let timed = timed_instrument(song.grid, &tracks)?;
        let midi = timed.map(|timed| instrument_midi(route, &timed, target)).unwrap_or_default();
        plugins.push(OfflinePlugin { process, slot: plugin.slot, tracks, midi, delay });
    }
    Ok(plugins)
}

/// Each plugin effect of a document's current song, its process started offline from the state the set saves and
/// waited for; one not installed, or that does not load as an effect, passes the sound as it comes.
fn offline_effects(
    document: &Document,
    progress: &ExportProgress,
) -> Vec<(PluginProcess, PlayingEffect)> {
    let rate = f64::from(SAMPLE_RATE);
    let start = |plugin: SongPlugin| {
        let process = start_song_plugin(document, &plugin, rate, ProcessingMode::Offline).ok()?;
        let delay = loaded_delay(&process, progress)?;
        let block = process.block().to_path_buf();
        let effect = PlayingEffect { place: plugin.place, block, delay };
        Some((process, effect))
    };
    song_effects(document).into_iter().filter_map(start).collect()
}

/// MIDI messages each later by some seconds.
fn later_by(midi: &[TimedMidi], seconds: f64) -> Vec<TimedMidi> {
    let later = |message: &TimedMidi| TimedMidi { seconds: message.seconds + seconds, ..*message };
    midi.iter().map(later).collect()
}

/// Whether a route plays through a plugin's slot.
fn is_plugin_route(route: &TrackOutput) -> bool {
    matches!(opened_port(&route.port).kind, PortKind::Plugin { .. })
}

/// FluidSynth's library, which the renderer loads, and the MIDI its tracks send it, each track's shifted by its own.
struct FluidPart {
    library: PathBuf,
    midi: Vec<TimedMidi>,
}

/// The requests that tell the backend's renderer the song and render it: the engine's setup, each built-in instrument's
/// notes, FluidSynth with its SoundFont and MIDI, then the render.
fn offline_requests(song: &OfflineSong) -> Vec<RenderRequest> {
    let mut requests = song.setup.clone().into_requests();
    for (number, (track, timed)) in song.built_in.iter().enumerate() {
        let shift = song.plugins.shift(*track);
        let mut notes = offline_notes(number, timed);
        for note in &mut notes {
            note.seconds += shift;
        }
        requests.push(RenderRequest::Notes(notes));
    }
    if let Some(fluid) = &song.fluid {
        requests.push(RenderRequest::SoundFont(FluidSetup {
            library: fluid.library.display().to_string(),
            soundfont: soundfont_path().display().to_string(),
            gain: FLUIDSYNTH_GAIN,
        }));
        requests.push(RenderRequest::Midi(fluid.midi.clone()));
    }
    requests.extend(song.plugins.requests());
    requests.push(RenderRequest::Render { seconds: song.seconds + song.plugins.lead });
    requests.push(RenderRequest::Close);
    requests
}

/// Render the song through the backend's renderer, run here on this thread, as fast as it can: its samples, left and
/// right in turn; refused if the export was cancelled, or the renderer answers that anything failed, or that the sound
/// is not the whole song.
fn render_offline(
    song: &OfflineSong,
    progress: &ExportProgress,
) -> Result<Vec<f64>, PlaybackError> {
    let failed = |answer: &str| {
        PlaybackError::new(named(
            errors::ERR_SYNTH_DAEMON_RENDER_FAILED,
            &[(fill::ANSWER, answer.into())],
        ))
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
    render(SAMPLE_RATE as f64, &callback, &inbox, progress);
    if progress.is_cancelled() {
        return Err(PlaybackError::new(messages::MSG_EXPORT_CANCELLED.to_string()));
    }
    let answers: Vec<BackendAnswer> =
        answers.lock().map(|mut held| std::mem::take(&mut *held)).unwrap_or_default();
    if let Some(failure) = answers.iter().find_map(failure_of) {
        return Err(failed(&failure.reason));
    }
    let rendered = answers.iter().find_map(|answer| match answer {
        BackendAnswer::Rendered(report) => Some(report),
        _ => None,
    });
    let rendered = rendered.ok_or_else(|| failed(""))?;
    check_whole(rendered)?;
    // The song starts early by the plugins' largest delay, which is cut from the head.
    let head = (song.plugins.lead * f64::from(SAMPLE_RATE)).round() as usize * STEREO;
    let samples = rendered.samples().iter().skip(head);
    Ok(samples.map(|sample| f64::from(*sample)).collect())
}

/// Refused where a render left out a part of the song: the safety guard ended muting the output of a mix far too loud,
/// an instrument failed, or notes had no voice left to sound in.
fn check_whole(rendered: &RenderReport) -> Result<(), PlaybackError> {
    let missing = if rendered.is_muted {
        errors::ERR_WAV_SILENCED.to_string()
    } else if rendered.failures > 0 {
        errors::ERR_WAV_SYNTH_FAILED.to_string()
    } else if rendered.dropped_notes > 0 {
        counted(rendered.dropped_notes as usize, errors::ERR_WAV_NOTES_MISSING)
    } else {
        return Ok(());
    };
    Err(PlaybackError::new(missing))
}

/// The failure an answer of the renderer reports, or None for an answer that reports none.
fn failure_of(answer: &BackendAnswer) -> Option<&BackendError> {
    match answer {
        BackendAnswer::Failed(failure) => Some(failure),
        _ => None,
    }
}

/// The MIDI of FluidSynth's instruments, each given by the tracks that play it, on the channels their routes give them,
/// each shifted by its own delay (`shift`), which the renderer puts in the order it plays.
fn fluid_midi(
    grid: &ExportedSong,
    (instruments, routes): (&[Vec<TrackId>], &[(TrackId, TrackOutput)]),
    plugins: &OfflinePlugins,
) -> Result<Vec<TimedMidi>, PlaybackError> {
    let mut midi = Vec::new();
    for tracks in instruments {
        let Some(route) = lookup(routes, &tracks[0]) else { continue };
        if let Some(timed) = timed_instrument(grid, tracks)? {
            let own = instrument_midi(route, &timed, MidiTarget::FluidSynth);
            midi.extend(later_by(&own, plugins.shift(tracks[0])));
        }
    }
    Ok(midi)
}

/// The MIDI of one instrument of FluidSynth's or one plugin, for what plays it, as playing the song sends it: its
/// program and pan at each clip's start, its notes and CCs, every note ended where a CC ends them all, and the gain its
/// clips' fades set, which the renderer takes before FluidSynth or the plugin.
fn instrument_midi(route: &TrackOutput, timed: &TimedTrack, target: MidiTarget) -> Vec<TimedMidi> {
    let channel = u8::try_from(route.channel).unwrap_or(0) & CHANNEL_MASK;
    // Each data byte is limited to a byte's range, as the renderer takes it.
    let byte = |value: i64| value.clamp(0, i64::from(u8::MAX)) as u8;
    let at = |seconds: f64, kind: u8, first: i64, second: i64| TimedMidi {
        seconds,
        target,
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
    for note in timed.notes.iter().filter(|note| note.details.words_line.is_none()) {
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
        let told = gain_controls(*gain);
        midi.extend(told.map(|told| at(*seconds, CONTROL_CHANGE, told.number, told.value)));
    }
    midi
}

/// A track's clip starts, notes, endings, tempos and fades' gains as the backend takes notes: seconds, kind,
/// instrument, pitch and velocity, and a note's details.
fn offline_notes(instrument: usize, timed: &TimedTrack) -> Vec<ScheduledNote> {
    let note = |seconds: f64, kind: i64, pitch: i64, velocity: i64| ScheduledNote {
        seconds,
        kind,
        instrument,
        pitch: pitch as f64,
        velocity: velocity as f64,
        details: NoteDetails::default(),
    };
    // One of llamatron's own controllers, as the live sender's MIDI tells it.
    let told = |seconds: f64, controls: &[ControlValue]| -> Vec<ScheduledNote> {
        let event = |ControlValue { number, value }: &ControlValue| {
            let played = BuiltInEvent::from_midi(CONTROL_CHANGE, *number as u8, *value as u8)?;
            let BuiltInEvent { kind, pitch, velocity } = played;
            Some(ScheduledNote { pitch, velocity, ..note(seconds, kind, 0, 0) })
        };
        controls.iter().filter_map(event).collect()
    };
    let mut notes = Vec::new();
    if let Some(((song_start, tempo), changes)) = timed.tempos.split_first() {
        notes.extend(told(*song_start, &start_controls(*tempo)));
        notes.extend(changes.iter().flat_map(|(when, tempo)| told(*when, &tempo_controls(*tempo))));
    }
    let scene_start = [ControlValue::new(SCENE_STARTED)];
    notes.extend(timed.scene_starts.iter().flat_map(|when| told(*when, &scene_start)));
    for timed_note in &timed.notes {
        let kind = if timed_note.velocity == 0 { NOTE_OFF } else { NOTE_ON };
        let struck = note(timed_note.seconds, kind, timed_note.pitch, timed_note.velocity);
        notes.push(ScheduledNote { details: timed_note.details, ..struck });
    }
    let ending = [ControlValue::new(i64::from(ALL_NOTES_OFF))];
    notes.extend(timed.endings.iter().flat_map(|when| told(*when, &ending)));
    notes.extend(
        timed.controls.iter().map(|(when, number, value)| note(*when, CONTROL, *number, *value)),
    );
    notes.extend(timed.gains.iter().flat_map(|(when, gain)| told(*when, &gain_controls(*gain))));
    notes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_files::tests::program_of_app_with;
    use crate::app_files::tests::test_names::WITH_SOUNDFONT;

    #[test]
    fn the_soundfont_is_the_variables_then_the_apps_own_then_the_home_folders() {
        let given = "/usr/share/sounds/sf2/FluidR3_GM.sf2";
        let home = "/home/someone";
        let in_app = program_of_app_with(WITH_SOUNDFONT, &[APP_SOUNDFONT]);
        let chosen = chosen_soundfont(Some(given.into()), &in_app, Some(home.into()));
        assert_eq!(chosen, PathBuf::from(given));
        let own = chosen_soundfont(None, &in_app, Some(home.into()));
        assert_eq!(Some(own), app_file(&in_app, APP_SOUNDFONT));
        let in_no_app = Path::new("/usr/local/bin/llamatron");
        let otherwise = chosen_soundfont(None, in_no_app, Some(home.into()));
        assert_eq!(otherwise, PathBuf::from(home).join(SOUNDFONT));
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
