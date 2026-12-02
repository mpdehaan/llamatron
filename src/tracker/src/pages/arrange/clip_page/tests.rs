// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `clip_page`.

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

/// ENTER on the clip page's Name names the clip, and Bksp gives it back its pattern's name.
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

/// Undo and redo of a scene's move, from the page of a clip in the scene, leave the page showing the same clip.
#[test]
fn the_page_follows_its_clip_when_its_scenes_move_is_undone_and_redone() {
    let verse = file_format::SectionKind::VERSE;
    let chorus = file_format::SectionKind::CHORUS;
    let mut tracker = Scenario::TWO_BY_TWO.with_scene_pasted_below(verse, chorus);
    go_to_cell(&mut tracker, verse, label_keys::LEAD);
    press(&mut tracker, &ArrangeKeys::EDIT_CLIP);
    tracker.process_requests();
    let crumb = named(
        labels::MSG_CLIP_CRUMB,
        &[
            (fill::SCENE, verse.into()),
            (fill::TRACK, label_keys::LEAD.into()),
        ],
    );
    let header = Screen::of(&tracker).header();
    assert!(header.contains(&crumb), "{header}");
    for step in [&Page::UNDO, &Page::REDO] {
        press(&mut tracker, step);
        let header = Screen::of(&tracker).header();
        assert!(header.contains(&crumb), "{header}");
    }
}

/// The key that opens a pattern opens the clip's first where the cursor is on a setting, not on a pattern.
#[test]
fn the_key_that_opens_a_pattern_opens_the_first_from_a_setting() {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]);
    let pages = tracker.depth();
    press(&mut tracker, &Keys::OPEN_PATTERN);
    tracker.process_requests();
    assert_eq!(tracker.depth(), pages + 1);
}

/// The key that opens a pattern opens the clip's first from the row of tabs too.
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

/// Choosing a Grab track that would go round in a circle shows the Circular grab dialog naming the circle, and the
/// grab is not written.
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

/// The clip page of the lead's clip, playing tune then hook, the set also holding bridge and the drum pattern beat.
fn clip_of_two_patterns() -> Tracker {
    Scenario::CLIP_OF_TWO_PATTERNS.on_clip(test_names::ONE, label_keys::LEAD)
}

/// The patterns the clip's list holds, in order.
fn clip_patterns(tracker: &Tracker) -> Vec<String> {
    tracker.app.document.song().scenes()[0]
        .clip_slot(label_keys::LEAD)
        .expect("the clip")
        .pattern_names()
}

/// Bksp on a pattern of the list takes it out of the clip; the last one stays, the status line saying why.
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

/// M picks a pattern up, Down carries it after the next, the cursor going with it, ENTER drops it, and one undo puts
/// the list back.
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

/// A asks whether to add an existing pattern or a new one: the existing ones offered are of the clip's kind, and a
/// new one, named after the track, is made and added.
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

/// A new pattern added to the clip is one undo step of its own: Undo takes the new pattern out of the clip and the
/// set, and leaves the pattern added before it.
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

/// The cursor stays on its field when a row above it goes: with the cursor on Pattern order, Undo takes the pattern
/// added last out of the list above, and the cursor is still on Pattern order.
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

/// Adding a pattern given up with ESC leaves nothing waiting: a choice stepped after it changes its own field, and no
/// pattern is added.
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

/// On the clip page, `[` and `]` step the Direction round its short cycle: back from the pattern's own way to the
/// last direction, and on from there to the pattern's own way again.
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

/// ENTER on Grab track with no other track to grab from says so in a dialog rather than an empty picker.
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

/// The repeating clip's repeats as its Repeat field shows them.
const FOUR_REPEATS: &str = "4";

/// The clip page of the repeating clip.
fn repeating_clip() -> Tracker {
    Scenario::REPEATING_CLIP.on_clip(test_names::ONE, label_keys::LEAD)
}

/// Choose the set's other pattern in the Morph to field's list, leaving the cursor on the field.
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

/// Whether the field under the cursor has a label and shows a value, before any mark of its kind.
fn field_shows(tracker: &Tracker, label: &str, choice: &str) -> bool {
    let value = Screen::of(tracker).value_at_cursor(label);
    value.is_some_and(|shown| shown.starts_with(choice))
}

/// On a repeating clip, ENTER on Morph to lists the set's other pattern, choosing it shows it and brings Morph
/// direction, and `]` there steps the direction from its first to the next.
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

/// A clip given a pattern to morph to, its Morph direction never touched or cleared with Bksp, is a set that reads
/// back as a saved file would.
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

/// A morphing clip stepped down to one repeat loses its morph, whose fields leave the page, and one undo brings the
/// last repeat and the morph back together.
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

/// On the clip page's Arp tab, ENTER on Offsets opens the offsets editor over the clip's own arpeggiator, titled by
/// the clip, and `]` there raises the first step's offset on the clip.
#[test]
fn enter_on_a_built_in_arps_offsets_edits_the_clips_own_arpeggiator() {
    let mut tracker = clip_of_two_patterns();
    let label = labels::MSG_OFFSETS_LABEL;
    // From the row of tabs, Right steps the tabs, past any that hold no field; Offsets may stand below the rows the
    // Arp tab's box shows.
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

/// The tracker on the clip page with the cursor on Lowest octave of the clip's own chord generator, on the Chords
/// tab.
fn on_the_clips_lowest_octave() -> Tracker {
    let mut tracker = clip_of_two_patterns();
    go_to(&mut tracker, &[labels::MSG_FOLLOW_ACTION_LABEL]);
    press(&mut tracker, &FieldKeys::TO_TABS);
    let chords_tab = chords::MSG_TAB_LABEL;
    turn_to_tab(&mut tracker, llamatron_names::keys::RIGHT, chords_tab);
    go_down_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL);
    tracker
}

/// On the clip page's Chords tab, `]` steps Lowest octave of the clip's own chord generator up no further than its
/// Highest octave.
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

/// On the clip page's Chords tab, ENTER on Lowest octave asks for the octave of the clip's own chord generator, and
/// the octave typed is the field's value.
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

/// In a song with no draws, PgDn turns onto the empty Reset Draws tab, which leaves the cursor on the row of tabs,
/// and on past it to the Chords tab, the cursor back on a field in the box.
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

/// With the cursor on the clip page's Name, the legend reads ENTER as rename.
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
