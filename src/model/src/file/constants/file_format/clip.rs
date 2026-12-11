// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's settings, with the orders its patterns play in, its follow actions and its morph's styles.

pub struct ClipSlotWords;

impl ClipSlotWords {
    pub const NAME: &'static str = "name";
    pub const PATTERN: &'static str = "pattern";
    pub const PATTERNS: &'static str = "patterns";
    pub const PATTERN_ORDER: &'static str = "pattern_order";
    pub const LOOP: &'static str = "loop";
    pub const REPEAT: &'static str = "repeat";
    pub const DIRECTION: &'static str = "direction";
    pub const MORPH_TO: &'static str = "morph_to";
    pub const MORPH_STYLE: &'static str = "morph_style";
    pub const GRAB_TRACK: &'static str = "grab_track";
    pub const FOLLOW_ACTION: &'static str = "follow_action";
    pub const SCALE: &'static str = "scale";
    pub const BUILT_IN: &'static str = "built_in";
}

pub struct PatternOrderWords;

impl PatternOrderWords {
    pub const FORWARD: &'static str = "forward";
    pub const REVERSE_A: &'static str = "reverse_a";
    pub const REVERSE_B: &'static str = "reverse_b";
    pub const ALTERNATE: &'static str = "alternate";
    pub const PENDULUM: &'static str = "pendulum";
    pub const RANDOM: &'static str = "random";
    pub const FIRST_THEN_RANDOM: &'static str = "first_then_random";
}

pub struct FollowActionWords;

impl FollowActionWords {
    pub const WITH_SCENE: &'static str = "with_scene";
    pub const NEXT: &'static str = "next";
    pub const OFF: &'static str = "off";
}

/// Where a clip's morph sweeps in from, in the order its picker lists them.
pub static MORPH_STYLE_CHOICES: &[&str] = &[
    crate::objects::clip::constants::morph_styles::LEFT,
    crate::objects::clip::constants::morph_styles::MIDDLE,
    crate::objects::clip::constants::morph_styles::RIGHT,
];
