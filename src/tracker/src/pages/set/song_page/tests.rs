// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Song page.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::rational::Rational;
use llamatron_model::objects::song;
use llamatron_screen_reader::reader::{go_to, press, Screen};
use llamatron_session::document::settings::sorted_names;
use llamatron_strings::legends;

use super::*;
use crate::fields::pickers::groove_names;
use crate::keybindings::{FieldPage as FieldKeys, ValueField as ValueKeys};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;

#[test]
fn enter_on_the_export_button_starts_the_export() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    go_to(&mut tracker, &[labels::PageName::EXPORT]);
    press(&mut tracker, &FieldKeys::ENTER);
    assert_eq!(
        Screen::of(&tracker).dialog_title().as_deref(),
        Some(messages::MSG_SAVE_BEFORE_EXPORT_TITLE)
    );
}

#[test]
fn stepping_the_visualizer_back_to_the_sets_choice_leaves_the_songs_own_out() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    let label = labels::MSG_VISUALIZER_LABEL;
    let sets_choice = labels::MSG_SETS_VISUALIZER_CHOICE;
    let shows_sets_choice = |tracker: &Tracker| {
        let value = Screen::of(tracker).value_at_cursor(label);
        value.is_some_and(|value| value.starts_with(sets_choice))
    };
    go_to(&mut tracker, &[label]);
    assert!(shows_sets_choice(&tracker));
    press(&mut tracker, &FieldKeys::MORE);
    assert!(!shows_sets_choice(&tracker));
    assert!(tracker.app.session.document.song().own(&song::VISUALIZER).is_some());
    press(&mut tracker, &FieldKeys::LESS);
    assert!(shows_sets_choice(&tracker));
    assert!(tracker.app.session.document.song().own(&song::VISUALIZER).is_none());
}

#[test]
fn tempo_shows_beats_a_minute_steps_by_a_beat_and_bksp_brings_back_the_default() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    let label = labels::MSG_TEMPO_LABEL;
    let in_bpm = |tempo: i64| named(marks::MSG_TEMPO_SHOWN, &[(fill::TEMPO, tempo.into())]);
    go_to(&mut tracker, &[label]);
    let tempo = tracker.app.session.document.song().get(&song::TEMPO).floor() as i64;
    assert_eq!(Screen::of(&tracker).value_at_cursor(label), Some(in_bpm(tempo)));
    press(&mut tracker, &ValueKeys::MORE);
    let stepped = Rational::whole(i128::from(tempo + 1));
    assert_eq!(tracker.app.session.document.song().own(&song::TEMPO), Some(stepped));
    assert!(Screen::of(&tracker).has_key_labeled(&ValueKeys::CLEAR, legends::LegendWord::RESET));
    press(&mut tracker, &ValueKeys::CLEAR);
    assert_eq!(tracker.app.session.document.song().own(&song::TEMPO), None);
}

/// The song's Groove shows its groove, steps through every groove in name order, opens a picker titled for the song's
/// groove, and offers no Bksp: a song always plays some groove.
#[test]
fn the_songs_groove_steps_through_the_grooves_in_name_order_and_never_clears() {
    let mut tracker = Scenario::TWO_TRACKS.on_song();
    let label = labels::MSG_GROOVE_LABEL;
    let names = sorted_names(&groove_names(&tracker.app));
    let held = |tracker: &Tracker| tracker.app.session.document.song().get(&song::GROOVE);
    go_to(&mut tracker, &[label]);
    let first = held(&tracker);
    let shown = Screen::of(&tracker).value_at_cursor(label).unwrap_or_default();
    assert!(shown.starts_with(&first), "{shown}");
    assert!(!Screen::of(&tracker).has_key(&ValueKeys::CLEAR), "the song's groove offers no Bksp");
    press(&mut tracker, &FieldKeys::MORE);
    let after = names.iter().position(|name| *name == first).map_or(0, |at| at + 1);
    assert_eq!(held(&tracker), names[after]);
    press(&mut tracker, &FieldKeys::ENTER);
    assert_eq!(
        Screen::of(&tracker).dialog_title().as_deref(),
        Some(messages::MSG_SONG_GROOVE_TITLE)
    );
}
