// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object saves only what differs from what it plays with nothing written: a setting at its fixed default is left
//! out, and a setting whose value comes from above when it is left out stays written at any value.

use llamatron_model::objects::clip::ClipSlot;
use llamatron_names::file_format::{ClipSlotSetting, TrackSetting};
use llamatron_names::test_names;

const PATTERN: &str = test_names::HOOK;
const PLAYED_ONCE: i64 = 1;
const PLAYED_TWICE: i64 = 2;
const FULL_VELOCITY: i64 = 100;

#[test]
fn a_clips_repeat_at_its_default_is_left_out_and_any_other_is_written() {
    let mut clip = ClipSlot::playing(PATTERN);
    clip.set_repeat(Some(PLAYED_ONCE)).expect("played once");
    assert!(clip.to_data().get(ClipSlotSetting::REPEAT).is_none());
    assert_eq!(clip.repeat(), PLAYED_ONCE);
    clip.set_repeat(Some(PLAYED_TWICE)).expect("played twice");
    assert!(clip.to_data().get(ClipSlotSetting::REPEAT).is_some());
}

#[test]
fn a_clips_velocity_from_above_stays_written_at_any_value() {
    let mut clip = ClipSlot::playing(PATTERN);
    clip.set_velocity_percent(Some(FULL_VELOCITY))
        .expect("full velocity");
    assert!(clip.to_data().get(TrackSetting::VELOCITY).is_some());
}
