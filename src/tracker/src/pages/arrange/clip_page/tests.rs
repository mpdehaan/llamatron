// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the clip page.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{MORPH_STYLE_CHOICES, PATTERN_ORDERS};
use llamatron_names::{generator_names, label_keys, scenario, spec, test_names};
use llamatron_strings::generator_texts::{arp, chords};
use llamatron_strings::{errors, legends, marks};

use super::*;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, ChoiceDialog, FieldPage as FieldKeys, OffsetsEditor, Page,
    PromptDialog as PromptKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{
    go_down_to, go_right_to, go_to, go_to_cell, press, turn_to_tab, Screen,
};
use crate::widgets::controls::from_above::{Above, FromAbove};

fn clip_name(tracker: &Tracker) -> Option<String> {
    let song = tracker.app.document.song();
    let clip = song.scenes()[0].clip_slot(label_keys::LEAD)?;
    clip.stored_value(ClipSlotSetting::NAME)
        .and_then(Data::as_str)
        .map(str::to_string)
}

#[test]
fn enter_on_the_name_names_the_clip_and_bksp_gives_back_the_patterns() {
    let mut tracker = Scenario::ONE_CLIP.on_clip(test_names::ONE, label_keys::LEAD);
    let name = [labels::MSG_NAME_LABEL];
    go_to(&mut tracker, &name);
    press(&mut tracker, &FieldKeys::ENTER);
    let shown = FromAbove {
        value: spec::TUNE,
        above: Above::Pattern,
    }
    .shown();
    for _ in shown.chars() {
        press(&mut tracker, &PromptKeys::ERASE);
    }
    for character in test_names::HOOK.chars() {
        tracker.press(&character.to_string());
    }
    press(&mut tracker, &PromptKeys::DONE);
    assert_eq!(clip_name(&tracker), Some(test_names::HOOK.to_string()));
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(clip_name(&tracker), None);
}

#[test]
fn the_page_follows_its_clip_when_its_scenes_move_is_undone_and_redone() {
    let verse = file_format::SectionKind::VERSE;
    let chorus = file_format::SectionKind::CHORUS;
    let mut tracker = Scenario::TWO_BY_TWO.with_scene_pasted_below(verse, chorus);
    go_to_cell(&mut tracker, verse, label_keys::LEAD);
    press(&mut tracker, &ArrangeKeys::EDIT_CLIP);
    tracker.process_requests();
    let caption = named(
        labels::MSG_CLIP_CAPTION_NAME,
        &[
            (fill::SCENE, verse.into()),
            (fill::TRACK, label_keys::LEAD.into()),
        ],
    );
    let header = Screen::of(&tracker).header();
    assert!(header.contains(&caption), "{header}");
    for step in [&Page::UNDO, &Page::REDO] {
        press(&mut tracker, step);
        let header = Screen::of(&tracker).header();
        assert!(header.contains(&caption), "{header}");
    }
}

#[test]
fn the_key_that_opens_a_pattern_opens_the_first_from_a_setting() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    let pages = tracker.depth();
    press(&mut tracker, &Keys::OPEN_PATTERN);
    tracker.process_requests();
    assert_eq!(tracker.depth(), pages + 1);
}

#[test]
fn the_key_that_opens_a_pattern_opens_the_first_from_the_row_of_tabs() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    let pages = tracker.depth();
    press(&mut tracker, &Keys::OPEN_PATTERN);
    tracker.process_requests();
    assert_eq!(tracker.depth(), pages + 1);
}

#[test]
fn a_grab_into_a_circle_is_refused_in_a_dialog_naming_it() {
    let mut tracker = Scenario::GRAB_FROM_THE_LEAD.on_clip(test_names::ONE, label_keys::LEAD);
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    go_right_to(&mut tracker, labels::MSG_GRAB_TRACK_LABEL);
    press(&mut tracker, &FieldKeys::ENTER);
    go_to(&mut tracker, &[scenario::BASS]);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let screen = Screen::of(&tracker);
    let circle = [scenario::LEAD, scenario::BASS].join(marks::MSG_CIRCLE_ARROW);
    let title = screen.dialog_title().unwrap_or_default();
    assert!(title.contains(errors::ERR_CIRCULAR_GRAB_TITLE), "{title}");
    assert!(
        screen.shows(&circle),
        "the circle shown: {:#?}",
        screen.lines()
    );
    let song = tracker.app.document.song();
    let lead = song.scenes()[0]
        .clip_slot(label_keys::LEAD)
        .expect("the lead's clip");
    assert_eq!(lead.stored_value(ClipSlotSetting::GRAB_TRACK), None);
}

