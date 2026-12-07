// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the song wizard's page as a person uses it: its tabs reached with PgUp and PgDn, each tree's nodes with the
//! arrows, each panel's fields by their drawn labels, and what a choice on a panel does to the tree, to the Apply
//! tab's summary and to the song Apply makes.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::{Scene, Song};
use llamatron_model::values::scale::ScaleType;
use llamatron_names::file_format::{Row, SectionKind, TrackSetting, VelocitySetting};
use llamatron_names::generator_names::{ACTIVITY, MUSICIAN};
use llamatron_names::{fill, keys};
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;
use llamatron_strings::{labels, legends, marks, messages, named};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::grid::{Grid, GRIDS};
use llamatron_wizard::last_chorus::LEAD_DOUBLES;
use llamatron_wizard::returns::PICKED_CHANGES;
use llamatron_wizard::writing::fills::ENTRIES;
use llamatron_wizard::writing::section_drums::DRUM_SHAPES;

use super::names::arc_name;
use crate::document::settings::named_in;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, ChoiceDialog as ChoiceKeys, ConfirmDialog as ConfirmKeys,
    Page as PageKeys, PatternEditor as EditorKeys, WizardPage as Keys,
};
use crate::main::tracker::Tracker;
use crate::music::scales::scale_label;
use crate::screen::drawing::BoxCharacters as Boxes;
use crate::screen::text::cell_width;
use crate::tables::generator_views::{view_of, SettingView};
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{
    go_down_to, go_down_to_button, go_down_to_line, go_right_to, go_right_to_button, go_to,
    go_up_to, press, press_until_visible, turn_to_tab, Screen,
};
use crate::widgets::controls::from_above::{Above, FromAbove};

/// A section's node as the tree names it where the song has several sections of its kind.
fn numbered(kind: &str, number: i64) -> String {
    named(
        labels::MSG_WIZARD_SECTION_NODE,
        &[(fill::PART, kind.into()), (fill::NUMBER, number.into())],
    )
}

/// What a value given from above is marked with after it.
fn mark_of(above: Above) -> String {
    let marked = FromAbove { value: "", above }.shown();
    marked.trim().to_string()
}

/// The value beside a label on the cursor's row, without the mark of a field that opens a picker.
fn shown(tracker: &Tracker, label: &str) -> String {
    let value = Screen::of(tracker)
        .value_at_cursor(label)
        .unwrap_or_default();
    value
        .trim_end_matches(marks::MSG_PICKER_MARK)
        .trim()
        .to_string()
}

fn song_names(tracker: &Tracker) -> Vec<String> {
    let setlist = tracker.app.document.setlist();
    setlist
        .song_names()
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// The wizard opened from the main screen, on a tab.
fn wizard_on(tab: &str) -> Tracker {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    turn_to_tab(&mut tracker, keys::PAGEDOWN, tab);
    tracker
}

/// The tree's side of each row of the box: what stands between the box's side and the rule beside the tree.
fn tree_side(line: &str) -> &str {
    line.split(Boxes::BAR).nth(1).unwrap_or_default()
}

/// The row of the tree's node of a name, as drawn, or nothing where the tree shows no such node.
fn tree_row(tracker: &Tracker, name: &str) -> String {
    let screen = Screen::of(tracker);
    let row = screen
        .lines()
        .iter()
        .map(|line| tree_side(line))
        .find(|side| side.contains(name));
    row.map(str::to_string).unwrap_or_default()
}

/// The cell a text starts at in a line, where the line holds it.
fn column_in(line: &str, text: &str) -> Option<usize> {
    let at = line.find(text)?;
    Some(cell_width(&line[..at]))
}

/// How many scenes, a section each, the song Apply makes has.
fn applied_sections(tracker: &mut Tracker) -> usize {
    applied(tracker).scenes().len()
}

/// The text of the tree's rows that hold a section's Energy bar, top to bottom.
fn tree_text(tracker: &Tracker) -> Vec<String> {
    let full = marks::MSG_ENERGY_FULL;
    let empty = marks::MSG_ENERGY_EMPTY;
    let screen = Screen::of(tracker);
    let rows = screen
        .lines()
        .iter()
        .filter(|line| line.contains(full) || line.contains(empty));
    rows.cloned().collect()
}

/// Into a node's panel from the tree with ENTER, which lands on the panel's first field, then down onto a field by
/// its label.
fn into_panel_at(tracker: &mut Tracker, node: &str, label: &str) {
    go_to(tracker, &[node]);
    press(tracker, &Keys::ENTER);
    go_down_to(tracker, label);
}

/// The label the Musician's page gives a setting.
fn musician_label(setting: &str) -> &'static str {
    let view = view_of(MUSICIAN).expect("the Musician's page");
    let label = view
        .every_setting()
        .into_iter()
        .find_map(|shown| match shown {
            SettingView::Choice(choice) if choice.setting == setting => Some(choice.label),
            _ => None,
        });
    label.expect("the setting's label")
}

/// Applies the song and gives the song it made.
fn applied(tracker: &mut Tracker) -> Song {
    turn_to_tab(tracker, keys::PAGEDOWN, labels::MSG_WIZARD_APPLY_TAB);
    go_to(tracker, &[labels::MSG_WIZARD_APPLY_BUTTON]);
    press(tracker, &Keys::ENTER);
    tracker.process_requests();
    tracker.app.document.song().clone()
}

