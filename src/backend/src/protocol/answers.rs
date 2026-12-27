// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend's serving loops answer playback: ready or failed on opening, the load twice a second while it
//! plays, what it sent and its timing as it closes, and, offline, FluidSynth ready and what a render wrote.

use crate::engine::metering::OutputReading;

/// One answer of the backend to playback.
#[derive(Clone, Debug, PartialEq)]
pub enum BackendAnswer {
    /// The sender opened: the sound card's sample rate and how long every note is held back, in seconds.
    Ready {
        rate: f64,
        delay: f64,
    },
    Failed(BackendError),
    Load(LoadReport),
    /// What is wrong with a sound input it was asked to play, told once.
    Input(InputProblem),
    /// The spectrum and the newest note of the output asked to be metered, each time they change.
    Output(Box<OutputReading>),
    Closed(ClosingReport),
    SoundFontReady,
    Rendered(RenderReport),
}

/// What is wrong with a sound input: it could not be opened, and why; its device, by its name, has gone since; or it brings
/// complete silence, as one that the system does not allow the program does, in the words a person is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputProblem {
    NotOpened(String),
    Lost(String),
    Silent(String),
}

/// Why the backend could not do what it was asked: what failed and what it said.
#[derive(Clone, Debug, PartialEq)]
pub struct BackendError {
    pub kind: BackendErrorKind,
    pub reason: String,
}

/// What failed: the sound output (no such device, its settings, its stream, too slow to start), a MIDI port, or
/// FluidSynth, a plugin's process, or its program built for Intel, which macOS runs only with Rosetta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendErrorKind {
    NoDevice,
    Settings,
    Stream,
    TooSlow,
    Port,
    FluidSynth,
    Plugin,
    PluginRequiresRosetta,
}

/// The audio callback's load over the last half second: the share of the time it was busy, its longest chunk against
/// its budget, the voices sounding, the dropouts of the sound card and of the sound inputs, the notes that came late,
/// how often the safety guard has muted the output since the stream started, and whether the output has gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadReport {
    pub load: f64,
    pub(crate) peak: f64,
    pub(crate) voices: u64,
    pub dropouts: u64,
    pub(crate) late_notes: u64,
    pub mutes: u64,
    pub has_lost_output: bool,
}

/// What the sender hands back as it closes: the moment its timeline started at, what each port was given while
/// recording, and the audio callback's timing over the whole run where the sound card played.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosingReport {
    pub(crate) started: Option<f64>,
    pub(crate) recordings: Vec<PortRecording>,
    pub(crate) statistics: Option<PlayStatistics>,
}

/// What a recording port was given: its name and each message's moment and bytes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PortRecording {
    pub(crate) port: String,
    pub(crate) sent: Vec<(f64, Vec<u8>)>,
}

/// The audio callback's timing over a whole run, times in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PlayStatistics {
    pub(crate) rate: f64,
    pub(crate) block: usize,
    pub(crate) delay_ms: f64,
    pub(crate) chunks: u64,
    pub(crate) underflows: u64,
    pub(crate) late_notes: u64,
    pub(crate) longest_callback_ms: f64,
    pub(crate) p99_callback_ms: f64,
    pub(crate) budget_ms: f64,
    pub(crate) failures: u64,
    pub(crate) runaways: u64,
    pub(crate) faults: u64,
    pub(crate) dropped_notes: u64,
}

/// What a render made: its frames, its loudest sample, the voices and faults the safety guard stopped, how many times an
/// instrument failed and how many notes no voice was left for, whether it ended with the guard muting the output, and
/// its samples, left and right in turn.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderReport {
    pub(crate) frames: usize,
    pub(crate) peak: f64,
    pub(crate) runaways: u64,
    pub(crate) faults: u64,
    pub failures: u64,
    pub dropped_notes: u64,
    pub is_muted: bool,
    pub(crate) samples: Vec<f32>,
}

impl RenderReport {
    /// The rendered samples, left and right in turn.
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
}