fn clip_of_two_patterns() -> Tracker {
    Scenario::CLIP_OF_TWO_PATTERNS.on_clip(test_names::ONE, label_keys::LEAD)
}

fn clip_patterns(tracker: &Tracker) -> Vec<String> {
    tracker.app.document.song().scenes()[0]
        .clip_slot(label_keys::LEAD)
        .expect("the clip")
        .pattern_names()
}

#[test]
fn bksp_takes_a_pattern_out_and_keeps_the_last() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[test_names::HOOK]);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(clip_patterns(&tracker), [spec::TUNE]);
    let first_pattern = [labels::MSG_PATTERNS_LABEL, spec::TUNE];
    go_to(&mut tracker, &first_pattern);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(clip_patterns(&tracker), [spec::TUNE]);
    assert_eq!(
        Screen::of(&tracker).status(),
        errors::ERR_CLIP_NEEDS_A_PATTERN
    );
}

#[test]
fn move_carries_a_pattern_down_the_list_in_one_undo() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_PATTERNS_LABEL, spec::TUNE]);
    press(&mut tracker, &Keys::MOVE_PATTERN);
    tracker.press(llamatron_names::keys::DOWN);
    press(&mut tracker, &Keys::DROP);
    assert_eq!(clip_patterns(&tracker), [test_names::HOOK, spec::TUNE]);
    let cursor = Screen::of(&tracker)
        .cursor_row()
        .unwrap_or_default()
        .to_string();
    assert!(
        cursor.contains(spec::TUNE),
        "the cursor goes with the pattern"
    );
    press(&mut tracker, &Page::UNDO);
    assert_eq!(clip_patterns(&tracker), [spec::TUNE, test_names::HOOK]);
}

