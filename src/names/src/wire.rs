// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words of the backend's protocol and its reports: the requests the tracker sends and what comes back.

pub const ADD: &str = "add";
pub const BLOCK: &str = "block";
pub const BUDGET_MS: &str = "budget_ms";
pub const BUILT_IN: &str = "built_in";
pub const CHUNKS: &str = "chunks";
pub const CLOSE: &str = "close";
pub const CLOSED: &str = "closed";
pub const DELAY_MS: &str = "delay_ms";
pub const DEVICE: &str = "device";
pub const DRIVER: &str = "driver";
pub const DROPOUTS: &str = "dropouts";
pub const DROPPED_NOTES: &str = "dropped_notes";
pub const FAILED: &str = "failed";
pub const FAILURES: &str = "failures";
pub const FAULTS: &str = "faults";
pub const FLUID: &str = "fluid";
pub const FLUIDSYNTH: &str = "fluidsynth";
pub const FORGET: &str = "forget";
pub const FORGET_MIDI: &str = "forget_midi";
pub const FRAMES: &str = "frames";
pub const IMMEDIATE: &str = "immediate";
pub const INSTRUMENT: &str = "instrument";
pub const LATE_NOTES: &str = "late_notes";
pub const LLAMATRON: &str = "llamatron";
pub const LOAD: &str = "load";
pub const LONGEST_CALLBACK_MS: &str = "longest_callback_ms";
pub const MIDI: &str = "midi";
/// The message that gives the song's mixers their settings.
pub const MIXERS: &str = "mixers";
pub const MUTED: &str = "muted";
pub const NOTES: &str = "notes";
pub const OPEN: &str = "open";
pub const P99_CALLBACK_MS: &str = "p99_callback_ms";
pub const PANIC: &str = "panic";
pub const PEAK: &str = "peak";
pub const PLAY: &str = "play";
pub const PORT: &str = "port";
pub const PORTS: &str = "ports";
pub const RATE: &str = "rate";
pub const READY: &str = "ready";
pub const RECORDING: &str = "recording";
pub const RENDER: &str = "render";
pub const RENDERED: &str = "rendered";
pub const RUNAWAYS: &str = "runaways";
pub const SILENCE: &str = "silence";
pub const SOUNDFONT: &str = "soundfont";
pub const SOUNDFONT_READY: &str = "soundfont_ready";
pub const SOUNDS: &str = "sounds";
pub const START: &str = "start";
pub const STATISTICS: &str = "statistics";
pub const STOP_ALL: &str = "stop_all";
pub const STOP_TAG: &str = "stop_tag";
pub const TIMESTAMPED: &str = "timestamped";
pub const UNDERFLOWS: &str = "underflows";
pub const VOICES: &str = "voices";
pub const WRITE: &str = "write";

/// The kinds of event the built-in engine plays: what the WAV export sends it and what the sender makes of MIDI.
pub mod event {
    pub const NOTE_ON: i64 = 0;
    pub const NOTE_OFF: i64 = 1;
    pub const ALL_OFF: i64 = 2;
    pub const SCENE_STARTED: i64 = 4;
    /// A MIDI CC for an instrument: its number in the pitch's place, its value, 0 to 127, in the velocity's.
    pub const CONTROL: i64 = 5;
    /// The song's tempo for an instrument's LFOs that follow it, sent in two parts as two MIDI values can carry it: its
    /// tenths of a quarter note a minute, the coarse part (the tenths over TEMPO_PART) first, then the fine (the rest),
    /// each in the velocity's place.
    pub const TEMPO_COARSE: i64 = 6;
    pub const TEMPO_FINE: i64 = 7;
    /// Playback of an instrument starting from silence, and stopping: its LFOs run only between, and On play ones start
    /// from zero.
    pub const PLAY_STARTED: i64 = 8;
    pub const PLAY_STOPPED: i64 = 9;
    /// The scale the instrument's clip plays in, for effects that follow it, sent in three parts as MIDI values can
    /// carry it, each in the velocity's place: its root's pitch class, then which of the twelve pitch classes above the
    /// root it holds, the lower seven as bits, then the upper five; the last part sets it.
    pub const SCALE_ROOT: i64 = 10;
    pub const SCALE_LOWER: i64 = 11;
    pub const SCALE_UPPER: i64 = 12;
}

/// The controllers no MIDI device is sent, by which the timeline tells a built-in instrument its clip starting, the
/// song's tempo in two parts, and playback starting from silence and stopping.
pub mod control {
    pub const SCENE_STARTED: u8 = 102;
    pub const TEMPO_COARSE: u8 = 103;
    pub const TEMPO_FINE: u8 = 104;
    pub const PLAY_STARTED: u8 = 105;
    pub const PLAY_STOPPED: u8 = 106;
    pub const SCALE_ROOT: u8 = 107;
    pub const SCALE_LOWER: u8 = 108;
    pub const SCALE_UPPER: u8 = 109;
}

/// What a tempo's two parts are counted in: fine steps to a coarse one, and tenths of a quarter note a minute.
pub const TEMPO_PART: i64 = 128;
pub const TEMPO_TENTHS: i64 = 10;
/// The version of the timed records the tracker sends the sender, its first byte.
pub const RECORDS_VERSION: u8 = 1;
/// The built-in instruments a port plays, one a channel.
pub const INSTRUMENTS_PER_PORT: usize = 16;
/// The velocity a note's end is sent with.
pub const NO_VELOCITY: u8 = 0;
