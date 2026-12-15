// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests a pattern listened to.

use llamatron_model::file::constants::file_format::SectionKindWords;
use llamatron_screen_reader::reader::{press, Screen};
use llamatron_synthesis::constants::spec::DRUMS;

use crate::keybindings::PatternEditor as EditorKeys;
use crate::testing::scenarios::Scenario;

/// Listen on a pattern its built-in kit plays starts it, silently in a test, and its key then stops listening; pressed
/// again, it stops.
#[test]
fn listen_on_a_pattern_plays_it_until_stopped() {
    let mut tracker = Scenario::KITS.on_clip_pattern(SectionKindWords::VERSE, DRUMS);
    press(&mut tracker, &EditorKeys::LISTEN);
    let screen = Screen::of(&tracker);
    assert!(screen.has_key(&EditorKeys::STOP_LISTENING), "{:#?}", screen.legend());
    press(&mut tracker, &EditorKeys::STOP_LISTENING);
    assert!(Screen::of(&tracker).has_key(&EditorKeys::LISTEN));
}
