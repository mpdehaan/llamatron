// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song recorded for the WAV export, where hardware synths are heard through audio inputs: played once in real time
//! by engines of its own, the whole mix that a person hears recorded, and started again where sound was lost.

use std::time::{Duration, Instant};

use llamatron_backend::engine::recording::Recording;
use llamatron_backend::export_progress::ExportProgress;
use llamatron_backend::protocol::answers::InputProblem;
use llamatron_document::Document;
use llamatron_engine::song_events::song_seconds;
use llamatron_strings::{errors, fill, messages, midi_devices, named, shown};

use crate::error::PlaybackError;
use crate::launches::Playback;
use crate::offline::{
    end_tail_gently, RenderedSound, SongToRender, PLUGIN_LOAD_DEADLINE, TAIL_SECONDS,
};
use crate::realtime::heard_inputs::{heard_device_names, input_problem_text};
use crate::realtime::transport::Transport;
use crate::unplayable_tracks::missing_inputs;

/// How many times a song is recorded at most, each time after the first since the one before it lost some sound.
const MOST_TRIES: usize = 3;
/// How often what plays is planned ahead and looked at.
const LOOK_EVERY: Duration = Duration::from_millis(5);
/// Old notes have died away once nothing louder than this, where full scale is 1, has been heard for a while, in seconds;
/// a synth that never falls silent is waited for no longer than the longest.
const QUIET_LEVEL: f32 = 0.003;
const QUIET_SECONDS: f64 = 1.0;
const LONGEST_WAIT_FOR_QUIET: Duration = Duration::from_secs(10);
/// How many seconds past the end of the tail the recording goes on, so that sound lost at the very end is told by then.
const LAST_LOOK_SECONDS: f64 = 1.0;
/// The scene a song starts from.
const FIRST_SCENE: usize = 0;
/// What is between the lines of a refusal that has several.
const LINE_BREAK: &str = "\n";
/// How many of the devices recorded the export's progress names, the rest counted.
const DEVICES_NAMED: usize = 3;

/// The current song recorded as it is heard, its tail ended gently, how far it has got said as it goes, from the start
/// again each time sound was lost. Refused where an audio input is missing, or goes, where the sound output goes or is
/// silenced, where sound was lost in every try, and once it is cancelled; every synth is silenced in each case.
pub fn record_song(
    song: &SongToRender<'_>,
    progress: &ExportProgress,
) -> Result<RenderedSound, PlaybackError> {
    let missing = missing_inputs(song.document);
    if !missing.is_empty() {
        return Err(PlaybackError::new(missing.join(LINE_BREAK)));
    }
    if let Some(refusal) = Transport::default().refusal(song.document) {
        return Err(PlaybackError::new(refusal.lines.join(LINE_BREAK)));
    }
    let song_seconds = song_seconds(song.grid)?;
    progress.begin(Duration::from_secs_f64(song_seconds + TAIL_SECONDS));
    for _ in 0..MOST_TRIES {
        progress.advance_to(Duration::ZERO);
        let mut recorder = SongRecorder::new(song.document, progress, song_seconds);
        let recorded = recorder.record();
        recorder.playback.silence(song.document);
        if let Some(sound) = recorded? {
            return Ok(sound);
        }
    }
    let fills = [(fill::COUNT, MOST_TRIES.into())];
    Err(PlaybackError::new(named(errors::ERR_WAV_SOUND_LOST, &fills)))
}

/// One try at recording a song: the engines that play it, how long it lasts, and what the export shows.
struct SongRecorder<'a> {
    document: &'a Document,
    progress: &'a ExportProgress,
    song_seconds: f64,
    playback: Playback,
}

