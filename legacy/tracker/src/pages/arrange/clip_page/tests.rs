// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the clip page.

use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::choices::morph_style::MorphStyle;
use llamatron_model::objects::choices::pattern_order::PatternOrder;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::generators::arp::OFFSETS;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::{arp, chords};
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_screen_reader::reader::{
    go_down_to, go_right_to, go_to, go_to_cell, press, turn_to_tab, Screen,
};
use llamatron_strings::{errors, legends, shown};

use super::*;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, ChoiceDialog, FieldPage as FieldKeys, OffsetsEditor, Page,
    PromptDialog as PromptKeys, ValueField as ValueKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::{test_names, type_name};
use crate::widgets::controls::from_above::InheritedLabel;

fn clip_name(tracker: &Tracker) -> Option<String> {
    let song = tracker.app.session.document.song();
    let clip = song.scenes()[0].clip_slot(test_names::LEAD)?;
    clip.own(&clip::NAME)
}

#[test]
fn enter_on_the_name_names_the_clip_and_bksp_gives_back_the_patterns() {
    let mut tracker = Scenario::ONE_CLIP.on_clip(test_names::ONE, test_names::LEAD);
    let name = [labels::MSG_NAME_LABEL];
    go_to(&mut tracker, &name);
    press(&mut tracker, &FieldKeys::ENTER);
    let shown = InheritedLabel { value: test_names::TUNE, above: InheritedFrom::Pattern }.shown();
    type_name(&mut tracker, &shown, test_names::HOOK);
    assert_eq!(clip_name(&tracker), Some(test_names::HOOK.to_string()));
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(clip_name(&tracker), None);
}

#[test]
fn the_page_follows_its_clip_when_its_scenes_move_is_undone_and_redone() {
    let verse = file_format::SectionKindWords::VERSE;
    let chorus = file_format::SectionKindWords::CHORUS;
    let mut tracker = Scenario::TWO_BY_TWO.with_scene_pasted_below(verse, chorus);
    go_to_cell(&mut tracker, verse, test_names::LEAD);
    press(&mut tracker, &ArrangeKeys::EDIT_CLIP);
    tracker.process_requests();
    let caption = named(
        labels::MSG_CLIP_CAPTION_NAME,
        &[(fill::SCENE, verse.into()), (fill::TRACK, test_names::LEAD.into())],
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
    let mut tracker = Scenario::GRAB_FROM_THE_LEAD.on_clip(test_names::ONE, test_names::LEAD);
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    go_right_to(&mut tracker, labels::MSG_GRAB_TRACK_LABEL);
    press(&mut tracker, &FieldKeys::ENTER);
    go_to(&mut tracker, &[test_names::BASS]);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let screen = Screen::of(&tracker);
    let circle = [test_names::LEAD, test_names::BASS].join(marks::MSG_CIRCLE_ARROW);
    let title = screen.dialog_title().unwrap_or_default();
    assert!(title.contains(errors::ERR_CIRCULAR_GRAB_TITLE), "{title}");
    assert!(screen.shows(&circle), "the circle shown: {:#?}", screen.lines());
    let song = tracker.app.session.document.song();
    let lead = song.scenes()[0].clip_slot(test_names::LEAD).expect("the lead's clip");
    assert_eq!(lead.own(&clip::GRAB_TRACK), None);
}

fn clip_of_two_patterns() -> Tracker {
    Scenario::CLIP_OF_TWO_PATTERNS.on_clip(test_names::ONE, test_names::LEAD)
}

fn clip_patterns(tracker: &Tracker) -> Vec<String> {
    tracker.app.session.document.song().scenes()[0]
        .clip_slot(test_names::LEAD)
        .expect("the clip")
        .get(&clip::PATTERNS)
}

#[test]
fn bksp_takes_a_pattern_out_and_keeps_the_last() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[test_names::HOOK]);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(clip_patterns(&tracker), [test_names::TUNE]);
    let first_pattern = [labels::MSG_PATTERNS_LABEL, test_names::TUNE];
    go_to(&mut tracker, &first_pattern);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(clip_patterns(&tracker), [test_names::TUNE]);
    assert_eq!(Screen::of(&tracker).status(), errors::ERR_CLIP_NEEDS_A_PATTERN);
}

#[test]
fn move_carries_a_pattern_down_the_list_in_one_undo() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_PATTERNS_LABEL, test_names::TUNE]);
    press(&mut tracker, &Keys::MOVE_PATTERN);
    tracker.press(crate::keys::constants::keys::DOWN);
    press(&mut tracker, &Keys::DROP);
    assert_eq!(clip_patterns(&tracker), [test_names::HOOK, test_names::TUNE]);
    let cursor = Screen::of(&tracker).cursor_row().unwrap_or_default().to_string();
    assert!(cursor.contains(test_names::TUNE), "the cursor goes with the pattern");
    press(&mut tracker, &Page::UNDO);
    assert_eq!(clip_patterns(&tracker), [test_names::TUNE, test_names::HOOK]);
}

