// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numbers and names playback and the backend share about what plays: the kinds of event the built-in engine
//! plays, how a tempo and a fade's gain are carried, the instruments a port holds, and the name the backend gives the system's MIDI.

/// The name the backend's MIDI client and its ports go by on systems without CoreMIDI.
pub(crate) const LLAMATRON: &str = "llamatron";

/// The kinds of event the built-in engine plays: what the WAV export sends it and what the sender makes of MIDI.
pub mod event {
    pub const NOTE_ON: i64 = 0;
    pub const NOTE_OFF: i64 = 1;
    pub const ALL_OFF: i64 = 2;
    pub const SCENE_STARTED: i64 = 4;
    /// A MIDI CC for an instrument: its number in the pitch's place, its value, 0 to 127, in the velocity's.
    pub const CONTROL: i64 = 5;
    /// The song's tempo for an instrument's LFOs that follow it, sent in two parts as two MIDI values can carry it: its
    /// tenths of a quarter note a minute, the coarse part (the tenths over VALUE_PART) first, then the fine (the rest),
    /// each in the velocity's place.
    pub const TEMPO_COARSE: i64 = 6;
    pub const TEMPO_FINE: i64 = 7;
    /// Playback of an instrument starting from silence, and stopping: its LFOs run only between, and On play ones start
    /// from zero.
    pub const PLAY_STARTED: i64 = 8;
    pub(crate) const PLAY_STOPPED: i64 = 9;
    /// The gain a fade sets on an instrument's sound, sent in two parts as the tempo is: its value (FADE_HUNDREDTHS
    /// of a decibel above QUIETEST_FADE_DECIBELS, 0 for silence), the coarse part first, then the fine, each in the
    /// velocity's place.
    pub const FADE_COARSE: i64 = 10;
    pub const FADE_FINE: i64 = 11;
    /// Every note that has ended and rings on, on an instrument whose lanes sound past a note's end, stopped, and no
    /// note whose key is down.
    pub(crate) const RINGING_STOPPED: i64 = 12;
}

/// What a value sent in two parts, coarse and fine, is counted in: fine steps to a coarse one.
pub const VALUE_PART: i64 = 128;
/// What a tempo is counted in: tenths of a quarter note a minute.
pub const TEMPO_TENTHS: i64 = 10;
/// What a fade's gain is counted in: hundredths of a decibel above the quietest gain carried, in decibels; a value of
/// 0 is silence.
pub const FADE_HUNDREDTHS: i64 = 100;
pub const QUIETEST_FADE_DECIBELS: i64 = -100;
/// The built-in instruments a port plays, one a channel.
pub const INSTRUMENTS_PER_PORT: usize = 16;
/// The velocity a note's end is sent with.
pub const NO_VELOCITY: u8 = 0;
