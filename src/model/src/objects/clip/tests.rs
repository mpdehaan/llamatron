// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clip's own behavior beyond one setting: its repeats and its morph play together, and a rename is followed
//! through every name it holds.

use super::*;
use crate::objects::clip::constants::morph_styles;

/// The made-up set's names.
mod test_names {
    pub(super) const TUNE: &str = "tune";
    pub(super) const ANSWER: &str = "answer";
    pub(super) const MINOR: &str = "minor";
    pub(super) const LEAD: &str = "lead";
    pub(super) const BASS: &str = "bass";
    pub(super) const CHAIN: &str = "chain";
    pub(super) const RENAMED: &str = "renamed";
}
use test_names::{ANSWER, BASS, CHAIN, LEAD, MINOR, RENAMED, TUNE};

/// A clip played four times.
const FOUR_TIMES: i64 = 4;

/// A clip of the tune, played four times and morphing into the answer, in a minor scale, grabbing the bass, running a
/// chain.
fn morphing() -> ClipSlot {
    let mut clip = ClipSlot::playing(TUNE).expect("a clip plays a pattern");
    assert!(clip.set_repeat(Some(FOUR_TIMES)).is_ok());
    assert!(clip.set_morph_to(Some(ANSWER.to_string())).is_ok());
    assert!(clip.set(&SCALE, Some(MINOR.to_string())).is_ok());
    assert!(clip.set(&GRAB_TRACK, Some(BASS.to_string())).is_ok());
    assert!(clip.set(&CHAINS, Some(vec![CHAIN.to_string()])).is_ok());
    clip
}

#[test]
fn leaving_the_repeat_out_takes_the_morph_with_it_and_too_few_repeats_are_refused() {
    let mut clip = morphing();
    assert_eq!(clip.get(&MORPH_STYLE), crate::schema::tables::defaults::DEFAULT_MORPH_STYLE);
    let before = clip.clone();
    assert!(clip.set_repeat(Some(1)).is_err());
    assert_eq!(clip, before);
    assert!(clip.set_morph_style(Some(morph_styles::RIGHT)).is_ok());
    assert!(clip.set_repeat(None).is_ok());
    assert_eq!((clip.own(&MORPH_TO), clip.own(&MORPH_STYLE)), (None, None));
}

#[test]
fn a_rename_is_followed_through_every_name_the_clip_holds() {
    let renamed = |section, old| {
        let mut clip = morphing();
        assert!(clip.follow_rename(&Rename { section, old, new: RENAMED }).is_ok());
        clip
    };
    let patterns = renamed(SetSectionWords::PATTERNS, TUNE);
    assert_eq!(patterns.get(&PATTERNS), vec![RENAMED.to_string()]);
    let target = renamed(SetSectionWords::PATTERNS, ANSWER);
    assert_eq!(target.own(&MORPH_TO).as_deref(), Some(RENAMED));
    let scale = renamed(SetSectionWords::SCALES, MINOR);
    assert_eq!(scale.own(&SCALE).as_deref(), Some(RENAMED));
    let chains = renamed(SetSectionWords::CHAINS, CHAIN);
    assert_eq!(chains.get(&CHAINS), vec![RENAMED.to_string()]);
    let grabbed = renamed(SetSectionWords::TRACKS, BASS);
    assert_eq!(grabbed.own(&GRAB_TRACK).as_deref(), Some(RENAMED));
    let other = renamed(SetSectionWords::TRACKS, LEAD);
    assert_eq!(other, morphing());
}
