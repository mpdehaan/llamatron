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
/// A shape's start and end settings, by the shape.
pub const SHAPE_START_SETTING: &str = "{shape}_start";
pub const SHAPE_END_SETTING: &str = "{shape}_end";
/// A numbered oscillator's and a numbered delay tap's settings in a sound.
pub const OSCILLATOR_SETTING: &str = "osc{number}_{name}";
pub const TAP_SETTING: &str = "tap{number}_{name}";
/// A key pressed with Ctrl, by the letter.
pub const CONTROL_KEY: &str = "ctrl+{key}";
/// The folders the tour's walkers and a WAV export work in.
pub const TOUR_WALKER_FOLDER: &str = "walker_{number}";
/// A binding as the tour names it, its key and what its legend says it does; and the tour's report of a binding offered
/// that did nothing, on its page after its keys.
pub const TOUR_BINDING: &str = "{key} {what}";
pub const TOUR_INERT_BINDING: &str = "inert on {page} after {keys}: {name} does nothing";
/// A settings page's kind of place, as a walk of the program tells places apart: what the page edits and the field,
/// and the tab a field in a tab box stands on.
pub const PLACE_KIND: &str = "{kind} {name}";
pub const PLACE_IN_TAB: &str = "{kind} {tab}: {name}";
pub const WAV_SCRATCH_FOLDER: &str = "llamatron-wav-{process}-{stamp}";

/// The pieces of the names the render makes often, joined without a template so that making one costs no parsing.
const PART_JOINER: &str = "_";
const TEMPO_RAMP_START: &str = "tempo_";
const VELOCITY_RAMP_START: &str = "velocity_";
const VELOCITY_RAMP_OVER_END: &str = "_over";
const TIMING_STEPS_END: &str = "_steps";
const TIMING_STEP_END: &str = "_step";
const TIMING_AMOUNT_END: &str = "_amount";
const DRIFT_SEED_MIDDLE: &str = "/drift/";
const STEP_ORDER_SEED_START: &str = "steps/";

/// A scene's tempo ramp's setting, by the way it runs and the part, such as tempo_in_start.
pub fn tempo_ramp_setting(way: &str, part: &str) -> String {
    [TEMPO_RAMP_START, way, PART_JOINER, part].concat()
}

/// A clip's velocity ramp's setting, by the way it runs and the part, such as velocity_in_start.
pub fn velocity_ramp_setting(way: &str, part: &str) -> String {
    [VELOCITY_RAMP_START, way, PART_JOINER, part].concat()
}

/// A clip's velocity ramp's length, by the way it runs, such as velocity_in_over.
pub fn velocity_ramp_over(way: &str) -> String {
    [VELOCITY_RAMP_START, way, VELOCITY_RAMP_OVER_END].concat()
}

/// A timing generator's steps, one step and amount, by its part, such as swing_steps.
pub fn timing_part_steps(part: &str) -> String {
    [part, TIMING_STEPS_END].concat()
}
pub fn timing_part_step(part: &str) -> String {
    [part, TIMING_STEP_END].concat()
}
pub fn timing_part_amount(part: &str) -> String {
    [part, TIMING_AMOUNT_END].concat()
}

/// The seed a drift draws from, by the song's seed and the drifting thing.
pub fn drift_seed(seed: &str, name: &str) -> String {
    [seed, DRIFT_SEED_MIDDLE, name].concat()
}

/// The seed a pattern's step order draws from, by the pattern.
pub fn step_order_seed(pattern: &str) -> String {
    [STEP_ORDER_SEED_START, pattern].concat()
}
