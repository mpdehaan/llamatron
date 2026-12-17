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
    pub(crate) const TEMPO_IN_START: &'static str = "tempo_in_start";
    pub(crate) const TEMPO_IN_END: &'static str = "tempo_in_end";
    pub(crate) const TEMPO_IN_OVER: &'static str = "tempo_in_over";
    pub(crate) const TEMPO_OUT_START: &'static str = "tempo_out_start";
    pub(crate) const TEMPO_OUT_END: &'static str = "tempo_out_end";
    pub(crate) const TEMPO_OUT_OVER: &'static str = "tempo_out_over";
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

pub struct VelocityWords;

impl VelocityWords {
    pub(crate) const IN_START: &'static str = "velocity_in_start";
    pub(crate) const IN_END: &'static str = "velocity_in_end";
    pub(crate) const IN_OVER: &'static str = "velocity_in_over";
    pub(crate) const OUT_START: &'static str = "velocity_out_start";
    pub(crate) const OUT_END: &'static str = "velocity_out_end";
    pub(crate) const OUT_OVER: &'static str = "velocity_out_over";
}

/// The keys of a scene's and a pattern's fades.
pub struct FadeWords;

impl FadeWords {
    pub(crate) const IN_START: &'static str = "fade_in_start";
    pub(crate) const IN_END: &'static str = "fade_in_end";
    pub(crate) const IN_OVER: &'static str = "fade_in_over";
    pub(crate) const IN_APPLY: &'static str = "fade_in_apply";
    pub(crate) const OUT_START: &'static str = "fade_out_start";
    pub(crate) const OUT_END: &'static str = "fade_out_end";
    pub(crate) const OUT_OVER: &'static str = "fade_out_over";
    pub(crate) const OUT_APPLY: &'static str = "fade_out_apply";
    pub(crate) const ONCE: &'static str = "once";
    pub(crate) const EACH_TIME: &'static str = "each_time";
}

pub struct SectionKindWords;

impl SectionKindWords {
    pub const INTRO: &'static str = "intro";
    pub const VERSE: &'static str = "verse";
    pub const PRE_CHORUS: &'static str = "pre-chorus";
    pub const CHORUS: &'static str = "chorus";
    pub(crate) const POST_CHORUS: &'static str = "post-chorus";
    pub const BRIDGE: &'static str = "bridge";
    pub const SOLO: &'static str = "solo";
    pub(crate) const BREAKDOWN: &'static str = "breakdown";
    pub(crate) const BUILD: &'static str = "build";
    pub(crate) const DROP: &'static str = "drop";
    pub const GROOVE: &'static str = "groove";
    pub(crate) const INTERLUDE: &'static str = "interlude";
    pub(crate) const THEME: &'static str = "theme";
    pub(crate) const VARIATION: &'static str = "variation";
    pub(crate) const DEVELOPMENT: &'static str = "development";
    pub const ENDING: &'static str = "ending";
}