#[test]
fn a_clip_takes_an_existing_pattern_of_its_kind_or_a_new_one() {
    let mut tracker = clip_of_two_patterns();
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let screen = Screen::of(&tracker);
    assert!(
        screen.shows(file_format::SectionKindWords::BRIDGE) && !screen.shows(test_names::BEAT),
        "{:#?}",
        screen.lines()
    );
    for letter in file_format::SectionKindWords::BRIDGE.chars() {
        tracker.press(&letter.to_string());
    }
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    assert_eq!(
        clip_patterns(&tracker),
        [test_names::TUNE, test_names::HOOK, file_format::SectionKindWords::BRIDGE]
    );
    press(&mut tracker, &Keys::ADD_PATTERN);
    tracker.press(crate::keys::constants::keys::DOWN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    press(&mut tracker, &PromptKeys::DONE);
    let added = clip_patterns(&tracker).last().cloned().expect("a pattern");
    assert!(added.starts_with(test_names::LEAD), "{added}");
    assert!(tracker.app.session.document.setlist().pattern(&added).is_some());
}

/// Asks a new pattern for the clip, erases the name offered and types `typed`.
fn name_a_new_pattern(tracker: &mut Tracker, typed: &str) {
    press(tracker, &Keys::ADD_PATTERN);
    tracker.press(crate::keys::constants::keys::DOWN);
    press(tracker, &ChoiceDialog::CHOOSE);
    for _ in 0..MAX_NAME_LENGTH {
        press(tracker, &PromptKeys::ERASE);
    }
    for character in typed.chars() {
        tracker.press(&character.to_string());
    }
    press(tracker, &PromptKeys::DONE);
}

#[test]
fn a_new_patterns_name_is_refused_empty_or_in_use_as_every_name_is() {
    let mut tracker = clip_of_two_patterns();
    let before = clip_patterns(&tracker);
    name_a_new_pattern(&mut tracker, "");
    assert_eq!(Screen::of(&tracker).status(), errors::ERR_EMPTY_NAME);
    name_a_new_pattern(&mut tracker, test_names::TUNE);
    let in_use = named(errors::ERR_NAME_IN_USE, &[(fill::NAME, test_names::TUNE.into())]);
    assert_eq!(Screen::of(&tracker).status(), in_use);
    assert_eq!(clip_patterns(&tracker), before);
}

#[test]
fn a_new_pattern_added_is_an_undo_step_of_its_own() {
    let mut tracker = clip_of_two_patterns();
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    for letter in file_format::SectionKindWords::BRIDGE.chars() {
        tracker.press(&letter.to_string());
    }
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let with_the_bridge = clip_patterns(&tracker);
    press(&mut tracker, &Keys::ADD_PATTERN);
    tracker.press(crate::keys::constants::keys::DOWN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    press(&mut tracker, &PromptKeys::DONE);
    let added = clip_patterns(&tracker).last().cloned().expect("a pattern");
    assert!(added.starts_with(test_names::LEAD), "{added}");
    press(&mut tracker, &Page::UNDO);
    assert_eq!(clip_patterns(&tracker), with_the_bridge);
    let setlist = tracker.app.session.document.setlist();
    assert!(setlist.pattern(&added).is_none());
}

#[test]
fn the_cursor_stays_on_its_field_when_undo_shortens_the_list_above() {
    let mut tracker = clip_of_two_patterns();
    let before = clip_patterns(&tracker);
    press(&mut tracker, &Keys::ADD_PATTERN);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    for letter in file_format::SectionKindWords::BRIDGE.chars() {
        tracker.press(&letter.to_string());
    }
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    assert_ne!(clip_patterns(&tracker), before);
    go_to(&mut tracker, &[labels::MSG_PATTERN_ORDER_LABEL]);
    press(&mut tracker, &Page::UNDO);
    assert_eq!(clip_patterns(&tracker), before);
    let screen = Screen::of(&tracker);
    assert!(screen.cursor_on(labels::MSG_PATTERN_ORDER_LABEL), "{:#?}", screen.lines());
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
        let clip = tracker.app.session.document.song().scenes()[0].clip_slot(test_names::LEAD)?;
        clip.own(&clip::PATTERN_ORDER)
    };
    assert_eq!(order(&tracker), Some(PatternOrder::ALL[1]));
    assert_eq!(clip_patterns(&tracker), before);
}

#[test]
fn direction_steps_round_its_short_cycle() {
    let mut tracker = clip_of_two_patterns();
    let direction = |tracker: &Tracker| {
        let clip = tracker.app.session.document.song().scenes()[0].clip_slot(test_names::LEAD)?;
        clip.own(&clip::DIRECTION)
    };
    let last = StepDirection::ALL.last().copied();
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    assert_eq!(direction(&tracker), None, "the pattern's own way");
    press(&mut tracker, &FieldKeys::LESS);
    assert_eq!(direction(&tracker), last);
    press(&mut tracker, &FieldKeys::MORE);
    assert_eq!(direction(&tracker), None);
}

#[test]
fn a_clip_of_several_patterns_shows_a_direction_it_leaves_out_as_each_patterns_own() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    let shown = Screen::of(&tracker).value_at_cursor(labels::MSG_DIRECTION_LABEL);
    assert!(shown.is_some_and(|shown| shown.starts_with(marks::MSG_EACH_PATTERN_DIRECTION_SHOWN)));
}

