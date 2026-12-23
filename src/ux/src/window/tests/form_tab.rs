// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Form tab as a person uses it: the song and its sections listed, a section added, copied, moved and
//! deleted by keys and by the pointer, each one step of undo, its players switched off and on, the song's type changed,
//! and a section listened to before the song is in the set.

use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::scene;
use llamatron_model::objects::song::constants::genres::BRITISH_INVASION;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::song_wizard::{MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_LEAD_TRACK};
use llamatron_strings::text::fill;
use llamatron_strings::text::marks::MSG_CHOSEN_ROW_MARK;
use llamatron_strings::text::messages::MSG_STOPPED;
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;
use llamatron_strings::{errors, labels, messages, named};

use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::looks::measures::GAUGE_SEGMENTS;
use crate::testing::constants::{ADD_KEY, COPY_ITEM_KEY, MOVE_KEY, REDO_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::tests::song_wizard::{
    apply, open_picker, set_of_songs, show_tab, value, wizard_at, STEP_UP,
};

/// The seed of the songs these tests make, that of a set's first song.
const SEED: i64 = 1;
/// The key that listens to what a page shows, and stops it.
const LISTEN_KEY: Key = Key::Character('l');
/// Sections every song the tests make has, by their names in the list, the later one a second of its kind.
const VERSE: &str = "verse 1";
const NEXT_VERSE: &str = "verse 2";
const CHORUS: &str = "chorus 1";

/// The song wizard open at the first song's seed, its Form tab shown.
fn form_tab() -> UiDescriptionReader {
    let mut reader = wizard_at(SEED, &set_of_songs(1));
    show_tab(&mut reader, labels::MSG_WIZARD_FORM_TAB);
    reader
}

/// The names of the sections the tab lists, under the song.
fn sections(reader: &UiDescriptionReader) -> Vec<String> {
    let items = reader.tab_items();
    let (song, sections) = items.split_first().expect("the list starts with the song");
    assert_eq!(song, labels::MSG_WIZARD_SONG_NODE);
    sections.to_vec()
}

/// What the list shows of each section: its name and what is beside it, without the mark of the one chosen.
fn listed(reader: &UiDescriptionReader) -> Vec<(String, String)> {
    let text = |name: String| {
        let shown = value(reader, &name);
        let beside = shown.trim_end().trim_end_matches(MSG_CHOSEN_ROW_MARK).trim_end().to_string();
        (name, beside)
    };
    sections(reader).into_iter().map(text).collect()
}

/// The segments of the gauge a field shows that are lit.
fn lit_segments(reader: &UiDescriptionReader, name: &str) -> Range<u32> {
    match reader.field(name).map(|field| &field.control) {
        Some(UiFieldControl::Gauge { lit_from, lit_to, .. }) => *lit_from..*lit_to,
        control => panic!("{name} shows no gauge: {control:?}"),
    }
}

fn told(text: &str, name: &str) -> String {
    named(text, &[(fill::NAME, name.into())])
}

fn status(reader: &UiDescriptionReader) -> String {
    reader.status().map(|status| status.text.clone()).unwrap_or_default()
}

/// The name of the item the cursor is on.
fn under_cursor(reader: &UiDescriptionReader) -> Option<String> {
    let Some(Focus::Field(id @ FieldId::Item(_))) = reader.cursor() else { return None };
    Some(reader.details()?.field(&id)?.label.clone())
}

/// A press of Undo and one of Redo: the list goes back to what it was and on to what the edit made of it, the status
/// naming the section by its name as each leaves it.
fn assert_one_step(
    reader: &mut UiDescriptionReader,
    before: &[(String, String)],
    (undone, redone): (&str, &str),
) {
    let after = listed(reader);
    let said = |text: &str, section: &str| {
        let what = told(messages::MSG_WIZARD_SECTION_WHAT, section);
        named(text, &[(fill::WHAT, what.as_str().into())])
    };
    reader.press(UNDO_KEY);
    assert_eq!(listed(reader), before, "one undo takes the edit back");
    assert_eq!(status(reader), said(messages::MSG_UNDONE, undone));
    reader.press(REDO_KEY);
    assert_eq!(listed(reader), after, "one redo makes it again");
    assert_eq!(status(reader), said(messages::MSG_RESTORED, redone));
}

/// The list names the song, then every section in the order it plays, each with its bars and its Energy, and ends in the
/// row that adds one; a section chosen shows its choices beside the list, its players among them.
#[test]
fn the_form_tab_lists_the_song_and_its_sections_with_their_bars_and_energy() {
    let mut reader = form_tab();
    let listed = listed(&reader);
    assert!(listed.iter().any(|(name, _)| name == NEXT_VERSE), "{listed:?}");
    for (name, beside) in &listed {
        let bars = beside.split_whitespace().next().unwrap_or_default();
        assert!(bars.parse::<u32>().is_ok_and(|bars| bars > 0), "{name} shows its bars: {beside}");
    }
    assert!(reader.field(MSG_WINDOW_ADD_ROW).is_some(), "the list ends in the row that adds");
    assert!(reader.field(labels::MSG_WIZARD_SONG_TYPE_LABEL).is_some(), "the song's own choices");
    assert!(reader.click_tab_item(VERSE));
    let listed_energy = lit_segments(&reader, VERSE);
    assert!(!listed_energy.is_empty() && listed_energy.end < GAUGE_SEGMENTS);
    assert_eq!(listed_energy, lit_segments(&reader, labels::MSG_WIZARD_ENERGY_LABEL));
    assert!(reader.field(labels::MSG_WIZARD_SONG_TYPE_LABEL).is_none());
    for label in [labels::MSG_WIZARD_ENERGY_LABEL, MSG_WIZARD_LEAD_TRACK] {
        assert!(reader.field(label).is_some(), "{VERSE}'s panel shows {label}");
    }
}

/// By keys: ENTER on "+ Add" adds a section after the last, and Ctrl+C copies the one under the cursor after itself; each
/// is one step that one undo takes back and one redo makes again.
#[test]
fn a_section_added_and_one_copied_by_keys_are_undone_and_redone_a_step_at_a_time() {
    let mut reader = form_tab();
    let before = listed(&reader);
    assert!(reader.move_to(MSG_WINDOW_ADD_ROW));
    reader.press(Key::Enter);
    assert_eq!(sections(&reader).len(), before.len() + 1);
    let added = under_cursor(&reader).expect("the cursor is on the section added");
    assert_eq!(sections(&reader).last(), Some(&added));
    assert_eq!(status(&reader), told(messages::MSG_WIZARD_SECTION_ADDED, &added));
    assert_one_step(&mut reader, &before, (&added, &added));

    let before = listed(&reader);
    assert!(reader.click_tab_item(VERSE));
    reader.press(COPY_ITEM_KEY);
    assert_eq!(status(&reader), told(messages::MSG_WIZARD_SECTION_COPIED, VERSE));
    assert_eq!(under_cursor(&reader).as_deref(), Some(NEXT_VERSE), "the copy is after it");
    assert_eq!(sections(&reader).len(), before.len() + 1);
    assert_one_step(&mut reader, &before, (NEXT_VERSE, NEXT_VERSE));
    assert_eq!(under_cursor(&reader).as_deref(), Some(NEXT_VERSE), "and Redo's cursor on it");
}

/// By keys: M on the last section, then Up to the verse's place, then ENTER moves it there, as one step that one undo
/// takes back and one redo makes again.
#[test]
fn a_section_moved_by_keys_is_undone_and_redone_in_one_step() {
    let mut reader = form_tab();
    let before = listed(&reader);
    let at = sections(&reader).iter().position(|name| name == VERSE).expect("a verse");
    let last = sections(&reader).len() - 1;
    assert!(reader.click_tab_item(&sections(&reader)[last].clone()));
    let (left_as, moved) =
        (sections(&reader)[last].clone(), value(&reader, &sections(&reader)[last]));
    reader.press(MOVE_KEY);
    for _ in at..last {
        reader.press(Key::Up);
    }
    assert_eq!(value(&reader, &sections(&reader)[at]), moved, "the list shows it where it is");
    reader.press(Key::Enter);
    assert_ne!(listed(&reader), before);
    let named_now = under_cursor(&reader).expect("the cursor is on the section moved");
    assert_eq!(sections(&reader)[at], named_now);
    assert_one_step(&mut reader, &before, (&left_as, &named_now));
}

/// By keys: Bksp asks before a section is deleted, ESC leaves it, and YES deletes it, as one step that one undo takes
/// back and one redo makes again.
#[test]
fn a_section_deleted_by_keys_after_the_question_is_undone_and_redone_in_one_step() {
    let mut reader = form_tab();
    let before = listed(&reader);
    assert!(reader.click_tab_item(VERSE));
    reader.press(Key::Backspace);
    let what = told(messages::MSG_WIZARD_SECTION_WHAT, VERSE);
    let question = named(messages::MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
    assert_eq!(reader.subwindow_title(), Some(question.as_str()));
    reader.press(Key::Escape);
    assert_eq!(listed(&reader), before, "nothing goes before YES");
    reader.press(Key::Backspace);
    reader.press(Key::Enter);
    assert_eq!(status(&reader), told(messages::MSG_WIZARD_SECTION_DELETED, VERSE));
    assert_eq!(sections(&reader).len(), before.len() - 1);
    assert_one_step(&mut reader, &before, (VERSE, VERSE));
}

/// By the pointer: a click on "+ Add" adds a section, the page's Copy and Delete copy and delete the one chosen, and one
/// dragged onto another takes its place; each is one step of undo.
#[test]
fn a_section_added_copied_dragged_and_deleted_by_the_pointer_is_one_step_each() {
    let mut reader = form_tab();
    let first = listed(&reader);
    assert!(reader.click(MSG_WINDOW_ADD_ROW, UiClickCount::Single));
    assert_eq!(sections(&reader).len(), first.len() + 1);
    let added = under_cursor(&reader).expect("the cursor is on the section added");
    assert_one_step(&mut reader, &first, (&added, &added));

    assert!(reader.click_tab_item(VERSE));
    let before = listed(&reader);
    reader.click_button(KeyRegion::PageButtons, Command::Copy);
    assert_eq!(sections(&reader).len(), before.len() + 1);
    assert_one_step(&mut reader, &before, (NEXT_VERSE, NEXT_VERSE));

    let before = listed(&reader);
    let names = sections(&reader);
    let last = names.last().cloned().expect("a last section");
    let onto = reader.field(VERSE).and_then(|field| field.id().cloned()).map(Focus::Field);
    let onto = onto.expect("the list shows the verse");
    assert!(reader.drag_onto(&last, &onto));
    assert_ne!(listed(&reader), before, "{last} takes the place of {VERSE}");
    reader.press(UNDO_KEY);
    assert_eq!(listed(&reader), before);

    assert!(reader.click_tab_item(VERSE));
    reader.click_button(KeyRegion::PageButtons, Command::Delete);
    assert!(reader.subwindow_title().is_some(), "Delete asks first");
    reader.press(Key::Enter);
    assert_one_step(&mut reader, &before, (NEXT_VERSE, NEXT_VERSE));
}

/// The song's only section cannot be deleted: Bksp says why, and the section stays.
#[test]
fn the_only_section_of_a_song_is_not_deleted() {
    let mut reader = form_tab();
    while sections(&reader).len() > 1 {
        let name = sections(&reader)[0].clone();
        assert!(reader.click_tab_item(&name));
        reader.press(Key::Backspace);
        reader.press(Key::Enter);
    }
    let only = sections(&reader);
    assert!(reader.click_tab_item(&only[0]));
    reader.press(Key::Backspace);
    assert_eq!(reader.subwindow_title(), Some(errors::ERR_CANT_DELETE_TITLE));
    reader.press(Key::Enter);
    assert_eq!(sections(&reader), only);
}

/// Neither the song's own row nor the row that adds is copied, moved or deleted: the page shows no such button there.
#[test]
fn the_songs_own_row_is_not_copied_or_deleted() {
    let mut reader = form_tab();
    let before = listed(&reader);
    assert!(reader.click_tab_item(labels::MSG_WIZARD_SONG_NODE));
    let titles: Vec<String> =
        reader.buttons(KeyRegion::PageButtons).iter().map(|button| button.title.clone()).collect();
    assert_eq!(titles, Vec::<String>::new());
    for key in [Key::Backspace, COPY_ITEM_KEY, MOVE_KEY] {
        reader.press(key);
        assert_eq!((listed(&reader), reader.subwindow_title()), (before.clone(), None));
    }
}

/// Ctrl+N adds a section wherever the cursor is on the tab.
#[test]
fn ctrl_n_adds_a_section_from_anywhere_on_the_tab() {
    let mut reader = form_tab();
    let before = sections(&reader).len();
    assert!(reader.click_tab_item(VERSE));
    assert!(reader.move_to(labels::MSG_WIZARD_ENERGY_LABEL));
    reader.press(ADD_KEY);
    assert_eq!(sections(&reader).len(), before + 1);
}

/// A player switched off for one section on its panel is out of that section alone, and one undo brings the player back;
/// the next section's switch never moves, and the song applied leaves the player's cell empty in that scene only.
#[test]
fn a_player_switched_off_for_one_section_is_out_of_that_section_alone_until_it_is_undone() {
    let mut reader = form_tab();
    let player = MSG_WIZARD_LEAD_TRACK;
    let is_in = |reader: &mut UiDescriptionReader, section: &str| {
        assert!(reader.click_tab_item(section));
        reader.is_on(player).expect("the section's switch for the player")
    };
    let sections = sections(&reader);
    let shown: Vec<bool> = sections.iter().map(|name| is_in(&mut reader, name)).collect();
    let at = shown.iter().position(|is_on| *is_on).expect("the lead plays");
    assert!(reader.click_tab_item(&sections[at]));
    for _ in [labels::MSG_KIND_LABEL, labels::MSG_WIZARD_PLAYERS_HEADING] {
        reader.press(Key::Right);
    }
    assert!(reader.move_to(player));
    reader.press(Key::Space);
    let now: Vec<bool> = sections.iter().map(|name| is_in(&mut reader, name)).collect();
    let changed: Vec<usize> = (0..sections.len()).filter(|at| now[*at] != shown[*at]).collect();
    assert_eq!(changed, [at], "only {} changes: {shown:?} {now:?}", sections[at]);
    reader.press(UNDO_KEY);
    let back: Vec<bool> = sections.iter().map(|name| is_in(&mut reader, name)).collect();
    assert_eq!(back, shown);
}

/// The rows of the song's panel, each by its label and the line it is on, and the lines the tab takes, under which its
/// buttons are.
fn song_panel(reader: &UiDescriptionReader) -> (Vec<(String, u32)>, Option<u32>) {
    let groups = reader.details().into_iter().flat_map(|page| &page.groups);
    let mut columns = groups.flat_map(|group| &group.columns);
    let heading = Some(labels::MSG_WIZARD_SONG_HEADING);
    let panel = columns.find(|column| column.heading.as_deref() == heading).expect("its panel");
    let place =
        |(row, field): (usize, &UiFieldDescription)| (field.label.clone(), panel.line_of(row));
    let rows = panel.fields.iter().enumerate().map(place).collect();
    (rows, reader.details().map(|page| page.tab_box.rows))
}

/// The type of song is chosen on the song's own panel: another type changes the sections, no row of the panel and no
/// button moves, and one undo brings the type back.
#[test]
fn another_song_type_moves_no_row_and_no_button_and_undo_brings_it_back() {
    let mut reader = wizard_at(SEED, &set_of_songs(1));
    open_picker(&mut reader, labels::MSG_SUBGENRE_LABEL);
    assert!(reader.click_subwindow_row(BRITISH_INVASION));
    show_tab(&mut reader, labels::MSG_WIZARD_FORM_TAB);
    let label = labels::MSG_WIZARD_SONG_TYPE_LABEL;
    let with_chorus = labels::MSG_WIZARD_SONG_TYPE_VERSE_AND_CHORUS;
    let with_refrain = labels::MSG_WIZARD_SONG_TYPE_VERSE_AND_REFRAIN;
    if value(&reader, label) != with_chorus {
        open_picker(&mut reader, label);
        assert!(reader.click_subwindow_row(with_chorus));
    }
    let before = (song_panel(&reader), sections(&reader));
    let offered = open_picker(&mut reader, label);
    let refrain = offered.iter().find(|row| row.starts_with(with_refrain)).expect("the other");
    assert!(reader.click_subwindow_row(refrain));
    assert_eq!(song_panel(&reader), before.0);
    assert_ne!(sections(&reader), before.1, "a song of verses with a refrain has no chorus");
    reader.press(UNDO_KEY);
    assert_eq!(value(&reader, label), with_chorus);
    assert_eq!((song_panel(&reader), sections(&reader)), before);
}

/// The song's panel shows its choices in four groups, each under its heading, which the cursor passes over.
#[test]
fn the_songs_choices_are_in_four_groups_under_headings() {
    let reader = form_tab();
    let heading = |label: &str| reader.field(label).and_then(|row| row.heading_above.clone());
    let firsts = [
        (labels::MSG_WIZARD_SONG_TYPE_LABEL, "Song structure"),
        (labels::MSG_WIZARD_ENERGY_CURVE_LABEL, "Energy"),
        (labels::MSG_WIZARD_REGISTER_LABEL, "Verse against chorus"),
        (labels::MSG_WIZARD_ENTRY_ORDER_LABEL, "Arrangement"),
    ];
    for (label, over) in firsts {
        assert_eq!(heading(label).as_deref(), Some(over), "over {label}");
    }
    let rest = [
        labels::MSG_WIZARD_CONTRAST_LABEL,
        labels::MSG_WIZARD_NOTE_DENSITY_LABEL,
        labels::MSG_WIZARD_SUSTAINED_NOTES_LABEL,
        labels::MSG_WIZARD_INSTRUMENTATION_LABEL,
        labels::MSG_WIZARD_KEY_CHANGE_LABEL,
    ];
    for label in rest {
        assert!(reader.field(label).is_some(), "{label} shows");
        assert_eq!(heading(label), None, "{label} is in the group before it");
    }
}

/// L on a section of a song not yet in the set loops it as it would be made, the button lit; L again stops it, and so
/// does closing the wizard. The set stays as it was.
#[test]
fn l_on_a_section_loops_it_before_the_song_is_in_the_set() {
    let mut reader = form_tab();
    let before = reader.window().session.document.setlist().clone();
    reader.press(LISTEN_KEY);
    assert!(!reader.window().is_playing(), "the song's own row is no section to listen to");
    assert!(reader.click_tab_item(VERSE));
    reader.press(LISTEN_KEY);
    assert!(reader.window().is_playing(), "{}", status(&reader));
    let looping = named(messages::MSG_LOOPING, &[(fill::WHAT, VERSE.into())]);
    assert_eq!(status(&reader), looping);
    reader.press(LISTEN_KEY);
    assert!(!reader.window().is_playing(), "L stops what it started");
    assert_eq!(status(&reader), MSG_STOPPED);
    reader.send(choose(Command::Listen));
    assert!(reader.window().is_playing());
    reader.press(Key::Escape);
    reader.tick();
    assert!(!reader.window().is_playing(), "the song made goes with its page");
    assert_eq!(*reader.window().session.document.setlist(), before);
}

/// The song applied has a scene for each section listed, in the list's order.
#[test]
fn the_song_applied_plays_the_sections_in_the_order_listed() {
    let mut reader = form_tab();
    assert!(reader.click_tab_item(VERSE));
    reader.press(COPY_ITEM_KEY);
    reader.press(STEP_UP);
    let listed = sections(&reader);
    apply(&mut reader);
    let song = reader.window().session.document.song();
    let scenes: Vec<String> = song.scenes().iter().map(|scene| scene.get(&scene::NAME)).collect();
    assert_eq!(scenes, listed);
}

/// The degrees of the chords the applied song plays in a section, a bar each, as its CHORDS track has them.
fn degrees_in(reader: &UiDescriptionReader, section: &str) -> Vec<Data> {
    let document = &reader.window().session.document;
    let song = document.song();
    let plays_chords = |id: &TrackId| song.track_name(*id) == MSG_WIZARD_CHORDS_TRACK;
    let chords = song.track_ids().into_iter().find(plays_chords);
    let scene = song.scenes().iter().find(|scene| scene.get(&scene::NAME) == section);
    let clip = scene.and_then(|scene| scene.clip_slot(chords?)).expect("the section has chords");
    let pattern = document.setlist().pattern(&clip.first_pattern_name()).expect("its pattern");
    pattern.row(PatternRowWords::DEGREE).expect("a chord a bar").to_vec()
}

/// The type of song of one progression, chosen on the song's panel, makes the chorus over the verse's chords, but for the
/// verse's last, which leads into its chorus.
#[test]
fn a_song_type_of_one_progression_gives_the_chorus_the_verses_chords() {
    let mut reader = form_tab();
    let label = labels::MSG_WIZARD_SONG_TYPE_LABEL;
    if value(&reader, label) != labels::MSG_WIZARD_SONG_TYPE_ONE_PROGRESSION {
        open_picker(&mut reader, label);
        assert!(reader.click_subwindow_row(labels::MSG_WIZARD_SONG_TYPE_ONE_PROGRESSION));
    }
    apply(&mut reader);
    let (verse, chorus) = (degrees_in(&reader, VERSE), degrees_in(&reader, CHORUS));
    let common = verse.len().min(chorus.len()) - 1;
    assert!(common > 0);
    assert_eq!(verse[..common], chorus[..common]);
}