#[test]
fn a_clip_takes_an_existing_pattern_of_its_kind_or_a_new_one() {
    let mut tracker = clip_of_two_patterns();
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let screen = Screen::of(&tracker);
    assert!(
        screen.shows(file_format::SectionKind::BRIDGE) && !screen.shows(test_names::BEAT),
        "{:#?}",
        screen.lines()
    );
    for letter in file_format::SectionKind::BRIDGE.chars() {
        tracker.press(&letter.to_string());
    }
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    assert_eq!(
        clip_patterns(&tracker),
        [
            spec::TUNE,
            test_names::HOOK,
            file_format::SectionKind::BRIDGE
        ]
    );
    press(&mut tracker, &Keys::ADD_PATTERN);
    tracker.press(llamatron_names::keys::DOWN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    press(&mut tracker, &PromptKeys::DONE);
    let added = clip_patterns(&tracker).last().cloned().expect("a pattern");
    assert!(added.starts_with(label_keys::LEAD), "{added}");
    assert!(tracker.app.document.setlist().pattern(&added).is_some());
}

#[test]
fn a_new_pattern_added_is_an_undo_step_of_its_own() {
    let mut tracker = clip_of_two_patterns();
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    for letter in file_format::SectionKind::BRIDGE.chars() {
        tracker.press(&letter.to_string());
    }
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let with_the_bridge = clip_patterns(&tracker);
    press(&mut tracker, &Keys::ADD_PATTERN);
    tracker.press(llamatron_names::keys::DOWN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    press(&mut tracker, &PromptKeys::DONE);
    let added = clip_patterns(&tracker).last().cloned().expect("a pattern");
    assert!(added.starts_with(label_keys::LEAD), "{added}");
    press(&mut tracker, &Page::UNDO);
    assert_eq!(clip_patterns(&tracker), with_the_bridge);
    let setlist = tracker.app.document.setlist();
    assert!(setlist.pattern(&added).is_none());
}

#[test]
fn the_cursor_stays_on_its_field_when_undo_shortens_the_list_above() {
    let mut tracker = clip_of_two_patterns();
    let before = clip_patterns(&tracker);
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    for letter in file_format::SectionKind::BRIDGE.chars() {
        tracker.press(&letter.to_string());
    }
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    assert_ne!(clip_patterns(&tracker), before);
    go_to(&mut tracker, &[labels::MSG_PATTERN_ORDER_LABEL]);
    press(&mut tracker, &Page::UNDO);
    assert_eq!(clip_patterns(&tracker), before);
    let screen = Screen::of(&tracker);
    assert!(
        screen.cursor_on(labels::MSG_PATTERN_ORDER_LABEL),
        "{:#?}",
        screen.lines()
    );
}

#[test]
fn esc_on_adding_a_pattern_leaves_the_next_edit_its_own() {
    let mut tracker = clip_of_two_patterns();
    let before = clip_patterns(&tracker);
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CANCEL);
    go_to(&mut tracker, &[labels::MSG_PATTERN_ORDER_LABEL]);
    press(&mut tracker, &FieldKeys::MORE);
    let order = |tracker: &Tracker| {
        let clip = tracker.app.document.song().scenes()[0].clip_slot(label_keys::LEAD)?;
        clip.pattern_order()
    };
    assert_eq!(order(&tracker).as_deref(), Some(PATTERN_ORDERS[1]));
    assert_eq!(clip_patterns(&tracker), before);
}

#[test]
fn direction_steps_round_its_short_cycle() {
    use llamatron_names::file_format::DIRECTIONS;
    let mut tracker = clip_of_two_patterns();
    let direction = |tracker: &Tracker| {
        let clip = tracker.app.document.song().scenes()[0].clip_slot(label_keys::LEAD)?;
        clip.direction()
    };
    let last = DIRECTIONS.last().map(|last| last.to_string());
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    assert_eq!(direction(&tracker), None, "the pattern's own way");
    press(&mut tracker, &FieldKeys::LESS);
    assert_eq!(direction(&tracker), last);
    press(&mut tracker, &FieldKeys::MORE);
    assert_eq!(direction(&tracker), None);
}

#[test]
fn grab_track_with_no_other_track_says_to_add_one() {
    let mut tracker = clip_of_two_patterns();
    // Grab track stands in the column beside Direction's.
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    go_right_to(&mut tracker, labels::MSG_GRAB_TRACK_LABEL);
    press(&mut tracker, &FieldKeys::ENTER);
    let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
    assert!(title.contains(errors::ERR_NO_OTHER_TRACKS_TITLE), "{title}");
}

const FOUR_REPEATS: &str = "4";

fn repeating_clip() -> Tracker {
    Scenario::REPEATING_CLIP.on_clip(test_names::ONE, label_keys::LEAD)
}

fn choose_the_other_pattern_to_morph_to(tracker: &mut Tracker) {
    let morph_to = labels::MSG_MORPH_TO_LABEL;
    go_to(tracker, &[morph_to]);
    press(tracker, &FieldKeys::ENTER);
    assert_eq!(
        Screen::of(tracker).dialog_title().as_deref(),
        Some(morph_to)
    );
    go_to(tracker, &[scenario::OTHER]);
    press(tracker, &ChoiceDialog::CHOOSE);
}

fn field_shows(tracker: &Tracker, label: &str, choice: &str) -> bool {
    let value = Screen::of(tracker).value_at_cursor(label);
    value.is_some_and(|shown| shown.starts_with(choice))
}

#[test]
fn morph_to_chooses_a_pattern_and_its_direction_steps() {
    let mut tracker = repeating_clip();
    let (morph_to, direction) = (
        labels::MSG_MORPH_TO_LABEL,
        labels::MSG_MORPH_DIRECTION_LABEL,
    );
    choose_the_other_pattern_to_morph_to(&mut tracker);
    let shows = field_shows;
    assert!(shows(&tracker, morph_to, scenario::OTHER));
    go_to(&mut tracker, &[direction]);
    let [first, second, ..] = MORPH_STYLE_CHOICES else {
        panic!("the morph has directions to step through");
    };
    assert!(shows(&tracker, direction, first));
    press(&mut tracker, &FieldKeys::MORE);
    assert!(shows(&tracker, direction, second));
}

#[test]
fn a_clip_given_a_morph_is_a_set_that_reads_back() {
    let mut tracker = repeating_clip();
    choose_the_other_pattern_to_morph_to(&mut tracker);
    let reads_back = |tracker: &Tracker| {
        let written = tracker.app.document.setlist().to_data();
        Setlist::from_data(&written).map(|_| ())
    };
    assert_eq!(reads_back(&tracker), Ok(()));
    go_to(&mut tracker, &[labels::MSG_MORPH_DIRECTION_LABEL]);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(reads_back(&tracker), Ok(()));
}

#[test]
fn a_clip_stepped_down_to_one_repeat_loses_its_morph_until_one_undo() {
    let mut tracker = repeating_clip();
    let (repeat, morph_to) = (labels::MSG_REPEAT_LABEL, labels::MSG_MORPH_TO_LABEL);
    choose_the_other_pattern_to_morph_to(&mut tracker);
    go_to(&mut tracker, &[repeat]);
    assert!(field_shows(&tracker, repeat, FOUR_REPEATS));
    let steps_down_to_one_repeat = 3;
    for _ in 0..steps_down_to_one_repeat {
        press(&mut tracker, &FieldKeys::LESS);
    }
    assert!(!Screen::of(&tracker).shows(morph_to));
    press(&mut tracker, &Page::UNDO);
    go_to(&mut tracker, &[morph_to]);
    assert!(field_shows(&tracker, morph_to, scenario::OTHER));
}

#[test]
fn enter_on_a_built_in_arps_offsets_edits_the_clips_own_arpeggiator() {
    let mut tracker = clip_of_two_patterns();
    let label = labels::MSG_OFFSETS_LABEL;
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    let arp_tab = arp::MSG_TAB_LABEL;
    turn_to_tab(&mut tracker, llamatron_names::keys::RIGHT, arp_tab);
    go_down_to(&mut tracker, label);
    press(&mut tracker, &FieldKeys::ENTER);
    let what = generator_names::ARPEGGIATOR.to_uppercase();
    let shown = Screen::of(&tracker);
    let title = shown.lines().iter().find(|line| line.contains(&what));
    let title = title.expect("the editor's title shows");
    assert!(
        title.contains(&labels::MSG_CLIP_CAPTION_WORD.to_uppercase()),
        "{title}"
    );
    let first = |tracker: &Tracker| {
        let clip = tracker.app.document.song().scenes()[0].clip_slot(label_keys::LEAD)?;
        let built_ins = clip.stored_value(ClipSlotSetting::BUILT_IN)?;
        let offsets = built_ins
            .get(generator_names::ARP)?
            .get(generator_names::OFFSETS)?;
        offsets.as_list()?.first().cloned()
    };
    assert_eq!(first(&tracker), Some(Data::whole(0)));
    press(&mut tracker, &OffsetsEditor::MORE);
    assert_eq!(first(&tracker), Some(Data::whole(1)));
}

fn on_the_clips_lowest_octave() -> Tracker {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    let chords_tab = chords::MSG_TAB_LABEL;
    turn_to_tab(&mut tracker, llamatron_names::keys::RIGHT, chords_tab);
    go_down_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL);
    tracker
}