#[test]
fn w_on_the_main_screen_opens_the_wizard_on_its_genre_tab_with_two_columns_and_next() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let chosen = Screen::of(&tracker).chosen_tab();
    assert_eq!(chosen.as_deref(), Some(labels::MSG_WIZARD_GENRE_TAB));
    for label in [
        labels::MSG_GENRE_LABEL,
        labels::MSG_SUBGENRE_LABEL,
        labels::MSG_SCALE_LABEL,
        labels::MSG_WIZARD_KEY_LABEL,
    ] {
        go_to(&mut tracker, &[label]);
    }
    go_to(&mut tracker, &[labels::MSG_GENRE_LABEL]);
    go_right_to(&mut tracker, labels::MSG_TEMPO_LABEL);
    go_down_to(&mut tracker, labels::MSG_NAME_LABEL);
    assert_eq!(shown(&tracker, labels::MSG_NAME_LABEL), SUBGENRES[0].name);
    let screen = Screen::of(&tracker);
    assert!(screen.shows(labels::MSG_WIZARD_NEXT));
    assert!(!screen.shows(labels::MSG_WIZARD_BACK));
}

#[test]
fn stepping_the_tempo_makes_it_the_songs_own_and_bksp_gives_it_back_to_the_subgenre() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let set_before = tracker.app.document.setlist().to_data();
    let mark = mark_of(Above::Subgenre);
    go_to(&mut tracker, &[labels::MSG_GENRE_LABEL]);
    go_right_to(&mut tracker, labels::MSG_TEMPO_LABEL);
    let drawn = shown(&tracker, labels::MSG_TEMPO_LABEL);
    assert!(drawn.ends_with(&mark), "{drawn}");
    let drawn_tempo: i64 = drawn.trim_end_matches(&mark).trim().parse().unwrap();
    let band = &SUBGENRES[0].tempo;
    let range = named(
        labels::MSG_WIZARD_TEMPO_RANGE,
        &[
            (fill::LOWEST, band.slowest.into()),
            (fill::HIGHEST, band.fastest.into()),
        ],
    );
    assert!(Screen::of(&tracker).shows(&range));
    press(&mut tracker, &Keys::MORE);
    let one_faster = drawn_tempo + 1;
    assert_eq!(
        shown(&tracker, labels::MSG_TEMPO_LABEL),
        one_faster.to_string()
    );
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(shown(&tracker, labels::MSG_TEMPO_LABEL), drawn);
    assert_eq!(tracker.app.document.setlist().to_data(), set_before);
}

#[test]
fn a_stepped_key_is_given_back_to_the_subgenre_by_bksp_or_by_picking_the_marked_choice() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let mark = mark_of(Above::Subgenre);
    let label = labels::MSG_WIZARD_KEY_LABEL;
    go_to(&mut tracker, &[label]);
    let drawn = shown(&tracker, label);
    assert!(drawn.ends_with(&mark), "{drawn}");
    press(&mut tracker, &Keys::MORE);
    assert!(!shown(&tracker, label).ends_with(&mark));
    assert!(Screen::of(&tracker).has_key_labeled(&Keys::CLEAR, legends::MSG_FROM_SUBGENRE_WHAT));
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(shown(&tracker, label), drawn);
    press(&mut tracker, &Keys::MORE);
    press(&mut tracker, &Keys::ENTER);
    go_up_to(&mut tracker, &drawn);
    press(&mut tracker, &ChoiceKeys::CHOOSE);
    assert_eq!(shown(&tracker, label), drawn);
}

#[test]
fn a_chosen_scale_is_the_one_the_apply_tab_names() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let label = labels::MSG_SCALE_LABEL;
    go_to(&mut tracker, &[label]);
    let seven_note_scales: Vec<String> = ScaleType::seven_note_types()
        .iter()
        .map(|scale| scale_label(&scale.file_name()))
        .collect();
    press(&mut tracker, &Keys::MORE);
    let chosen = shown(&tracker, label);
    assert!(seven_note_scales.contains(&chosen), "{chosen}");
    turn_to_tab(&mut tracker, keys::PAGEDOWN, labels::MSG_WIZARD_APPLY_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_KEY_LABEL]);
    let key = shown(&tracker, labels::MSG_WIZARD_KEY_LABEL);
    assert!(key.ends_with(&chosen), "{key}");
}

#[test]
fn the_form_tree_lists_the_song_its_sections_and_new_with_back_and_next_under_it() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_SONG_NODE]);
    let screen = Screen::of(&tracker);
    assert!(screen.shows(labels::MSG_WIZARD_SONG_HEADING));
    assert!(screen.shows(labels::MSG_WIZARD_ARC_LABEL));
    assert!(screen.shows(labels::MSG_WIZARD_CONTRAST_LABEL));
    assert!(screen.shows(labels::MSG_WIZARD_BACK) && screen.shows(labels::MSG_WIZARD_NEXT));
    go_to(&mut tracker, &[marks::MSG_NEW_ROW]);
    let first_verse = numbered(SectionKind::VERSE, 1);
    go_to(&mut tracker, &[&first_verse]);
    let screen = Screen::of(&tracker);
    assert!(screen.shows(&first_verse.to_uppercase()));
    assert!(screen.shows(labels::MSG_WIZARD_BARS_LABEL));
    assert!(screen.shows(&mark_of(Above::Arc)));
}