#[test]
fn a_clips_name_takes_more_characters_than_other_names() {
    let mut tracker = Scenario::ONE_CLIP.on_clip(test_names::ONE, test_names::LEAD);
    go_to(&mut tracker, &[labels::MSG_NAME_LABEL]);
    press(&mut tracker, &FieldKeys::ENTER);
    let shown = InheritedLabel { value: test_names::TUNE, above: InheritedFrom::Pattern }.shown();
    let long: String =
        test_names::HOOK.chars().cycle().take(MAX_NAME_LENGTH as usize + 1).collect();
    type_name(&mut tracker, &shown, &long);
    assert_eq!(clip_name(&tracker), Some(long));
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
    Scenario::REPEATING_CLIP.on_clip(test_names::ONE, test_names::LEAD)
}

fn choose_the_other_pattern_to_morph_to(tracker: &mut Tracker) {
    let morph_to = labels::MSG_MORPH_TO_LABEL;
    go_to(tracker, &[morph_to]);
    press(tracker, &FieldKeys::ENTER);
    assert_eq!(Screen::of(tracker).dialog_title().as_deref(), Some(morph_to));
    go_to(tracker, &[test_names::OTHER]);
    press(tracker, &ChoiceDialog::CHOOSE);
}

fn field_shows(tracker: &Tracker, label: &str, choice: &str) -> bool {
    let value = Screen::of(tracker).value_at_cursor(label);
    value.is_some_and(|shown| shown.starts_with(choice))
}

#[test]
fn morph_to_chooses_a_pattern_and_its_direction_steps() {
    let mut tracker = repeating_clip();
    let (morph_to, direction) = (labels::MSG_MORPH_TO_LABEL, labels::MSG_MORPH_DIRECTION_LABEL);
    choose_the_other_pattern_to_morph_to(&mut tracker);
    let shows = field_shows;
    assert!(shows(&tracker, morph_to, test_names::OTHER));
    go_to(&mut tracker, &[direction]);
    let [first, second, ..] = MorphStyle::WORDS else {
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
        let written = tracker.app.session.document.setlist().to_data();
        Setlist::from_data(&written).map(|_| ())
    };
    assert_eq!(reads_back(&tracker), Ok(()));
    go_to(&mut tracker, &[labels::MSG_MORPH_DIRECTION_LABEL]);
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(reads_back(&tracker), Ok(()));
}

/// Whether the page shows the clip's morph in the style, and the saved set reads it back in that style.
fn morphs_in(tracker: &Tracker, style: &str) -> bool {
    let saved = Setlist::from_data(&tracker.app.session.document.setlist().to_data())
        .ok()
        .and_then(|setlist| {
            let song = setlist.song(setlist.song_names()[0])?;
            let clip = song.scenes()[0].clip_slot(test_names::LEAD)?;
            Some(clip.get(&clip::MORPH_STYLE).word())
        });
    field_shows(tracker, labels::MSG_MORPH_DIRECTION_LABEL, style) && saved == Some(style)
}

#[test]
fn a_morph_set_to_right_returns_to_left_by_its_choice_and_by_bksp() {
    let [left, .., right] = MorphStyle::WORDS else {
        panic!("the morph has directions from both ends");
    };
    let mut tracker = repeating_clip();
    choose_the_other_pattern_to_morph_to(&mut tracker);
    go_to(&mut tracker, &[labels::MSG_MORPH_DIRECTION_LABEL]);
    let steps_from_left_to_right = MorphStyle::WORDS.len() - 1;
    let step = |tracker: &mut Tracker, keys| {
        for _ in 0..steps_from_left_to_right {
            press(tracker, keys);
        }
    };
    step(&mut tracker, &FieldKeys::MORE);
    assert!(morphs_in(&tracker, right));
    press(&mut tracker, &FieldKeys::CLEAR);
    assert!(morphs_in(&tracker, left));
    step(&mut tracker, &FieldKeys::MORE);
    step(&mut tracker, &FieldKeys::LESS);
    assert!(morphs_in(&tracker, left));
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
    assert!(field_shows(&tracker, morph_to, test_names::OTHER));
}

