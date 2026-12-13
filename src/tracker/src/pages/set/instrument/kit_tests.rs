// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Instrument side of a kit.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{InstrumentWords, SectionKindWords};
use llamatron_model::objects::kit_hits::KitHits;
use llamatron_model::objects::setlist::Setlist;
use llamatron_screen_reader::reader::{go_down_to, go_right_to, go_to, go_up_to, press, Screen};
use llamatron_session::music::keyswitches::note_text;
use llamatron_synthesis::constants::file_format::KitVoiceWords;
use llamatron_synthesis::constants::spec::{self, DRUMS};
use llamatron_synthesis::synth::oscillators::kit::text::{MSG_LEVEL, MSG_NOTE};

use crate::keybindings::{
    ChoiceDialog, ConfirmDialog, InstrumentEditor as Keys, KitGrid, PatternEditor, ValueField,
};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::page_core::app::TrackSide;
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::testing::scenarios::Scenario;
use crate::testing::test_names::{self, BEAT, FOO};

const SNARE: &str = "Snare";
const KICK: &str = "Kick";
const MODEL: &str = "Model";
const GATED: &str = "Gated";
const PAN: &str = "Pan";
const MIX: &str = "MIX";
const TYPE: &str = "Type";
const KIT: &str = "MechaDrum (Kit)";
const ONE_DRUM: &str = "MechaDrum (Voice)";
/// The place of the snare among the kit's voices.
const SNARE_VOICE: usize = 2;

/// The Oscillators tab of the drums track's kit, with the cursor on its first voice.
fn kit() -> Tracker {
    let mut tracker = Scenario::KITS.on_clip_pattern(SectionKindWords::VERSE, DRUMS);
    press(&mut tracker, &KitGrid::INSTRUMENT);
    tracker.process_requests();
    go_down_to(&mut tracker, KICK);
    tracker
}

/// A setting of the snare as the set has it, or None for a setting it does not have.
fn snare_setting(tracker: &Tracker, key: &str) -> Option<Data> {
    let song = tracker.app.session.document.song();
    let data = song.track(DRUMS)?.own_instrument().to_data();
    let oscillators = data.get(InstrumentWords::SOUND)?.get(spec::OSCILLATORS)?.clone();
    let voice = oscillators.get(spec::KIT_VOICES)?.as_list()?.get(SNARE_VOICE)?;
    voice.get(key).cloned()
}

#[test]
fn moving_along_the_voices_shows_each_ones_settings_and_changes_nothing() {
    let mut tracker = kit();
    let before = tracker.app.session.document.setlist().to_data();
    let heading = SNARE.to_uppercase();
    assert!(!Screen::of(&tracker).shows(&heading));
    go_down_to(&mut tracker, SNARE);
    assert!(Screen::of(&tracker).shows(&heading));
    assert_eq!(tracker.app.session.document.setlist().to_data(), before);
}

#[test]
fn a_voices_settings_are_changed_in_the_columns_beside_it() {
    let mut tracker = kit();
    go_down_to(&mut tracker, SNARE);
    tracker.press(keys::RIGHT);
    go_up_to(&mut tracker, MODEL);
    press(&mut tracker, &ValueField::MORE);
    assert!(Screen::of(&tracker).shows(GATED));
    let model = snare_setting(&tracker, spec::SNARE_MODEL);
    assert_eq!(model, Some(Data::text(spec::GATED)));
    go_right_to(&mut tracker, PAN);
    press(&mut tracker, &ValueField::LESS);
    let pan = snare_setting(&tracker, KitVoiceWords::PAN);
    assert_eq!(pan, Some(Data::Whole(-1)));
}

#[test]
fn a_voices_level_steps_by_one_and_its_note_shows_its_name_with_its_number() {
    let mut tracker = kit();
    go_down_to(&mut tracker, SNARE);
    go_to(&mut tracker, &[MSG_LEVEL]);
    let level = snare_setting(&tracker, spec::LEVEL).and_then(|level| level.as_i64());
    press(&mut tracker, &ValueField::MORE);
    let stepped = snare_setting(&tracker, spec::LEVEL).and_then(|level| level.as_i64());
    assert_eq!(stepped, level.map(|level| level + 1));
    let note = snare_setting(&tracker, KitVoiceWords::NOTE).and_then(|note| note.as_i64());
    let shown = note.map(|note| note_text(tracker.app.session.document.setlist(), note));
    assert_eq!(Screen::of(&tracker).value_beside(MSG_NOTE), shown);
}

