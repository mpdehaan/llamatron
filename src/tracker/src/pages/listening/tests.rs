// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests which clips can be listened to, and a pattern listened to.

use llamatron_model::file::constants::file_format::SectionKindWords;
use llamatron_screen_reader::reader::{press, Screen};
use llamatron_session::document::Document;
use llamatron_synthesis::constants::spec::DRUMS;

use super::*;
use crate::keybindings::PatternEditor as EditorKeys;
use crate::testing::scenarios::Scenario;
use crate::testing::sets::read_set;
use crate::testing::test_names::LEAD;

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

#[test]
fn a_clip_whose_track_is_off_is_refused() {
    let document = Document::new(read_set("pages/listening.yml"), None);
    let app = App::new(document);
    let track_that_is_off = "bass track";
    assert!(clip_refusal(&app, track_that_is_off).is_some());
    assert!(clip_refusal(&app, LEAD).is_none());
}
