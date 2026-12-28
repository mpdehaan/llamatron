// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The made-up names the tests give what they make, such as a pattern called lead.

pub const AFTER: &str = "after";
pub const BASS: &str = "bass";
pub const BEAT: &str = "beat";
pub const BEFORE: &str = "before";
pub const CLIMB: &str = "climb";
pub const C_MAJOR: &str = "c_major";
pub const DEMOS_FOLDER: &str = "examples";
pub const EARLY: &str = "early";
pub const ENV: &str = "env";
pub const FORCE: &str = "force";
pub const GROOVE: &str = "groove";
pub const GUIDE: &str = "guide";
pub const HIGH: &str = "high";
pub const KEYS: &str = "keys";
pub const KIT: &str = "kit";
pub const LEAD: &str = "lead";
pub const MID: &str = "mid";
pub const NOT_MADE_YET: &str = "not_made_yet";
pub const ONE: &str = "one";
pub const OUT_AND_SONG: &str = "out_and_song";
pub const PANNED_GM: &str = "panned_gm";
pub const RISE: &str = "rise";
/// The line of Words every test's note says, which only a speech synth reads.
pub const SAID_LINE: &str = "hello";
pub const SAMPLED: &str = "sampled";
pub const SETS_FOLDER: &str = "data";
pub const SLOWEST: &str = "slowest";
pub const SOLOED: &str = "soloed";
pub const SONG: &str = "song";
pub const SYNTH: &str = "synth";
pub const TEMPLATE: &str = "template";
pub const TRIALS: &str = "trials";
pub const TRIED: &str = "tried";
pub const TUNE: &str = "tune";
pub const UNSOLOED: &str = "unsoloed";
pub const X: &str = "x";
pub const Y: &str = "y";
pub const YML: &str = "yml";
pub const Z: &str = "z";

/// The keys of the settings no single value in the small set stands for: a list or a map of cells or names, an object of
/// its own (a sound, a mixer, what is built into a clip), the name of a second pattern or track, a subgenre, which stands
/// with its genre, and the version, which the program writes.
pub mod unsampled {
    pub const OF_THE_SET: [&str; 2] = ["version", "generator_order"];
    pub const OF_A_SONG: [&str; 4] = ["subgenre", "wizard", "mixers", "master"];
    pub const OF_A_TRACK: [&str; 2] = ["chains", "built_in"];
    pub const OF_A_SCENE: [&str; 1] = ["chains"];
    pub const OF_A_CLIP: [&str; 5] = ["patterns", "chains", "morph_to", "grab_track", "built_in"];
    // A plugin and a MIDI device are offered only from those on the computer, which no test has, and a plugin's state is
    // in the plugin's own format.
    pub const OF_AN_INSTRUMENT: [&str; 8] = [
        "plugin",
        "component_state",
        "controller_state",
        "device",
        "device_changes",
        "keyswitches",
        "track",
        "sound",
    ];
    pub const OF_CHORDS: [&str; 6] =
        ["chords", "accidentals", "inversions", "scales", "qualities", "tensions"];
    pub const OF_AN_ACCOMPANIMENT: [&str; 2] = ["bar", "accents"];
    pub const OF_A_MUSICIAN: [&str; 1] = ["by_section"];
    pub const OF_TIMING: [&str; 4] = ["rush_steps", "drag_steps", "shorten_steps", "glide_steps"];
}