#[test]
fn a_voice_is_renamed_and_its_row_in_the_pattern_with_it() {
    let mut tracker = kit();
    go_down_to(&mut tracker, SNARE);
    press(&mut tracker, &ValueField::ENTER);
    for _ in SNARE.chars() {
        tracker.press(keys::BACKSPACE);
    }
    for letter in FOO.chars() {
        tracker.press(&letter.to_string());
    }
    tracker.press(keys::ENTER);
    let name = snare_setting(&tracker, KitVoiceWords::NAME);
    assert_eq!(name, Some(Data::text(FOO)));
    press(&mut tracker, &ValueField::CLEAR);
    assert!(Screen::of(&tracker).shows(SNARE));
}

#[test]
fn reset_puts_back_the_voice_under_the_cursor() {
    let mut tracker = kit();
    assert!(Screen::of(&tracker).cursor_on(KICK));
    go_down_to(&mut tracker, SNARE);
    tracker.press(keys::RIGHT);
    go_up_to(&mut tracker, MODEL);
    press(&mut tracker, &ValueField::MORE);
    press(&mut tracker, &Keys::RESET);
    let title = Screen::of(&tracker).dialog_title();
    assert!(title.is_some_and(|title| title.contains(SNARE)));
    press(&mut tracker, &ConfirmDialog::ANSWER);
    assert_eq!(snare_setting(&tracker, spec::SNARE_MODEL), None);
    assert!(!Screen::of(&tracker).shows(GATED));
}

/// The hits of the kit's preview pattern.
fn preview_hits(tracker: &Tracker) -> KitHits {
    let song = tracker.app.session.document.song();
    let track = song.track(DRUMS).expect("the track");
    let preview = track.own_instrument().preview();
    preview.expect("the preview pattern").hits().clone()
}

#[test]
fn a_kit_pattern_is_loaded_over_the_preview_pattern() {
    let mut tracker = kit();
    press(&mut tracker, &Keys::PREVIEW_PATTERN);
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    assert!(screen.has_key(&KitGrid::HEAR_VOICE));
    press(&mut tracker, &PatternEditor::LOAD_OVER);
    go_to(&mut tracker, &[BEAT]);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    press(&mut tracker, &ConfirmDialog::ANSWER);
    let beat = tracker.app.session.document.setlist().pattern(BEAT);
    let beat = beat.expect("the beat").hits().clone();
    assert_eq!(preview_hits(&tracker), beat);
    let saved = tracker.app.session.document.setlist().to_data();
    assert!(Setlist::from_data(&saved).is_ok());
}

#[test]
fn only_patterns_of_the_instruments_kind_are_loaded_over_its_preview() {
    let mut tracker = Scenario::DRUMS_FIRST.on_arrange();
    let kick = test_names::KICK;
    let page = track_page(&tracker.app, kick, TrackSide::Instrument, SideCursor::InSide);
    tracker.app.show_page(page);
    tracker.process_requests();
    press(&mut tracker, &Keys::PREVIEW_PATTERN);
    tracker.process_requests();
    press(&mut tracker, &PatternEditor::LOAD_OVER);
    let picker = Screen::of(&tracker);
    assert!(picker.shows(BEAT), "{:#?}", picker.lines());
    assert!(!picker.shows(test_names::TUNE));
}

#[test]
fn a_kit_tracks_type_picker_offers_kits_alone() {
    let mut tracker = kit();
    let shown = Screen::of(&tracker);
    assert!(shown.shows(KIT) && shown.shows(MIX), "{:#?}", shown.lines());
    tracker.press(keys::UP);
    assert!(Screen::of(&tracker).cursor_on(TYPE));
    press(&mut tracker, &ValueField::ENTER);
    let picker = Screen::of(&tracker);
    assert!(picker.shows(KIT) && !picker.shows(ONE_DRUM));
}
