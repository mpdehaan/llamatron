// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's settings, with its follow actions and its morph's styles.

pub struct ClipSlotWords;

impl ClipSlotWords {
    pub const NAME: &'static str = "name";
    pub const PATTERNS: &'static str = "patterns";
    pub const LOOP: &'static str = "loop";
    pub const REPEAT: &'static str = "repeat";
    pub const MORPH_TO: &'static str = "morph_to";
    pub const MORPH_STYLE: &'static str = "morph_style";
    pub const GRAB_TRACK: &'static str = "grab_track";
    pub const FOLLOW_ACTION: &'static str = "follow_action";
    pub const SCALE: &'static str = "scale";
    pub const BUILT_IN: &'static str = "built_in";
}

pub struct ClipPatternWords;

impl ClipPatternWords {
    pub const PATTERN: &'static str = "pattern";
    pub const COUNT: &'static str = "count";
}

pub struct FollowActionWords;

impl FollowActionWords {
    pub const WITH_SCENE: &'static str = "with_scene";
    pub const NEXT: &'static str = "next";
    pub const OFF: &'static str = "off";
}

pub struct MorphStyleWords;

impl MorphStyleWords {
    pub const LEFT: &'static str = "left";
    pub const MIDDLE: &'static str = "middle";
    pub const RIGHT: &'static str = "right";
}
