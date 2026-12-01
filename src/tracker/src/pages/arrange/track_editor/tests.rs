// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `track_editor`.

use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::file_format::SongSetting;
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_names::{generator_names, keys, label_keys};

use super::*;
use crate::document::Document;
use crate::fields::field_page::FieldPage;
use crate::fields::pickers::groove_names;
use crate::fields::presented::track::OctaveSide;
use crate::keybindings::{FieldPage as FieldKeys, OffsetsEditor, PromptDialog as PromptKeys};
use crate::settings::sorted_names;
use crate::testing::screen_reader::{
    move_cursor_to, move_down_to, move_right_to, press_until_shown, Screen,
};
use crate::ui::app::Tracker;
use crate::ui::keys::first_key;

/// A song of two tracks, bass and lead, and one scene.
const TWO_TRACK_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/two_track_set.yml");

/// The tracker on the track editor of the bass track.
fn on_the_bass_track() -> Tracker {
    let setlist = Setlist::read_text(TWO_TRACK_SET).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker.app.show_page(Box::new(FieldPage::new(TrackEditor {
        name: file_format::Row::BASS.to_string(),
    })));
    tracker.settle();
    tracker
}

/// On the track page, `[` and `]` step the Groove through its picker's choices: from above, off, then the set's
/// grooves by name, stopping at the first.
#[test]
fn groove_steps_through_from_above_off_and_the_grooves() {
    let mut tracker = on_the_bass_track();
    let label = labels::MSG_GROOVE_LABEL;
    let groove = |tracker: &Tracker| {
        track_written(&tracker.app, file_format::Row::BASS, TrackSetting::GROOVE)
    };
    let shows = |tracker: &Tracker, value: &str| {
        let shown = Screen::of(tracker).value_at_cursor(label);
        shown.is_some_and(|shown| shown.starts_with(value))
    };
    let first_groove = sorted_names(&groove_names(&tracker.app))[0].clone();
    assert!(move_cursor_to(&mut tracker, &[label]));
    tracker.press(first_key(&FieldKeys::LESS));
    assert_eq!(groove(&tracker), None, "from above is the first choice");
    tracker.press(first_key(&FieldKeys::MORE));
    assert_eq!(groove(&tracker), Some(Data::Bool(false)));
    assert!(shows(&tracker, marks::MSG_GROOVE_OFF_SHOWN));
    tracker.press(first_key(&FieldKeys::MORE));
    assert_eq!(groove(&tracker), Some(Data::text(&first_groove)));
    assert!(shows(&tracker, &first_groove));
    tracker.press(first_key(&FieldKeys::LESS));
    tracker.press(first_key(&FieldKeys::LESS));
    assert_eq!(groove(&tracker), None);
}

/// Type a new name into the rename prompt over the old one, and press ENTER.
fn type_name(tracker: &mut Tracker, old: &str, new: &str) {
    for _ in old.chars() {
        tracker.press(first_key(&PromptKeys::ERASE));
    }
    for character in new.chars() {
        tracker.press(&character.to_string());
    }
    tracker.press(first_key(&PromptKeys::DONE));
}

/// The offsets the bass track's built-in arpeggiator holds, as written.
fn bass_arp_offsets(tracker: &Tracker) -> Option<Data> {
    let song = tracker.app.document.song();
    let track = song.get_track(file_format::Row::BASS)?;
    let built_ins = track.get_written(TrackSetting::BUILT_IN)?;
    built_ins
        .get(generator_names::ARP)?
        .get(generator_names::OFFSETS)
        .cloned()
}

/// On the track page's Arp tab, ENTER on Offsets opens the offsets editor over the track's own arpeggiator, titled
/// by the track, and `]` there raises the first step's offset on the track.
#[test]
fn enter_on_a_built_in_arps_offsets_edits_the_tracks_own_arpeggiator() {
    let mut tracker = on_the_bass_track();
    let label = labels::MSG_OFFSETS_LABEL;
    // The Arp tab is the one showing its Octave jump; its box is cut to the page, Offsets below its last row.
    assert!(move_cursor_to(&mut tracker, &[labels::MSG_KIND_LABEL]));
    let arp_tab = labels::MSG_OCTAVE_JUMP_LABEL;
    assert!(press_until_shown(&mut tracker, keys::PAGEDOWN, arp_tab));
    assert!(move_down_to(&mut tracker, label));
    tracker.press(first_key(&FieldKeys::ENTER));
    let owner = named(
        labels::MSG_TRACK_CAPTION_NAME,
        &[(fill::NAME, file_format::Row::BASS.into())],
    );
    let title = named(
        labels::MSG_EDITING_BUILT_IN_CAPTION,
        &[
            (
                fill::KIND,
                file_format::FileLayout::TRACK.to_uppercase().into(),
            ),
            (fill::NAME, owner.as_str().into()),
            (
                fill::WHAT,
                generator_names::ARPEGGIATOR.to_uppercase().into(),
            ),
        ],
    );
    assert!(Screen::of(&tracker).shows(&title), "{title}");
    let unmoved = Data::whole(0);
    let first = |tracker: &Tracker| {
        let offsets = bass_arp_offsets(tracker)?;
        offsets.as_list()?.first().cloned()
    };
    assert_eq!(first(&tracker), Some(unmoved));
    tracker.press(first_key(&OffsetsEditor::MORE));
    assert_eq!(first(&tracker), Some(Data::whole(1)));
}