#[test]
fn the_arc_changes_the_energy_bars_of_the_form_tree() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let before = tree_text(&tracker);
    into_panel_at(
        &mut tracker,
        labels::MSG_WIZARD_SONG_NODE,
        labels::MSG_WIZARD_ARC_LABEL,
    );
    press(&mut tracker, &Keys::ENTER);
    let level = arc_name(llamatron_wizard::energy::Arc::Level);
    go_down_to(&mut tracker, level);
    press(&mut tracker, &ChoiceKeys::CHOOSE);
    assert_eq!(shown(&tracker, labels::MSG_WIZARD_ARC_LABEL), level);
    assert_ne!(tree_text(&tracker), before);
}

#[test]
fn a_sections_bars_change_its_scene_length_in_the_made_song() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    into_panel_at(
        &mut tracker,
        SectionKind::INTRO,
        labels::MSG_WIZARD_BARS_LABEL,
    );
    let bars: i64 = shown(&tracker, labels::MSG_WIZARD_BARS_LABEL)
        .parse()
        .unwrap();
    press(&mut tracker, &Keys::MORE);
    let longer = bars + 1;
    assert_eq!(
        shown(&tracker, labels::MSG_WIZARD_BARS_LABEL),
        longer.to_string()
    );
    assert!(tree_row(&tracker, SectionKind::INTRO).contains(&longer.to_string()));
    applied(&mut tracker);
    let grid = tracker.app.document.rendered().expect("the song plays");
    let first = grid.rows[0].length().expect("a length");
    assert_eq!(first, llamatron_math::Rational::whole(i128::from(longer)));
}

#[test]
fn who_plays_opens_under_a_section_and_a_toggle_is_the_persons_own_until_bksp() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let closed = named(
        labels::MSG_SECTION_LABEL,
        &[
            (fill::MARK, marks::MSG_SECTION_CLOSED_MARK.into()),
            (fill::NAME, labels::MSG_WIZARD_WHO_PLAYS_LABEL.into()),
        ],
    );
    into_panel_at(&mut tracker, SectionKind::INTRO, &closed);
    press(&mut tracker, &Keys::TOGGLE);
    let player = SUBGENRES[0].players[0].track;
    go_down_to(&mut tracker, player);
    let mark = mark_of(Above::Energy);
    assert!(shown(&tracker, player).ends_with(&mark));
    press(&mut tracker, &Keys::TOGGLE);
    assert!(!shown(&tracker, player).ends_with(&mark));
    press(&mut tracker, &Keys::CLEAR);
    assert!(shown(&tracker, player).ends_with(&mark));
}

#[test]
fn move_mode_carries_a_section_down_the_tree() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    go_to(&mut tracker, &[SectionKind::INTRO]);
    let order_before = tree_text(&tracker);
    press(&mut tracker, &Keys::MOVE);
    let carried = format!("{}intro{}", marks::MSG_MOVING_OPEN, marks::MSG_MOVING_CLOSE);
    assert!(Screen::of(&tracker).shows(&carried));
    assert!(Screen::of(&tracker).has_key(&Keys::DROP));
    press(&mut tracker, &Keys::CARRY);
    tracker.press(keys::DOWN);
    press(&mut tracker, &Keys::DROP);
    let order_after = tree_text(&tracker);
    assert_ne!(order_after, order_before);
    let intro_row = order_after
        .iter()
        .position(|row| row.contains(SectionKind::INTRO));
    assert_eq!(intro_row, Some(1));
    assert!(Screen::of(&tracker).cursor_on(SectionKind::INTRO));
}

#[test]
fn new_adds_a_section_c_copies_one_and_bksp_deletes_one_after_asking() {
    let sections = applied_sections(&mut wizard_on(labels::MSG_WIZARD_FORM_TAB));
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    go_to(&mut tracker, &[marks::MSG_NEW_ROW]);
    press(&mut tracker, &Keys::ENTER);
    let (first, second) = (1, 2);
    let second_ending = numbered(SectionKind::ENDING, second);
    let added = named(
        messages::MSG_WIZARD_SECTION_ADDED,
        &[(fill::NAME, second_ending.as_str().into())],
    );
    assert_eq!(Screen::of(&tracker).status(), added);
    go_to(&mut tracker, &[SectionKind::INTRO]);
    press(&mut tracker, &Keys::COPY);
    let first_intro = numbered(SectionKind::INTRO, first);
    let second_intro = numbered(SectionKind::INTRO, second);
    assert!(tree_row(&tracker, &second_intro).contains(&second_intro));
    press(&mut tracker, &Keys::DELETE);
    let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
    assert!(title.contains(&first_intro), "{title}");
    press(&mut tracker, &ConfirmKeys::ANSWER);
    let one_more = sections + 1;
    assert_eq!(applied_sections(&mut tracker), one_more);
}