#[test]
fn enter_on_a_built_in_arps_offsets_edits_the_clips_own_arpeggiator() {
    let mut tracker = clip_of_two_patterns();
    let label = arp::MSG_OFFSETS_LABEL;
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    let arp_tab = arp::MSG_TAB_LABEL;
    turn_to_tab(&mut tracker, crate::keys::constants::keys::RIGHT, arp_tab);
    go_down_to(&mut tracker, label);
    press(&mut tracker, &FieldKeys::ENTER);
    let what = arp::MSG_CAPTION_WORD.to_uppercase();
    let shown = Screen::of(&tracker);
    let title = shown.lines().iter().find(|line| line.contains(&what));
    let title = title.expect("the editor's title shows");
    assert!(title.contains(&labels::MSG_CLIP_CAPTION_WORD.to_uppercase()), "{title}");
    let first = |tracker: &Tracker| {
        let clip = tracker.app.session.document.song().scenes()[0].clip_slot(test_names::LEAD)?;
        let offsets = clip.built_in(generators::ARP)?.own(&OFFSETS)?;
        offsets.first().copied().flatten()
    };
    let unmoved = 0;
    let moved_up = 1;
    assert_eq!(first(&tracker), Some(unmoved));
    press(&mut tracker, &OffsetsEditor::MORE);
    assert_eq!(first(&tracker), Some(moved_up));
}

fn on_the_clips_lowest_octave() -> Tracker {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    let chords_tab = chords::MSG_TAB_LABEL;
    turn_to_tab(&mut tracker, crate::keys::constants::keys::RIGHT, chords_tab);
    go_down_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL);
    tracker
}

#[test]
fn a_built_in_lowest_octave_steps_up_to_its_highest() {
    use llamatron_model::values::note::{MAX_OCTAVE, MIN_OCTAVE};
    let mut tracker = on_the_clips_lowest_octave();
    let (lowest, highest) = (labels::MSG_LOWEST_OCTAVE_LABEL, labels::MSG_HIGHEST_OCTAVE_LABEL);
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
    let page_down = crate::keys::constants::keys::PAGEDOWN;
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    let empty_tab = labels::MSG_RESET_DRAWS_TAB;
    turn_to_tab(&mut tracker, page_down, empty_tab);
    assert!(Screen::of(&tracker).has_key(&FieldKeys::TAB_PAGES));
    let chords_tab = chords::MSG_TAB_LABEL;
    tracker.press(page_down);
    let screen = Screen::of(&tracker);
    assert!(screen.chosen_tab().is_some_and(|tab| tab.starts_with(chords_tab)));
    assert!(screen.cursor_row().is_some(), "the cursor is on a field of the Chords tab");
}

#[test]
fn a_ramps_start_the_clip_leaves_out_shows_its_scenes_and_steps_from_it() {
    const SCENE_START: i64 = 50;
    let mut tracker = Scenario::ONE_CLIP.on_clip(test_names::ONE, test_names::LEAD);
    let song = tracker.app.session.document.current_song_name().to_string();
    tracker.app.session.document.change_set(|setlist| {
        let scene = setlist.song_mut(&song).and_then(|song| song.scene_mut(0));
        let started = scene.map(|scene| scene.set(&scene::VELOCITY_IN.start, Some(SCENE_START)));
        assert!(started.is_some_and(|started| started.is_ok()));
    });
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    turn_to_tab(&mut tracker, crate::keys::constants::keys::RIGHT, labels::MSG_VELOCITY_TAB);
    go_down_to(&mut tracker, labels::MSG_START_RAMP_PART);
    let from_scene =
        InheritedLabel { value: &shown::percent(SCENE_START), above: InheritedFrom::Scene }.shown();
    let shown = Screen::of(&tracker).value_at_cursor(labels::MSG_START_RAMP_PART);
    assert_eq!(shown, Some(from_scene));
    press(&mut tracker, &ValueKeys::MORE);
    let song = tracker.app.session.document.song();
    let clip = song.scenes()[0].clip_slot(test_names::LEAD).expect("the lead's clip");
    assert_eq!(clip.own(&clip::VELOCITY_IN.start), Some(SCENE_START + 1));
}

#[test]
fn the_legend_reads_enter_on_the_name_as_rename() {
    let mut tracker = Scenario::ONE_CLIP.on_clip(test_names::ONE, test_names::LEAD);
    go_to(&mut tracker, &[labels::MSG_NAME_LABEL]);
    let screen = Screen::of(&tracker);
    assert!(
        screen.has_key_labeled(&FieldKeys::ENTER, legends::LegendWord::RENAME),
        "{:#?}",
        screen.legend()
    );
}
