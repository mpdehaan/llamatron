// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `file_page`.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_names::file_format::VISUALIZER_NAMES;
use llamatron_names::{keys, test_names};

use super::*;
use crate::document::settings::{hidden_visualizers, mode_name};
use crate::document::Document;
use crate::fields::field_page::FieldPage;
use crate::keybindings::{
    ChoiceDialog as PickerKeys, ConfirmDialog as ConfirmKeys, FieldPage as FieldKeys,
    PickManyDialog as PickKeys,
};
use crate::main::tracker::Tracker;
use crate::preferences::track_instrument::new_track_instrument;
use crate::preferences::TrackInstrumentDefault;
use crate::testing::screen_reader::{go_right_to, go_to, press, press_until_visible, Screen};

fn new_set() -> App {
    let (melodic, drum) = (false, true);
    let fluidsynth_missing = false;
    let unconfigured = new_track_instrument(
        TrackInstrumentDefault::FluidSynth,
        melodic,
        fluidsynth_missing,
        None,
    );
    let drums = new_track_instrument(
        TrackInstrumentDefault::FluidSynth,
        drum,
        fluidsynth_missing,
        None,
    );
    App::new(Document::new_set(unconfigured, drums).expect("a new set"))
}

/// Track Inst. Default offers FluidSynth only where it is installed, starts on BuiltIn where it is not, and takes
/// the choice made in its picker.
#[test]
fn track_inst_default_offers_fluidsynth_only_where_installed() {
    let shown = |choice: TrackInstrumentDefault| {
        named_in(labels::MSG_TRACK_INSTRUMENT_DEFAULT_NAMES, choice.word())
    };
    let mut tracker = Tracker::new(new_set().document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_TRACK_INSTRUMENT_DEFAULT_LABEL;
    press(&mut tracker, &FieldKeys::INTO_TAB);
    press_until_visible(&mut tracker, keys::PAGEDOWN, label);
    let built_in = shown(TrackInstrumentDefault::BuiltIn);
    go_to(&mut tracker, &[label, &built_in]);
    press(&mut tracker, &FieldKeys::ENTER);
    let fluidsynth = shown(TrackInstrumentDefault::FluidSynth);
    let external = shown(TrackInstrumentDefault::ExternalMidi);
    let picker = Screen::of(&tracker);
    assert!(picker.shows(&external) && !picker.shows(&fluidsynth));
    press(&mut tracker, &PickerKeys::CANCEL);
    let fluidsynth_installed = true;
    tracker.app.fluidsynth_installed = fluidsynth_installed;
    go_to(&mut tracker, &[label]);
    press(&mut tracker, &FieldKeys::ENTER);
    assert!(Screen::of(&tracker).shows(&fluidsynth));
    go_to(&mut tracker, &[&external]);
    press(&mut tracker, &PickerKeys::CHOOSE);
    assert_eq!(
        tracker
            .app
            .preferences
            .track_instrument_default(fluidsynth_installed),
        TrackInstrumentDefault::ExternalMidi
    );
}

/// The Default octave steps with `[` and `]` and stops at the highest octave; it is never typed, so ENTER is not
/// offered on it.
#[test]
fn default_octave_steps_to_the_highest_octave_and_stops() {
    let mut tracker = Tracker::new(new_set().document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_DEFAULT_OCTAVE_LABEL;
    // Octave stands in the Defaults column, beside the General column's field on its line.
    go_to(&mut tracker, &[label]);
    go_right_to(&mut tracker, label);
    assert!(!Screen::of(&tracker).has_key(&FieldKeys::ENTER));
    for _ in MIN_OCTAVE..=MAX_OCTAVE {
        press(&mut tracker, &FieldKeys::MORE);
    }
    let setlist = tracker.app.document.get_setlist();
    let written = setlist.get_written(SetlistSetting::DEFAULT_OCTAVE);
    assert_eq!(written.and_then(Data::as_i64), Some(MAX_OCTAVE));
}

/// Hide visualizers picks the modes the visualizer key leaves out together, and picking none leaves the setting out
/// of the file.
#[test]
fn hide_visualizers_picks_modes_together_and_none_leaves_the_setting_out() {
    let mut tracker = Tracker::new(new_set().document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    let label = labels::MSG_HIDE_VISUALIZERS_LABEL;
    let hidden_mode = VISUALIZER_NAMES[1];
    let shown_mode = mode_name(hidden_mode);
    let flip_the_mode = |tracker: &mut Tracker| {
        go_to(tracker, &[label]);
        press(tracker, &FieldKeys::ENTER);
        assert_eq!(Screen::of(tracker).dialog_title().as_deref(), Some(label));
        go_to(tracker, &[&shown_mode]);
        press(tracker, &PickKeys::FLIP);
        press(tracker, &PickKeys::DONE);
    };
    flip_the_mode(&mut tracker);
    let hidden = hidden_visualizers(tracker.app.document.get_setlist());
    assert_eq!(hidden, vec![hidden_mode.to_string()]);
    assert!(Screen::of(&tracker)
        .value_at_cursor(label)
        .is_some_and(|shown| shown.starts_with(&shown_mode)));
    flip_the_mode(&mut tracker);
    let setlist = tracker.app.document.get_setlist();
    assert!(setlist
        .get_written(SetlistSetting::HIDDEN_VISUALIZERS)
        .is_none());
}

/// The New button asks first where the set has unsaved changes, and on YES starts a new set in its place.
#[test]
fn new_asks_about_unsaved_changes_then_starts_a_new_set() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/clip_of_two_patterns.yml");
    let mut document = Document::open(&path).expect("the scenario's set opens");
    document.change_set(|setlist| {
        setlist.set_written(SetlistSetting::TITLE, Some(Data::text(test_names::CHANGED)));
    });
    let mut tracker = Tracker::new(document);
    tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_NEW_SET_BUTTON]);
    press(&mut tracker, &FieldKeys::ENTER);
    let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
    assert!(title.contains(messages::MSG_UNSAVED_TITLE), "{title}");
    assert_eq!(
        tracker.app.document.get_path(),
        Some(path.as_path()),
        "nothing changes before the answer"
    );
    press(&mut tracker, &ConfirmKeys::ANSWER);
    assert_eq!(tracker.app.document.get_path(), None);
    assert_eq!(Screen::of(&tracker).status(), messages::MSG_STARTED_NEW);
}