#[test]
fn esc_goes_from_a_panel_to_its_tree_then_to_the_tabs_then_off_the_page() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    into_panel_at(
        &mut tracker,
        SectionKind::INTRO,
        labels::MSG_WIZARD_BARS_LABEL,
    );
    assert!(Screen::of(&tracker).has_key(&Keys::ESCAPE_TO_LIST));
    press(&mut tracker, &Keys::ESCAPE_TO_LIST);
    assert!(Screen::of(&tracker).cursor_on(SectionKind::INTRO));
    assert!(Screen::of(&tracker).has_key(&Keys::ESCAPE_TO_TABS));
    press(&mut tracker, &Keys::ESCAPE_TO_TABS);
    assert!(Screen::of(&tracker).has_key(&Keys::BACK));
    press(&mut tracker, &Keys::BACK);
    let page = tracker.top_page().map(|page| page.name());
    assert_ne!(page, Some("SongWizardPage"));
}

#[test]
fn the_drums_open_to_their_tracks_indented_under_them() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_BAND_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_DRUMS_NODE]);
    let kick = llamatron_strings::song_wizard::MSG_WIZARD_KICK_TRACK;
    assert!(tree_row(&tracker, kick).is_empty());
    press(&mut tracker, &Keys::TOGGLE);
    let open_mark = marks::MSG_TREE_OPEN_MARK.trim();
    let drums_mark_at = column_in(
        &tree_row(&tracker, labels::MSG_WIZARD_DRUMS_NODE),
        open_mark,
    );
    let kick_at = column_in(&tree_row(&tracker, kick), kick);
    assert!(
        drums_mark_at.is_some(),
        "{:?}",
        Screen::of(&tracker).lines()
    );
    assert!(
        kick_at > drums_mark_at,
        "{:?}",
        Screen::of(&tracker).lines()
    );
}

#[test]
fn turning_a_player_off_leaves_its_track_without_clips() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_BAND_TAB);
    let player = SUBGENRES[0].players[0].track;
    into_panel_at(
        &mut tracker,
        player,
        llamatron_strings::synths::MSG_PLAYS_LABEL,
    );
    press(&mut tracker, &Keys::TOGGLE);
    let song = applied(&mut tracker);
    let clips = song
        .scenes()
        .iter()
        .filter(|scene| scene.clip_slot(player).is_some())
        .count();
    assert_eq!(clips, 0);
}

#[test]
fn a_musician_setting_on_a_players_panel_reaches_the_made_songs_musician() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_BAND_TAB);
    let player = SUBGENRES[0].players[0].track;
    let activity = musician_label(ACTIVITY);
    into_panel_at(&mut tracker, player, activity);
    let mark = mark_of(Above::Type);
    let before = shown(&tracker, activity);
    press(&mut tracker, &Keys::MORE);
    let chosen = shown(&tracker, activity);
    assert_ne!(chosen, before);
    assert!(!chosen.ends_with(&mark));
    assert!(Screen::of(&tracker).has_key_labeled(&Keys::CLEAR, legends::MSG_FROM_TYPE_WHAT));
    let song = applied(&mut tracker);
    let musician = song
        .track(player)
        .and_then(|track| track.stored_value(TrackSetting::BUILT_IN))
        .and_then(|built_ins| built_ins.get(MUSICIAN))
        .expect("the player's Musician tab");
    let written = musician.get(ACTIVITY).map(|value| value.as_written());
    assert_eq!(written.as_deref(), Some(chosen.as_str()));
}

#[test]
fn another_take_on_the_main_idea_says_it_drew_another_take() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_MAIN_IDEA_NODE]);
    press(&mut tracker, &Keys::ENTER);
    go_down_to_button(&mut tracker, labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON);
    press(&mut tracker, &Keys::ENTER);
    assert_eq!(
        Screen::of(&tracker).status(),
        messages::MSG_WIZARD_ANOTHER_TAKE
    );
}

#[test]
fn apply_adds_one_song_as_one_undo_step_and_shows_it_on_arrange() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let songs_before = song_names(&tracker);
    let name = SUBGENRES[0].name;
    applied(&mut tracker);
    let mut songs_after = songs_before.clone();
    songs_after.push(name.to_string());
    assert_eq!(song_names(&tracker), songs_after);
    assert_eq!(tracker.app.document.current_song_name(), name);
    let screen = Screen::of(&tracker);
    assert!(screen.has_key(&ArrangeKeys::SCENE_SETTINGS));
    assert!(screen.shows(MSG_WIZARD_CHORDS_TRACK));
    let added = named(
        messages::MSG_WIZARD_SONG_ADDED,
        &[(fill::NAME, name.into())],
    );
    assert_eq!(screen.status(), added);
    press(&mut tracker, &PageKeys::UNDO);
    assert_eq!(song_names(&tracker), songs_before);
}

#[test]
fn n_asks_for_the_songs_name() {
    let mut tracker = Scenario::TWO_TRACKS.on_wizard();
    let name = SUBGENRES[0].name;
    press(&mut tracker, &Keys::RENAME);
    let title = named(
        messages::MSG_RENAME_SONG_PROMPT,
        &[(fill::NAME, name.into())],
    );
    assert_eq!(Screen::of(&tracker).dialog_title(), Some(title));
}