#[test]
fn a_built_in_lowest_octave_steps_up_to_its_highest() {
    use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
    let mut tracker = on_the_clips_lowest_octave();
    let (lowest, highest) = (
        labels::MSG_LOWEST_OCTAVE_LABEL,
        labels::MSG_HIGHEST_OCTAVE_LABEL,
    );
    for _ in MIN_OCTAVE..=MAX_OCTAVE {
        press(&mut tracker, &FieldKeys::MORE);
    }
    let stepped = Screen::of(&tracker).value_at_cursor(lowest);
    go_down_to(&mut tracker, highest);
    let top = Screen::of(&tracker).value_at_cursor(highest);
    assert!(stepped.is_some());
    assert_eq!(stepped, top);
}

#[test]
fn enter_on_a_built_in_octave_asks_for_it() {
    let mut tracker = on_the_clips_lowest_octave();
    let label = labels::MSG_LOWEST_OCTAVE_LABEL;
    let value = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
    let before = value(&tracker).expect("the cursor is on Lowest octave");
    press(&mut tracker, &FieldKeys::ENTER);
    assert_eq!(Screen::of(&tracker).dialog_title().as_deref(), Some(label));
    for _ in before.chars() {
        press(&mut tracker, &PromptKeys::ERASE);
    }
    let typed = "4";
    tracker.press(typed);
    press(&mut tracker, &PromptKeys::DONE);
    assert_eq!(value(&tracker).as_deref(), Some(typed));
}

#[test]
fn pgdn_turns_past_an_empty_tab() {
    let mut tracker = clip_of_two_patterns();
    let page_down = llamatron_names::keys::PAGEDOWN;
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    let empty_tab = labels::MSG_RESET_DRAWS_TAB;
    turn_to_tab(&mut tracker, page_down, empty_tab);
    assert!(Screen::of(&tracker).has_key(&FieldKeys::TAB_PAGES));
    let chords_tab = chords::MSG_TAB_LABEL;
    tracker.press(page_down);
    let screen = Screen::of(&tracker);
    assert!(screen
        .chosen_tab()
        .is_some_and(|tab| tab.starts_with(chords_tab)));
    assert!(
        screen.cursor_row().is_some(),
        "the cursor is on a field of the Chords tab"
    );
}

#[test]
fn the_legend_reads_enter_on_the_name_as_rename() {
    let mut tracker = Scenario::ONE_CLIP.on_clip(test_names::ONE, label_keys::LEAD);
    go_to(&mut tracker, &[labels::MSG_NAME_LABEL]);
    let screen = Screen::of(&tracker);
    assert!(
        screen.has_key_labeled(&FieldKeys::ENTER, legends::What::RENAME),
        "{:#?}",
        screen.legend()
    );
}
