// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes on a scene's page: those of each track as they sound, by the track's name.

use llamatron_model::objects::generators::constants::generators;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;

use super::context_bar::on_scene;
use crate::testing::constants::{KIT_TRACK, TEST_TRACK};
use crate::testing::live_pages::reader_on_generator;

/// An Arp turned on for one track's clip changes that track's notes and no others.
#[test]
fn a_scenes_page_shows_each_tracks_notes_as_its_generators_play_them() {
    let before = on_scene().scene_notes();
    assert!(before.iter().any(|(name, _)| name == KIT_TRACK), "another track plays in the scene");
    let mut reader = reader_on_generator(generators::ARP);
    reader.press(Key::Escape);
    reader.click_context(PageName::SCENE);
    let after = reader.scene_notes();
    let changed = before.iter().zip(&after).filter(|(before, after)| before != after);
    let changed: Vec<&str> = changed.map(|((name, _), _)| name.as_str()).collect();
    assert_eq!(changed, [TEST_TRACK], "the tracks whose notes the Arp changes");
}