#[test]
fn a_line_plan_chosen_on_the_chorus_is_shown_as_chosen_and_bksp_gives_it_back() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_CHORUS_NODE]);
    go_right_to(&mut tracker, labels::MSG_WIZARD_WRITER_LABEL);
    go_down_to(&mut tracker, labels::MSG_WIZARD_LINE_PLAN_LABEL);
    let mark = mark_of(Above::Subgenre);
    let given = shown(&tracker, labels::MSG_WIZARD_LINE_PLAN_LABEL);
    assert!(given.ends_with(&mark), "{given}");
    press(&mut tracker, &Keys::MORE);
    let chosen = shown(&tracker, labels::MSG_WIZARD_LINE_PLAN_LABEL);
    assert!(!chosen.ends_with(&mark), "{chosen}");
    assert!(Screen::of(&tracker).has_key_labeled(&Keys::CLEAR, legends::MSG_FROM_SUBGENRE_WHAT));
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(shown(&tracker, labels::MSG_WIZARD_LINE_PLAN_LABEL), given);
}

#[test]
fn opening_the_chorus_shows_a_node_for_each_line_whose_panel_says_what_the_line_is() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_CHORUS_NODE]);
    press(&mut tracker, &Keys::ENTER);
    let line = 2;
    let second = named(labels::MSG_WIZARD_LINE_NODE, &[(fill::NUMBER, line.into())]);
    go_to(&mut tracker, &[second.as_str()]);
    let screen = Screen::of(&tracker);
    assert!(screen.shows(&second.to_uppercase()));
    let node_and_summary = 2;
    assert!(screen.lines_showing(&second) >= node_and_summary);
}

#[test]
fn the_pre_chorus_offers_another_take_on_its_panel_and_listen_and_listen_with_band_under_the_box() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_PRE_CHORUS_NODE]);
    press(&mut tracker, &Keys::ENTER);
    go_down_to_button(&mut tracker, labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON);
    go_down_to_button(&mut tracker, labels::MSG_LISTEN_LABEL);
    go_right_to_button(&mut tracker, labels::MSG_WIZARD_WITH_BAND_BUTTON);
}

#[test]
fn a_form_section_offers_listen_under_the_box_and_the_song_node_does_not() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_SONG_NODE]);
    assert!(!Screen::of(&tracker).shows(labels::MSG_WIZARD_WITH_BAND_BUTTON));
    let first_verse = numbered(SectionKind::VERSE, 1);
    go_to(&mut tracker, &[&first_verse]);
    assert!(Screen::of(&tracker).shows(labels::MSG_WIZARD_WITH_BAND_BUTTON));
}

#[test]
fn the_verse_and_pre_chorus_panels_offer_their_own_line_plans() {
    let plan = labels::MSG_WIZARD_LINE_PLAN_LABEL;
    let mut verse = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    go_to(&mut verse, &[labels::MSG_WIZARD_VERSE_NODE]);
    go_right_to_button(&mut verse, labels::MSG_WIZARD_EDIT_NOTES_BUTTON);
    go_up_to(&mut verse, plan);
    let mut pre_chorus = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    into_panel_at(&mut pre_chorus, labels::MSG_WIZARD_PRE_CHORUS_NODE, plan);
    let mark = mark_of(Above::Subgenre);
    for tracker in [verse, pre_chorus] {
        let given = shown(&tracker, plan);
        assert!(given.ends_with(&mark), "{given}");
    }
}

/// The pattern editor open on the pre-chorus's tune, from Edit Notes on the wizard's pre-chorus panel.
fn pre_chorus_notes_open() -> Tracker {
    let mut tracker = wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_PRE_CHORUS_NODE]);
    press(&mut tracker, &Keys::ENTER);
    go_down_to_button(&mut tracker, labels::MSG_WIZARD_EDIT_NOTES_BUTTON);
    press(&mut tracker, &Keys::ENTER);
    tracker
}

#[test]
fn the_set_cannot_be_saved_while_the_wizards_notes_are_open() {
    let mut tracker = pre_chorus_notes_open();
    press(&mut tracker, &PageKeys::SAVE);
    assert_eq!(Screen::of(&tracker).status(), messages::MSG_DRAFT_HELD);
}

/// The wizard on the pre-chorus's panel, its Edit Notes pressed, a degree typed on the pattern editor's first step,
/// and the editor closed.
fn pre_chorus_edited_by_hand() -> Tracker {
    let mut tracker = pre_chorus_notes_open();
    press(&mut tracker, &EditorKeys::TO_EDITOR);
    let degree = named_in(labels::MSG_ROW_LABELS, Row::DEGREE);
    go_down_to_line(&mut tracker, &degree);
    let typed = "7";
    tracker.press(typed);
    press_until_visible(
        &mut tracker,
        keys::ESCAPE,
        labels::MSG_WIZARD_COMPOSITION_TAB,
    );
    tracker
}

