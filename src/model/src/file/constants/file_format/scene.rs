// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene: its settings, its tempo and velocity ramps, and the kinds of section.

pub struct SceneWords;

impl SceneWords {
    pub const NAME: &'static str = "name";
    pub const REPEAT: &'static str = "repeat";
    pub const SCALE: &'static str = "scale";
    pub const TEMPO: &'static str = "tempo";
    pub const TEMPO_IN_START: &'static str = "tempo_in_start";
    pub const TEMPO_IN_END: &'static str = "tempo_in_end";
    pub const TEMPO_IN_OVER: &'static str = "tempo_in_over";
    pub const TEMPO_OUT_START: &'static str = "tempo_out_start";
    pub const TEMPO_OUT_END: &'static str = "tempo_out_end";
    pub const TEMPO_OUT_OVER: &'static str = "tempo_out_over";
    pub const RESET_DRAWS: &'static str = "reset_draws";
    pub const GROOVE: &'static str = "groove";
    pub const LAUNCH_TOGETHER: &'static str = "launch_together";
    pub const SECTION: &'static str = "section";
    pub const CHAINS: &'static str = "chains";
    pub const DENSITY_START: &'static str = "density_start";
    pub const DENSITY_END: &'static str = "density_end";
    pub const DENSITY_OVER: &'static str = "density_over";
    pub const DENSITY_THEN: &'static str = "density_then";
    pub const ARTICULATE_START: &'static str = "articulate_start";
    pub const ARTICULATE_END: &'static str = "articulate_end";
    pub const ARTICULATE_OVER: &'static str = "articulate_over";
    pub const ARTICULATE_THEN: &'static str = "articulate_then";
}

pub struct RampWayWords;

impl RampWayWords {
    pub const IN: &'static str = "in";
    pub const OUT: &'static str = "out";
}

pub struct RampPartWords;

impl RampPartWords {
    pub const START: &'static str = "start";
    pub const END: &'static str = "end";
    pub const OVER: &'static str = "over";
}

pub static RAMP_WAYS: &[&str] = &["in", "out"];

pub static RAMP_PARTS: &[&str] = &["start", "end", "over"];

pub struct VelocityWords;

impl VelocityWords {
    pub const IN_START: &'static str = "velocity_in_start";
    pub const IN_END: &'static str = "velocity_in_end";
    pub const IN_OVER: &'static str = "velocity_in_over";
    pub const OUT_START: &'static str = "velocity_out_start";
    pub const OUT_END: &'static str = "velocity_out_end";
    pub const OUT_OVER: &'static str = "velocity_out_over";
}

pub static VELOCITY_RAMP_SETTINGS: &[(&[&str], &str)] = &[
    (&["in", "start"], "velocity_in_start"),
    (&["in", "end"], "velocity_in_end"),
    (&["in", "over"], "velocity_in_over"),
    (&["out", "start"], "velocity_out_start"),
    (&["out", "end"], "velocity_out_end"),
    (&["out", "over"], "velocity_out_over"),
];

pub static VELOCITY_SETTINGS: &[&str] = &[
    "velocity",
    "velocity_in_start",
    "velocity_in_end",
    "velocity_in_over",
    "velocity_out_start",
    "velocity_out_end",
    "velocity_out_over",
];

pub static TEMPO_RAMP_SETTINGS: &[(&[&str], &str)] = &[
    (&["in", "start"], "tempo_in_start"),
    (&["in", "end"], "tempo_in_end"),
    (&["in", "over"], "tempo_in_over"),
    (&["out", "start"], "tempo_out_start"),
    (&["out", "end"], "tempo_out_end"),
    (&["out", "over"], "tempo_out_over"),
];

pub struct SectionKindWords;

impl SectionKindWords {
    pub const INTRO: &'static str = "intro";
    pub const VERSE: &'static str = "verse";
    pub const PRE_CHORUS: &'static str = "pre-chorus";
    pub const CHORUS: &'static str = "chorus";
    pub const POST_CHORUS: &'static str = "post-chorus";
    pub const BRIDGE: &'static str = "bridge";
    pub const SOLO: &'static str = "solo";
    pub const BREAKDOWN: &'static str = "breakdown";
    pub const BUILD: &'static str = "build";
    pub const DROP: &'static str = "drop";
    pub const GROOVE: &'static str = "groove";
    pub const INTERLUDE: &'static str = "interlude";
    pub const THEME: &'static str = "theme";
    pub const VARIATION: &'static str = "variation";
    pub const DEVELOPMENT: &'static str = "development";
    pub const ENDING: &'static str = "ending";
}

pub static SECTION_KINDS: &[&str] = &[
    SectionKindWords::INTRO,
    SectionKindWords::VERSE,
    SectionKindWords::PRE_CHORUS,
    SectionKindWords::CHORUS,
    SectionKindWords::POST_CHORUS,
    SectionKindWords::BRIDGE,
    SectionKindWords::SOLO,
    SectionKindWords::BREAKDOWN,
    SectionKindWords::BUILD,
    SectionKindWords::DROP,
    SectionKindWords::GROOVE,
    SectionKindWords::INTERLUDE,
    SectionKindWords::THEME,
    SectionKindWords::VARIATION,
    SectionKindWords::DEVELOPMENT,
    SectionKindWords::ENDING,
];
