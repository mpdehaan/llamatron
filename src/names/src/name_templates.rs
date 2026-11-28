// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the program makes from other names and numbers: export files, the settings a ramp or a shape keeps by its
//! part, the keys of a sound's numbered parts, and the seeds a random choice draws from. Each is a template, filled by
//! name where it is used.

/// The files an export writes for a song, by its name: the Live set, the WAV file, the MIDI file of the whole song and
/// its General MIDI one, a track's stem and a clip's file, and the patterns a dialog lists for the stems and the clips.
pub const LIVE_SET_FILE: &str = "{name}.als";
pub const WAV_FILE: &str = "{name}.wav";
pub const MIDI_SONG_FILE: &str = "{name}.mid";
pub const MIDI_GM_FILE: &str = "{name}_gm.mid";
pub const MIDI_STEM_FILE: &str = "{name}_stem_{number:03}.mid";
pub const MIDI_NAMED_STEM_FILE: &str = "{name}_stem_{number:03}-{track}.mid";
pub const MIDI_CLIP_FILE: &str = "{name}_clip_{scene}-{track}.mid";
pub const MIDI_STEM_FILES: &str = "{name}_stem_*.mid";
pub const MIDI_CLIP_FILES: &str = "{name}_clip_*.mid";
/// How a song's stems' and clips' file names start, by which an export finds the files it wrote before.
pub const MIDI_STEM_FILE_START: &str = "{name}_stem_";
pub const MIDI_CLIP_FILE_START: &str = "{name}_clip_s_";
/// A Live set's track with no name, by its number, and the path of a clip's loop setting.
pub const LIVE_UNNAMED_TRACK: &str = "{number}-MIDI";
pub const LIVE_LOOP_SETTING: &str = "Loop/{setting}";
/// A scene's tempo ramp's and a clip's velocity ramp's settings, by the way they run and the part; the velocity ramp's
/// length.
pub const TEMPO_RAMP_SETTING: &str = "tempo_{way}_{part}";
pub const VELOCITY_RAMP_SETTING: &str = "velocity_{way}_{part}";
pub const VELOCITY_RAMP_OVER: &str = "velocity_{way}_over";
/// A shape's start and end settings, by the shape.
pub const SHAPE_START_SETTING: &str = "{shape}_start";
pub const SHAPE_END_SETTING: &str = "{shape}_end";
/// A timing generator's settings, by its part: the steps, one step, and the amount.
pub const TIMING_PART_STEPS: &str = "{part}_steps";
pub const TIMING_PART_STEP: &str = "{part}_step";
pub const TIMING_PART_AMOUNT: &str = "{part}_amount";
/// A numbered oscillator's and a numbered delay tap's settings in a sound.
pub const OSCILLATOR_SETTING: &str = "osc{number}_{name}";
pub const TAP_SETTING: &str = "tap{number}_{name}";
/// The seeds a drift draws from, by the song's seed and the drifting thing, and a pattern's step order.
pub const DRIFT_SEED: &str = "{seed}/drift/{name}";
pub const STEP_ORDER_SEED: &str = "steps/{pattern}";
/// A key pressed with Ctrl, by the letter.
pub const CONTROL_KEY: &str = "ctrl+{key}";
/// The folders the tour's walkers and a WAV export work in.
pub const TOUR_WALKER_FOLDER: &str = "walker_{number}";
pub const WAV_SCRATCH_FOLDER: &str = "llamatron-wav-{process}-{stamp}";