#[test]
fn edit_notes_keeps_a_changed_tune_as_written_by_hand_and_leaves_the_set_alone() {
    let songs_before = song_names(&wizard_on(labels::MSG_WIZARD_COMPOSITION_TAB));
    let tracker = pre_chorus_edited_by_hand();
    let what = labels::MSG_WIZARD_PRE_CHORUS_NODE.to_lowercase();
    let kept = named(
        messages::MSG_WIZARD_NOTES_KEPT,
        &[(fill::WHAT, what.as_str().into())],
    );
    let screen = Screen::of(&tracker);
    assert_eq!(screen.status(), kept);
    assert!(screen.shows(labels::MSG_WIZARD_WRITTEN_BY_HAND));
    assert_eq!(song_names(&tracker), songs_before);
}

#[test]
fn another_take_on_notes_written_by_hand_asks_before_rewriting_them() {
    let mut tracker = pre_chorus_edited_by_hand();
    go_down_to_button(&mut tracker, labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON);
    press(&mut tracker, &Keys::ENTER);
    let what = labels::MSG_WIZARD_PRE_CHORUS_NODE.to_lowercase();
    let question = named(
        messages::MSG_WIZARD_REWRITE_QUESTION,
        &[(fill::WHAT, what.as_str().into())],
    );
    assert_eq!(Screen::of(&tracker).dialog_title(), Some(question));
}

/// The first word of a row's shown value: the first cell's.
fn first_cell(tracker: &Tracker, label: &str) -> String {
    shown(tracker, label)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn a_verses_chord_stepped_plays_in_every_verse_until_bksp_gives_it_back() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let first_verse = numbered(SectionKind::VERSE, 1);
    into_panel_at(&mut tracker, &first_verse, labels::MSG_WIZARD_CHORDS_LABEL);
    let drawn = first_cell(&tracker, labels::MSG_WIZARD_CHORDS_LABEL);
    press(&mut tracker, &Keys::MORE);
    let chosen = first_cell(&tracker, labels::MSG_WIZARD_CHORDS_LABEL);
    assert_ne!(chosen, drawn);
    let screen = Screen::of(&tracker);
    assert!(screen.has_key_labeled(&Keys::CLEAR, legends::MSG_FROM_SUBGENRE_WHAT));
    press(&mut tracker, &Keys::ESCAPE_TO_LIST);
    let second = 2;
    let second_verse = numbered(SectionKind::VERSE, second);
    into_panel_at(&mut tracker, &second_verse, labels::MSG_WIZARD_CHORDS_LABEL);
    assert_eq!(
        first_cell(&tracker, labels::MSG_WIZARD_CHORDS_LABEL),
        chosen
    );
    press(&mut tracker, &Keys::CLEAR);
    assert_eq!(first_cell(&tracker, labels::MSG_WIZARD_CHORDS_LABEL), drawn);
}

#[test]
fn a_grid_chosen_on_the_drums_panel_steps_the_made_songs_drums_until_bksp_gives_it_back() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_BAND_TAB);
    go_to(&mut tracker, &[labels::MSG_WIZARD_DRUMS_NODE]);
    go_right_to(&mut tracker, labels::MSG_WIZARD_FILLS_LABEL);
    go_up_to(&mut tracker, labels::MSG_WIZARD_GRID_LABEL);
    let label = labels::MSG_WIZARD_GRID_LABEL;
    assert!(shown(&tracker, label).ends_with(&mark_of(Above::Subgenre)));
    let choices = GRIDS.len() + 1;
    for _ in 0..choices {
        if shown(&tracker, label) == labels::MSG_WIZARD_GRID_TRIPLETS {
            break;
        }
        press(&mut tracker, &Keys::MORE);
    }
    assert_eq!(shown(&tracker, label), labels::MSG_WIZARD_GRID_TRIPLETS);
    press(&mut tracker, &Keys::CLEAR);
    assert!(shown(&tracker, label).ends_with(&mark_of(Above::Subgenre)));
    while shown(&tracker, label) != labels::MSG_WIZARD_GRID_TRIPLETS {
        press(&mut tracker, &Keys::MORE);
    }
    let song = applied(&mut tracker);
    let kick = llamatron_strings::song_wizard::MSG_WIZARD_KICK_TRACK;
    let setlist = tracker.app.document.setlist();
    let step = song
        .scenes()
        .iter()
        .filter_map(|scene| scene.clip_slot(kick))
        .filter_map(|clip| setlist.pattern(&clip.first_pattern_name()))
        .find_map(|pattern| pattern.step_size());
    let triplet = llamatron_math::Rational::new(1, Grid::Triplets.steps_in_a_bar() as i128);
    assert_eq!(step, Some(triplet));
}

/// Whether any scene of a made song is in a key of its own, as the scenes from a last chorus that rises are.
fn changes_key(song: &Song) -> bool {
    song.scenes()
        .iter()
        .any(|scene| scene.scale_name().is_some())
}

#[test]
fn the_key_change_picked_on_the_song_panel_decides_whether_the_last_chorus_rises() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    into_panel_at(
        &mut tracker,
        labels::MSG_WIZARD_SONG_NODE,
        labels::MSG_WIZARD_KEY_CHANGE_LABEL,
    );
    let label = labels::MSG_WIZARD_KEY_CHANGE_LABEL;
    let given = shown(&tracker, label);
    let (other, rises) = if given.starts_with(labels::MSG_WIZARD_KEY_RISES) {
        (labels::MSG_WIZARD_KEY_KEPT, false)
    } else {
        (labels::MSG_WIZARD_KEY_RISES, true)
    };
    press(&mut tracker, &Keys::MORE);
    assert_eq!(shown(&tracker, label), other);
    let song = applied(&mut tracker);
    assert_eq!(changes_key(&song), rises);
}