/// On the track editor's Lowest octave, ENTER asks for the octave and the octave typed is the field's value; Bksp
/// gives back the lowest octave.
#[test]
fn enter_on_lowest_octave_asks_for_it_and_bksp_gives_back_the_lowest() {
    let mut tracker = on_the_bass_track();
    let label = labels::MSG_LOWEST_OCTAVE_LABEL;
    assert!(move_cursor_to(&mut tracker, &[labels::MSG_KIND_LABEL]));
    assert!(move_right_to(&mut tracker, label));
    let value = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
    let before = value(&tracker).expect("the cursor is on Lowest octave");
    tracker.press(first_key(&FieldKeys::ENTER));
    assert_eq!(Screen::of(&tracker).dialog_title().as_deref(), Some(label));
    let typed = "1";
    type_name(&mut tracker, &before, typed);
    assert_eq!(value(&tracker).as_deref(), Some(typed));
    tracker.press(first_key(&FieldKeys::CLEAR));
    assert_eq!(value(&tracker), Some(before));
}

/// On the track editor, `[` and `]` step an end of the octaves and stop at the end of the octaves and at the other
/// end: Highest octave stays at the top, steps down one, and Lowest octave steps up no further than it.
#[test]
fn octave_ends_step_and_stop_at_the_octaves_and_each_other() {
    let mut tracker = on_the_bass_track();
    let end = |tracker: &Tracker, side: OctaveSide| {
        let written = track_written(&tracker.app, file_format::Row::BASS, side.setting());
        written.and_then(|value| value.as_i64())
    };
    assert!(move_cursor_to(&mut tracker, &[labels::MSG_KIND_LABEL]));
    assert!(move_right_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL));
    assert!(move_down_to(&mut tracker, labels::MSG_HIGHEST_OCTAVE_LABEL));
    tracker.press(first_key(&FieldKeys::MORE));
    assert_eq!(
        end(&tracker, OctaveSide::Highest),
        None,
        "the top is its default"
    );
    tracker.press(first_key(&FieldKeys::LESS));
    let highest = MAX_OCTAVE - 1;
    assert_eq!(end(&tracker, OctaveSide::Highest), Some(highest));
    // Lowest octave stands just above Highest octave, in the same column.
    tracker.press(keys::UP);
    assert!(Screen::of(&tracker).cursor_on(labels::MSG_LOWEST_OCTAVE_LABEL));
    for _ in MIN_OCTAVE..=MAX_OCTAVE {
        tracker.press(first_key(&FieldKeys::MORE));
    }
    assert_eq!(end(&tracker, OctaveSide::Lowest), Some(highest));
}

fn track_names(tracker: &Tracker) -> Vec<String> {
    tracker
        .app
        .document
        .song()
        .tracks()
        .iter()
        .map(|(name, _)| name.clone())
        .collect()
}

/// The track editor renames its track: F2 refuses a name another track has, and ENTER on the Name field asks for a
/// new name and renames the track, the page following it.
#[test]
fn the_track_editor_renames_its_track() {
    let mut tracker = on_the_bass_track();
    tracker.press(keys::F2);
    type_name(&mut tracker, file_format::Row::BASS, label_keys::LEAD);
    assert_eq!(
        track_names(&tracker),
        vec![file_format::Row::BASS, label_keys::LEAD],
        "a taken name is refused"
    );
    assert!(
        tracker
            .screen_drawn()
            .map
            .place()
            .ends_with(labels::MSG_NAME_LABEL),
        "the cursor on Name"
    );
    tracker.press(first_key(&FieldKeys::ENTER));
    assert_eq!(tracker.top().name(), "PromptDialog");
    type_name(&mut tracker, file_format::Row::BASS, SongSetting::GROOVE);
    assert_eq!(
        track_names(&tracker),
        vec![SongSetting::GROOVE, label_keys::LEAD]
    );
    assert!(
        tracker
            .top_page()
            .map(|page| page.identity().crumbs(&tracker.app))
            .unwrap_or_default()
            .iter()
            .any(|crumb| crumb.contains(SongSetting::GROOVE)),
        "the page follows the rename"
    );
}
