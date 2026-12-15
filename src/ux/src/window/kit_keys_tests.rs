// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit pattern's grid by keys on its Kit tab, on a new set: a hit put, its velocity stepped and taken away,
//! each as the session's own change and one undo step; H plays the voice; I opens the instrument's page.

use llamatron_model::objects::track_type::TrackType;
use llamatron_session::document::Document;
use llamatron_session::input::key::Key;
use llamatron_session::pattern_page::kit::edits::KitAct;
use llamatron_session::pattern_page::kit::lane::LANES;
use llamatron_session::pattern_page::kit::KitFocus;
use llamatron_session::testing::fixtures;
use llamatron_strings::text::labels::MSG_INSTRUMENT_SIDE;

use super::pattern_edits_tests::{press, set};
use super::tests::choose;
use super::*;
use crate::actions::UiActionId;
use crate::looks::bespoke::pattern::{shown_pattern, UiPatternTab};
use crate::window::history::UiHistoryDirection;

/// The keys this file presses, each by what it does here.
const BLANK_PATTERN_KEY: Key = Key::Character('b');
const HEAR_VOICE_KEY: Key = Key::Character('h');
const INSTRUMENT_KEY: Key = Key::Character('i');

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const UP_KEY: Key = Key::Up;
/// The most voices a kit of the tests holds, past which a walk down its voices gives up.
const MOST_VOICES: usize = 128;
const SPACE_KEY: Key = Key::Space;
const BACKSPACE_KEY: Key = Key::Backspace;

/// Each act on a kit's voices, by its key, in an order that leaves a hit to act on.
const KIT_KEYS: [(Key, KitAct); 3] =
    [(SPACE_KEY, KitAct::Hit), (Key::Character(']'), KitAct::More), (BACKSPACE_KEY, KitAct::Erase)];

/// The window on a new set, a blank pattern made by B on its kit track's first cell and opened on its Kit tab, the
/// cursor put in its grid by Down from the tab.
pub(super) fn on_kit() -> UiWindow {
    let mut window = UiWindow::new(SetSession::new(fixtures::empty_set()));
    let song = window.session.document.song();
    let tracks = song.shown_tracks().into_iter().map(|(name, _)| name.clone());
    let mut kits = tracks.filter(|name| song.track_type(name) == TrackType::Kit);
    let track = kits.next().expect("a new set has a kit track");
    let scene = song.scene_name(0);
    window.trail.top_mut().cursor = Some(UiCursorPlace::Clip { track, scene });
    press(&mut window, &[BLANK_PATTERN_KEY]);
    assert!(window.page_address().is_pattern(), "B opens the new kit pattern");
    let kit = UiPatternTab::Kit.title().to_string();
    window.trail.top_mut().tab = Some(kit.clone());
    window.trail.top_mut().cursor = Some(UiCursorPlace::Tab(kit));
    press(&mut window, &[DOWN_KEY]);
    window
}

#[test]
fn each_key_of_a_kits_voices_makes_the_sessions_change_as_one_undo_step() {
    let mut window = on_kit();
    assert_eq!(window.trail.top().cursor, Some(UiCursorPlace::Drawing));
    for (key, act) in KIT_KEYS {
        let before = set(&window);
        let document = &window.session.document;
        let shown = shown_pattern(document, window.trail.top()).expect("a pattern's page");
        let edit = shown.page(document).kit_edit(act).expect("the act changes the hit");
        let mut expected = Document::new(before.clone(), None);
        expected.make_kit_edit(&shown.name, &edit).expect("the session makes it");
        press(&mut window, &[key]);
        assert_eq!(set(&window), *expected.setlist(), "{act:?} by {key:?}");
        assert_ne!(set(&window), before, "{act:?} changes the hit");
        window.step_history(UiHistoryDirection::Undo);
        assert_eq!(set(&window), before, "{act:?} is one undo step");
        window.step_history(UiHistoryDirection::Redo);
    }
}

#[test]
fn h_plays_the_voice_and_i_opens_the_instrument_on_its_instrument_side() {
    let mut window = on_kit();
    press(&mut window, &[HEAR_VOICE_KEY]);
    assert!(!window.status().is_refusal, "H plays the voice: {}", window.status().text);
    window.perform(choose(UiActionId::Stop));
    press(&mut window, &[INSTRUMENT_KEY]);
    assert!(matches!(window.page_address(), UiPageAddress::Track { .. }), "I opens a track's page");
    assert_eq!(window.trail.top().tab.as_deref(), Some(MSG_INSTRUMENT_SIDE));
}

/// The kit's voices and its lanes are one column for the arrows (1492 A): Down from the bottom voice reaches the first
/// lane, where `]` steps the hit's velocity, and Up from it comes back to the bottom voice.
#[test]
fn down_from_the_bottom_voice_reaches_the_lanes_and_up_comes_back() {
    let mut window = on_kit();
    press(&mut window, &[SPACE_KEY]);
    let part = |window: &UiWindow| window.trail.top().pattern.kit().part();
    for _ in 0..MOST_VOICES {
        if part(&window) == KitFocus::Lanes {
            break;
        }
        press(&mut window, &[DOWN_KEY]);
    }
    assert_eq!(part(&window), KitFocus::Lanes, "Down reaches the lanes");
    assert_eq!(window.trail.top().pattern.kit().lane(), LANES[0]);
    let before = set(&window);
    press(&mut window, &[Key::Character(']')]);
    assert_ne!(set(&window), before, "] on the lane steps the hit's number");
    press(&mut window, &[UP_KEY]);
    assert_eq!(part(&window), KitFocus::Voices, "Up from the first lane is back on the voices");
}