#[test]
fn drums_picked_out_then_building_leave_the_first_verses_first_half_without_a_kick() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let first_verse = numbered(SectionKind::VERSE, 1);
    into_panel_at(
        &mut tracker,
        &first_verse,
        labels::MSG_WIZARD_SECTION_DRUMS_LABEL,
    );
    let label = labels::MSG_WIZARD_SECTION_DRUMS_LABEL;
    let target = labels::MSG_WIZARD_DRUMS_DROP_THEN_BUILD;
    let choices = DRUM_SHAPES.len() + 1;
    for _ in 0..choices {
        if shown(&tracker, label) == target {
            break;
        }
        press(&mut tracker, &Keys::MORE);
    }
    assert_eq!(shown(&tracker, label), target);
    let song = applied(&mut tracker);
    let kick = llamatron_strings::song_wizard::MSG_WIZARD_KICK_TRACK;
    let setlist = tracker.app.document.setlist();
    let scene_name = named(
        llamatron_strings::song_wizard::MSG_WIZARD_SCENE,
        &[
            (fill::PART, SectionKind::VERSE.into()),
            (fill::NUMBER, 1.into()),
        ],
    );
    let verse = song
        .scenes()
        .iter()
        .find(|scene| scene.name().as_deref() == Some(scene_name.as_str()))
        .expect("the first verse's scene");
    let clip = verse
        .clip_slot(kick)
        .expect("the kick plays in the first verse");
    let pattern = setlist
        .pattern(&clip.first_pattern_name())
        .expect("the kick's pattern");
    let steps = pattern.step_count() as usize;
    let half = steps / 2;
    assert!((0..half).all(|step| !pattern.has_sound(step)));
    assert!((half..steps).any(|step| pattern.has_sound(step)));
}

/// Whether a made song's scene is a chorus, by the name the wizard gives it.
fn is_a_chorus(scene: &&Scene) -> bool {
    let name = scene.name().unwrap_or_default();
    name.starts_with(SectionKind::CHORUS)
}

/// The lead's pattern in a made song's last chorus.
fn last_chorus_lead(tracker: &Tracker, song: &Song) -> Option<Pattern> {
    let lead = llamatron_strings::song_wizard::MSG_WIZARD_LEAD_TRACK;
    let last = song.scenes().iter().rfind(is_a_chorus)?;
    let clip = last.clip_slot(lead)?;
    let setlist = tracker.app.document.setlist();
    setlist.pattern(&clip.first_pattern_name()).cloned()
}

#[test]
fn the_lead_picked_to_play_its_own_part_in_the_last_chorus_stops_doubling_the_tune() {
    let mut doubling = wizard_on(labels::MSG_WIZARD_BAND_TAB);
    let song = applied(&mut doubling);
    let doubled = last_chorus_lead(&doubling, &song);
    let mut own_part = wizard_on(labels::MSG_WIZARD_BAND_TAB);
    let lead = llamatron_strings::song_wizard::MSG_WIZARD_LEAD_TRACK;
    go_to(&mut own_part, &[lead]);
    let label = labels::MSG_WIZARD_LAST_CHORUS_LABEL;
    go_right_to(&mut own_part, labels::MSG_WIZARD_TYPE_LABEL);
    go_down_to(&mut own_part, label);
    let target = labels::MSG_WIZARD_DOUBLE_OFF;
    let choices = LEAD_DOUBLES.len() + 1;
    for _ in 0..choices {
        if shown(&own_part, label) == target {
            break;
        }
        press(&mut own_part, &Keys::MORE);
    }
    assert_eq!(shown(&own_part, label), target);
    let song = applied(&mut own_part);
    assert_ne!(last_chorus_lead(&own_part, &song), doubled);
}

/// The number of a song's second verse, the first that returns.
const SECOND_VERSE: i64 = 2;

/// The tune's pattern in a made song's second verse.
fn second_verse_tune(tracker: &Tracker, song: &Song) -> Option<Pattern> {
    let tune = llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;
    let scene_name = named(
        llamatron_strings::song_wizard::MSG_WIZARD_SCENE,
        &[
            (fill::PART, SectionKind::VERSE.into()),
            (fill::NUMBER, SECOND_VERSE.into()),
        ],
    );
    let verse = song
        .scenes()
        .iter()
        .find(|scene| scene.name().as_deref() == Some(scene_name.as_str()))?;
    let clip = verse.clip_slot(tune)?;
    let setlist = tracker.app.document.setlist();
    setlist.pattern(&clip.first_pattern_name()).cloned()
}

