// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measurement of a MIDI device's latency: a few short notes sent to the device, its audio input recorded meanwhile
//! by an engine of its own, and the time from each note to its sound.

use llamatron_backend::constants::audio::STEREO;
use llamatron_backend::engine::recording::{RecordedSource, Recording};
use llamatron_backend::protocol::live::RecordingSetup;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_midi::MIN_CHANNEL;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::midi_devices::settings::{AUDIO_INPUT, MIDI_CHANNEL, MIDI_DEVICE};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_strings::{fill, midi_devices, named};
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::error::PlaybackError;
use crate::realtime::backend::{output_port_names, BackendSender};
use crate::realtime::device_routes::input_port;
use crate::realtime::heard_inputs::{device_input, input_problem_text, HeardInput};
use crate::realtime::player::Sender as _;
use crate::realtime::sound_devices::connected_inputs;
use crate::realtime::timeline::{ClipTag, TimelineEvent, NOTE_OFF, NOTE_ON};
use crate::realtime::transport::opened_port;

/// The notes played: how many, how many seconds from one to the next, how long each lasts, its pitch, middle C, and how
/// hard it is struck.
const NOTES: usize = 5;
const NOTE_SPACING: f64 = 0.7;
const NOTE_SECONDS: f64 = 0.1;
const NOTE_PITCH: i64 = 60;
const NOTE_VELOCITY: i64 = 110;
/// How many seconds after the engine starts the first note is sent, so that the audio input plays by then.
const LEAD_IN: f64 = 1.0;
/// How many seconds before each note the input is listened to for what sounds already.
const QUIET_SECONDS: f64 = 0.1;
/// The slot of the engine the audio input plays in, its only one.
const SLOT: usize = 0;
/// A note is heard from its first sample this many times louder than what sounded before it, this share of its loudest
/// one, and this loud at least, where full scale is 1.
const TIMES_THE_QUIET: f32 = 4.0;
const SHARE_OF_PEAK: f32 = 0.1;
const LEAST_HEARD: f32 = 0.001;
/// How many of the notes must be heard for the latency to be known.
const LEAST_NOTES: usize = 3;

/// A measurement under way: the device as it is measured, the engine that plays and records it, and the recording.
pub(crate) struct LatencyMeasurement {
    device: MidiDevice,
    sender: BackendSender,
    recording: Recording,
}

impl LatencyMeasurement {
    /// Start playing the notes on a device and recording its audio input; refused where its MIDI device or its audio
    /// input is not connected, or the engine does not start.
    pub(crate) fn start(device: &MidiDevice) -> Result<LatencyMeasurement, PlaybackError> {
        let refused = |text: &str, device: &str| {
            PlaybackError::new(named(text, &[(fill::DEVICE, device.into())]))
        };
        let port = device.own(&MIDI_DEVICE);
        let port =
            port.ok_or_else(|| PlaybackError::new(midi_devices::ERR_NO_MIDI_DEVICE.to_string()))?;
        if !output_port_names().contains(&port) {
            return Err(refused(midi_devices::ERR_MIDI_NOT_CONNECTED, &port));
        }
        let interface = device.own(&AUDIO_INPUT).unwrap_or_default();
        let input = device_input(device, &connected_inputs())
            .ok_or_else(|| refused(midi_devices::ERR_INPUT_NOT_CONNECTED, &interface))?;
        let ports = [opened_port(&port), opened_port(&input_port(SLOT))];
        let mut sender = BackendSender::start(&ports)?;
        sender.play_input(SLOT, Some(&HeardInput { slot: SLOT, latency: 0.0, input }));
        let recording = Recording::default();
        sender.record(Some(RecordingSetup {
            source: RecordedSource::Input(SLOT),
            start: LEAD_IN - QUIET_SECONDS,
            recording: recording.clone(),
        }));
        sender.add(notes(&port, device.get(&MIDI_CHANNEL) - MIN_CHANNEL));
        Ok(LatencyMeasurement { device: device.clone(), sender, recording })
    }

    /// The device as it is measured.
    pub(crate) fn device(&self) -> &MidiDevice {
        &self.device
    }

    /// The device's latency in whole milliseconds, once the last note has been recorded, none until then; refused where
    /// the notes are not heard, or the engine or the audio input stops.
    pub(crate) fn take_result(&self) -> Option<Result<i64, PlaybackError>> {
        if let Some(problem) = self.sender.take_input_problem() {
            return Some(Err(PlaybackError::new(input_problem_text(problem))));
        }
        let rate = self.sender.rate();
        let wanted = ((NOTES as f64 * NOTE_SPACING + QUIET_SECONDS) * rate) as usize;
        if self.recording.frame_count() < wanted && self.sender.is_running() {
            return None;
        }
        let latency = latency_of_notes(&self.recording.take(), rate);
        Some(latency.ok_or_else(|| PlaybackError::new(midi_devices::MSG_NOTHING_HEARD.to_string())))
    }
}

