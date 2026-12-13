// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Arrange shows of a clip beside its name, worked out once for every front end: the marks of what the clip does.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::clip::settings::DEFAULT_REPEAT;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_strings::{marks, shown};

/// A clip's marks, in the order Arrange shows them: it plays backward or otherwise, it takes another track's notes, it
/// morphs, it loops, and its repeats (those left where it plays and counts down); empty for a clip that does none.
pub fn clip_marks(clip: &ClipSlot, repeats_left: Option<i64>) -> String {
    let mut text = String::new();
    if clip.own(&clip::DIRECTION).is_some() {
        text.push_str(marks::MSG_DIRECTION_MARK);
    }
    if clip.own(&clip::GRAB_TRACK).is_some() {
        text.push_str(marks::MSG_GRAB_MARK);
    }
    if clip.own(&clip::MORPH_TO).is_some() {
        text.push_str(marks::MSG_MORPH_MARK);
    }
    if clip.get(&clip::LOOP) {
        text.push_str(marks::MSG_LOOP_MARK);
    }
    if clip.get(&clip::REPEAT) > DEFAULT_REPEAT {
        let repeat = repeats_left.unwrap_or_else(|| clip.get(&clip::REPEAT));
        text.push_str(&shown::repeat_mark(repeat));
    }
    text
}