#[test]
fn a_change_picked_for_the_second_verse_changes_its_tune_until_bksp_gives_it_back() {
    let mut drawn = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let song = applied(&mut drawn);
    let as_drawn = second_verse_tune(&drawn, &song);
    assert!(as_drawn.is_some(), "the second verse has a tune");
    let mut picked = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let second_verse = numbered(SectionKind::VERSE, SECOND_VERSE);
    into_panel_at(&mut picked, &second_verse, labels::MSG_WIZARD_CHANGE_LABEL);
    let label = labels::MSG_WIZARD_CHANGE_LABEL;
    let given = shown(&picked, label);
    press(&mut picked, &Keys::MORE);
    assert_ne!(shown(&picked, label), given);
    go_down_to(&mut picked, labels::MSG_WIZARD_SECOND_CHANGE_LABEL);
    let second = labels::MSG_WIZARD_SECOND_CHANGE_LABEL;
    let none_and_the_marked_draw = 2;
    let choices = PICKED_CHANGES.len() + none_and_the_marked_draw;
    for _ in 0..choices {
        if shown(&picked, second).starts_with(labels::MSG_WIZARD_CHANGE_NONE) {
            break;
        }
        press(&mut picked, &Keys::MORE);
    }
    assert!(shown(&picked, second).starts_with(labels::MSG_WIZARD_CHANGE_NONE));
    go_up_to(&mut picked, label);
    press(&mut picked, &Keys::CLEAR);
    assert_eq!(shown(&picked, label), given);
    press(&mut picked, &Keys::MORE);
    let song = applied(&mut picked);
    assert_ne!(second_verse_tune(&picked, &song), as_drawn);
}

/// The steps of a pattern's last bar that sound, counted from the bar's start.
fn struck_in_last_bar(pattern: &Pattern) -> Vec<usize> {
    let whole = llamatron_math::Rational::whole(1);
    let step = pattern.step_size().unwrap_or(whole);
    let steps_in_a_bar = (whole / step).floor() as usize;
    let steps = pattern.step_count() as usize;
    let last_bar = steps.saturating_sub(steps_in_a_bar);
    (last_bar..steps)
        .filter(|step| pattern.has_sound(*step))
        .map(|step| step - last_bar)
        .collect()
}

#[test]
fn a_chorus_entered_on_a_stop_leaves_the_kick_alone_on_the_last_bars_first_beat_before_it() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let first_chorus = numbered(SectionKind::CHORUS, 1);
    into_panel_at(
        &mut tracker,
        &first_chorus,
        labels::MSG_WIZARD_ENTERS_WITH_LABEL,
    );
    let label = labels::MSG_WIZARD_ENTERS_WITH_LABEL;
    let target = labels::MSG_WIZARD_ENTRY_STOP;
    let choices = ENTRIES.len() + 1;
    for _ in 0..choices {
        if shown(&tracker, label) == target {
            break;
        }
        press(&mut tracker, &Keys::MORE);
    }
    assert_eq!(shown(&tracker, label), target);
    let song = applied(&mut tracker);
    let scene_name = named(
        llamatron_strings::song_wizard::MSG_WIZARD_SCENE,
        &[
            (fill::PART, SectionKind::CHORUS.into()),
            (fill::NUMBER, 1.into()),
        ],
    );
    let chorus = song
        .scenes()
        .iter()
        .position(|scene| scene.name().as_deref() == Some(scene_name.as_str()))
        .expect("the first chorus's scene");
    let before = &song.scenes()[chorus - 1];
    let kick = llamatron_strings::song_wizard::MSG_WIZARD_KICK_TRACK;
    let clip = before
        .clip_slot(kick)
        .expect("the kick plays before the first chorus");
    let setlist = tracker.app.document.setlist();
    let pattern = setlist
        .pattern(&clip.first_pattern_name())
        .expect("the kick's pattern");
    assert_eq!(struck_in_last_bar(pattern), vec![0]);
}

#[test]
fn a_section_picked_to_fade_out_ramps_its_scene_to_quiet_over_its_bars() {
    let mut tracker = wizard_on(labels::MSG_WIZARD_FORM_TAB);
    let first_verse = numbered(SectionKind::VERSE, 1);
    into_panel_at(&mut tracker, &first_verse, labels::MSG_WIZARD_FADES_LABEL);
    let label = labels::MSG_WIZARD_FADES_LABEL;
    assert_eq!(shown(&tracker, label), labels::MSG_WIZARD_FADE_NONE);
    while shown(&tracker, label) != labels::MSG_WIZARD_FADE_OUT {
        press(&mut tracker, &Keys::MORE);
    }
    let song = applied(&mut tracker);
    let scene_name = named(
        llamatron_strings::song_wizard::MSG_WIZARD_SCENE,
        &[
            (fill::PART, SectionKind::VERSE.into()),
            (fill::NUMBER, 1.into()),
        ],
    );
    let verse = song
        .scenes()
        .iter()
        .find(|scene| scene.name().as_deref() == Some(scene_name.as_str()))
        .expect("the first verse's scene");
    let start = verse
        .stored_value(VelocitySetting::OUT_START)
        .and_then(Data::as_i64);
    let end = verse
        .stored_value(VelocitySetting::OUT_END)
        .and_then(Data::as_i64);
    assert!(start > end, "{start:?} falls to {end:?}");
    let other = song
        .scenes()
        .iter()
        .find(|scene| scene.name().as_deref() != Some(scene_name.as_str()))
        .expect("another scene");
    assert_eq!(other.stored_value(VelocitySetting::OUT_START), None);
}