/// The notes, each struck and let go, as they are sent to a port's channel.
fn notes(port: &str, channel: i64) -> Vec<TimelineEvent> {
    let track = TrackId::first_free(std::iter::empty());
    let event = |seconds: f64, kind: i64, value: i64| TimelineEvent {
        whole: Rational::ZERO,
        seconds,
        port: port.to_string(),
        channel,
        kind,
        number: NOTE_PITCH,
        value,
        tag: ClipTag::from_keys(track),
        switch: false,
        details: NoteDetails::default(),
    };
    let struck = (0..NOTES).map(|note| LEAD_IN + note as f64 * NOTE_SPACING);
    let note = |at: f64| [event(at, NOTE_ON, NOTE_VELOCITY), event(at + NOTE_SECONDS, NOTE_OFF, 0)];
    struck.flat_map(note).collect()
}

/// How many whole milliseconds after its note each sound starts, in the middle of what the notes heard say; none where
/// too few of them are heard.
fn latency_of_notes(recorded: &[[f32; STEREO]], rate: f64) -> Option<i64> {
    let quiet = (QUIET_SECONDS * rate).round() as usize;
    let spacing = (NOTE_SPACING * rate).round() as usize;
    let windows = (0..NOTES).filter_map(|note| recorded.get(note * spacing..));
    let windows = windows.map(|rest| rest.get(..quiet + spacing).unwrap_or(rest));
    let mut heard: Vec<usize> = windows.filter_map(|window| onset(window, quiet)).collect();
    heard.sort_unstable();
    let middle = heard.get(heard.len() / 2).filter(|_| heard.len() >= LEAST_NOTES)?;
    Some((*middle as f64 / rate * MILLISECONDS_A_SECOND).round() as i64)
}

/// How many frames after a note is sent its sound starts, in what is recorded from a while before the note until a while
/// before the next one is sent; none where nothing louder than what sounded before it is heard.
fn onset(window: &[[f32; STEREO]], quiet: usize) -> Option<usize> {
    let loudness =
        |frame: &[f32; STEREO]| frame.iter().fold(0.0f32, |most, side| most.max(side.abs()));
    let loudest = |frames: &[[f32; STEREO]]| frames.iter().map(loudness).fold(0.0, f32::max);
    let before = loudest(window.get(..quiet)?);
    let after = window.get(quiet..window.len().saturating_sub(quiet))?;
    let peak = loudest(after);
    let threshold = LEAST_HEARD.max(before * TIMES_THE_QUIET).max(peak * SHARE_OF_PEAK);
    after.iter().position(|frame| loudness(frame) >= threshold)
}

#[cfg(test)]
mod tests {
    use llamatron_backend::constants::audio::STEREO;
    use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;

    use super::{latency_of_notes, LEAST_HEARD, NOTES, NOTE_SPACING, QUIET_SECONDS};

    const RATE: f64 = 48_000.0;
    /// How loud the made-up synth and the noise of its cable are.
    const LOUD: f32 = 0.3;
    const NOISE: f32 = LEAST_HEARD;
    const LATENCY_MILLISECONDS: i64 = 12;

    /// A recording of the notes as a synth plays them after a latency, over a cable's noise, some of them left out.
    fn recorded(milliseconds: i64, noise: f32, left_out: usize) -> Vec<[f32; STEREO]> {
        let seconds = NOTES as f64 * NOTE_SPACING + QUIET_SECONDS;
        let latency = milliseconds as f64 / MILLISECONDS_A_SECOND;
        let sound = |frame: usize| {
            let at = frame as f64 / RATE - QUIET_SECONDS - latency;
            let note = (at / NOTE_SPACING).floor();
            let is_played =
                note >= left_out as f64 && at - note * NOTE_SPACING < NOTE_SPACING / 2.0;
            let level = if is_played { LOUD } else { noise };
            [level, 0.0]
        };
        (0..(seconds * RATE) as usize).map(sound).collect()
    }

    /// The latency is the time from a note to its sound, whatever noise the cable has.
    #[test]
    fn the_latency_is_the_time_from_a_note_to_its_sound() {
        for noise in [0.0, NOISE] {
            let recorded = recorded(LATENCY_MILLISECONDS, noise, 0);
            assert_eq!(latency_of_notes(&recorded, RATE), Some(LATENCY_MILLISECONDS), "{noise}");
        }
    }

    /// One note missed does not change the latency; where nothing but the cable's noise is heard, there is none.
    #[test]
    fn a_missed_note_changes_nothing_and_noise_alone_is_no_note() {
        let one_missed = recorded(LATENCY_MILLISECONDS, NOISE, 1);
        assert_eq!(latency_of_notes(&one_missed, RATE), Some(LATENCY_MILLISECONDS));
        assert_eq!(latency_of_notes(&recorded(0, NOISE, NOTES), RATE), None);
    }
}
