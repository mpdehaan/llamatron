// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a playing song is heard as, frame by frame, for a front end to draw: the notes sounding, the tempo and the
//! beat.

/// A song plays at 120 quarter notes a minute when nothing says otherwise, which is what motion is scaled against.
pub const REFERENCE_SECONDS_PER_BEAT: f64 = 0.5;
/// A note heard this frame: its track's place in the song's order, its MIDI number, its velocity, whether it started this
/// frame, and whether its track is a drum's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameNote {
    pub track: usize,
    pub pitch: i64,
    pub velocity: i64,
    pub started: bool,
    pub drum: bool,
}

/// What a frame hears: its notes, the seconds a beat lasts now, how many beats the song has played, and the song's track
/// names by the places the notes give.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameInput {
    pub notes: Vec<FrameNote>,
    pub seconds_per_beat: f64,
    pub beats: f64,
    pub names: Vec<String>,
}

impl FrameInput {
    /// What a frame hears when nothing plays: no notes, at the reference tempo, on no beat.
    pub fn silence() -> FrameInput {
        FrameInput {
            notes: Vec::new(),
            seconds_per_beat: REFERENCE_SECONDS_PER_BEAT,
            beats: 0.0,
            names: Vec::new(),
        }
    }

    /// How much faster than 120 quarter notes a minute the song goes, which scales a mode's motion.
    pub fn tempo_factor(&self) -> f64 {
        REFERENCE_SECONDS_PER_BEAT / self.seconds_per_beat
    }
}