impl<'a> SongRecorder<'a> {
    fn new(
        document: &'a Document,
        progress: &'a ExportProgress,
        song_seconds: f64,
    ) -> SongRecorder<'a> {
        SongRecorder { document, progress, song_seconds, playback: Playback::default() }
    }

    /// Wait until the plugins have loaded and old notes have died away, then record the song and its tail; none where
    /// some of the sound was lost.
    fn record(&mut self) -> Result<Option<RenderedSound>, PlaybackError> {
        let started = Instant::now();
        self.play_until(|playback| {
            let is_waiting = playback.has_plugin_loading();
            playback.transport().is_running()
                && (!is_waiting || started.elapsed() > PLUGIN_LOAD_DEADLINE)
        })?;
        let recording = Recording::default();
        let recorded_from = self.playback.transport_mut().record_mix(&recording)?;
        let rate = self.playback.transport().rate().ok_or_else(output_gone)?;
        let quiet = (QUIET_SECONDS * rate) as usize;
        let waited_from = Instant::now();
        self.play_until(|_| {
            let latest = recording.frame_count().checked_sub(quiet);
            latest.is_some_and(|latest| {
                recording.peak_from(latest) < QUIET_LEVEL
                    || waited_from.elapsed() > LONGEST_WAIT_FOR_QUIET
            })
        })?;
        let lost_before = self.playback.transport().dropouts();
        let transport = self.playback.transport_mut();
        transport.play_scene(self.document, FIRST_SCENE)?;
        let start = transport.play_start().ok_or_else(output_gone)?;
        let first = ((start - recorded_from) * rate).round().max(0.0) as usize;
        let length = ((self.song_seconds + TAIL_SECONDS) * rate).round() as usize;
        let last_look = (LAST_LOOK_SECONDS * rate) as usize;
        let progress = self.progress;
        let has_lost = |playback: &Playback| {
            playback.transport().dropouts() != lost_before || recording.has_lost()
        };
        self.play_until(|playback| {
            let done = recording.frame_count().saturating_sub(first);
            progress.advance_to(Duration::from_secs_f64(done as f64 / rate));
            has_lost(playback) || done >= length + last_look
        })?;
        if has_lost(&self.playback) {
            return Ok(None);
        }
        let frames = recording.take().into_iter().skip(first).take(length);
        let mut samples: Vec<f64> = frames.flatten().map(f64::from).collect();
        let rate = rate as u32;
        end_tail_gently(&mut samples, rate, self.song_seconds);
        Ok(Some(RenderedSound { rate, samples }))
    }

    /// Plan what plays ahead, again and again, until something is so of it; refused where the export is cancelled, and
    /// where an audio input or the sound output goes, or the output is silenced.
    fn play_until(
        &mut self,
        mut is_so: impl FnMut(&Playback) -> bool,
    ) -> Result<(), PlaybackError> {
        loop {
            if self.progress.is_cancelled() {
                return Err(PlaybackError::new(messages::MSG_EXPORT_CANCELLED.to_string()));
            }
            if self.playback.take_newly_muted() {
                return Err(PlaybackError::new(errors::ERR_WAV_SILENCED.to_string()));
            }
            if let Some(problem) = self.playback.tick(self.document) {
                return Err(PlaybackError::new(problem));
            }
            if let Some(problem) = self.playback.transport_mut().take_input_problem() {
                return Err(PlaybackError::new(not_recorded_text(problem)));
            }
            if self.playback.transport().has_lost_output() {
                return Err(output_gone());
            }
            if is_so(&self.playback) {
                return Ok(());
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }
}

/// The refusal of a recording whose sound output has gone.
fn output_gone() -> PlaybackError {
    PlaybackError::new(errors::ERR_WAV_OUTPUT_LOST.to_string())
}

/// What a person is told of an audio input that cannot be recorded.
fn not_recorded_text(problem: InputProblem) -> String {
    match problem {
        InputProblem::Lost(interface) => {
            let fills = [(fill::DEVICE, interface.as_str().into())];
            named(midi_devices::ERR_INPUT_NOT_CONNECTED, &fills)
        }
        other => input_problem_text(other),
    }
}

/// What the export of the current song does, in the words its progress shows: recording the synths heard through audio
/// inputs, by their names, or exporting.
pub fn export_action(document: &Document) -> String {
    let names = heard_device_names(document);
    match names.is_empty() {
        true => messages::MSG_EXPORTING.to_string(),
        false => {
            let names = shown::first_names(&names, DEVICES_NAMED);
            named(messages::MSG_RECORDING_DEVICES, &[(fill::NAMES, names.as_str().into())])
        }
    }
}
