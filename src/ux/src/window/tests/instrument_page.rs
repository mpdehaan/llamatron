// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the parts of a track's Instrument page show and do: a kit's drum's Name, typed and given back; the Mod Matrix's
//! table; Reset part putting back the part under the cursor after asking; Preview pattern opening the instrument's own
//! preview pattern, or Preview words asking those a Speech instrument is tried with.

use std::time::Duration;

use llamatron_midi::drums::GmDrum;
use llamatron_midi::NOTE_ON;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::previews::preview_key;
use llamatron_model::pages::matrix_table::matrix_columns;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::errors::ERR_FLUIDSYNTH_LIMIT_TITLE;
use llamatron_strings::labels::{
    PageName, MSG_FLUIDSYNTH_ENGINE, MSG_NAME_LABEL, MSG_OFF_ENGINE, MSG_OTHER_TRACK_ENGINE,
};
use llamatron_strings::messages::MSG_RESET_QUESTION;
use llamatron_strings::synths::{
    MSG_FILTER_TAB, MSG_MATRIX_TAB, MSG_MIDI_CC_CHOICE, MSG_OSCILLATORS_TAB, MSG_OUTPUT_TAB,
    MSG_PREVIEW_WORDS, MSG_PREVIEW_WORDS_LABEL,
};
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{fill, named};

use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldTable};
use crate::testing::constants::{
    CHOSEN_VOICE, ENGINE_FIELD, KIT_TRACK, MATRIX_LANE, MATRIX_TRACK, RENAMED_VOICE, TEST_TRACK,
};
use crate::testing::{headed_fields, test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::{on_speech, type_preview_words, TYPED_WORDS};
use crate::window::tests::choose;
use crate::window::tests::context_bar::on_clips_instrument;
use crate::window::tests::fluidsynth_full::UiFluidsynthFull;

/// The keys of Undo and of Reset part.
const UNDO_KEY: Key = Key::Control('z');
pub(super) const RESET_PART_KEY: Key = Key::Character('r');
/// The keys of Preview pattern, or Preview words in its place, and of Listen.
const PREVIEW_PATTERN_KEY: Key = Key::Character('p');
const LISTEN_KEY: Key = Key::Character('l');
const KEYSWITCH_MAP_KEY: Key = Key::Character('k');
/// The clock's steps while a kit is listened to, enough for a bar of its preview pattern, and how far apart they are.
const HEARD_STEPS: usize = 30;
const HEARD_STEP: Duration = Duration::from_millis(100);

/// The name of the drum the tests choose, as the kit's tile shows it: the tiles start with the kit's drums, in the kit's
/// order.
fn drum_name(reader: &UiDescriptionReader) -> String {
    let tiles = reader.details().map(|page| page.tabs.labels.clone()).unwrap_or_default();
    tiles[CHOSEN_VOICE - 1].tile.as_ref().and_then(|tile| tile.label.clone()).unwrap_or_default()
}

/// A kit's Instrument page with the drum the tests choose chosen by a click, and the drum's name.
fn on_drum() -> (UiDescriptionReader, String) {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(KIT_TRACK), "the track's Instrument page opens");
    let name = drum_name(&reader);
    assert!(reader.click(&name, UiClickCount::Single));
    assert_eq!(reader.chosen_tab(), Some(name.as_str()));
    (reader, name)
}

/// The drums, by their numbers, that L sends once it is pressed, on a clock moved on by hand.
fn drums_listened_to(reader: &mut UiDescriptionReader, clock: &TestClock) -> Vec<i64> {
    let sent_before = reader.window().session.playback.preview().sent_events().len();
    reader.press(LISTEN_KEY);
    for _ in 0..HEARD_STEPS {
        clock.advance(HEARD_STEP);
        reader.tick();
    }
    let sent = reader.window().session.playback.preview().sent_events().iter().skip(sent_before);
    let struck = sent.filter(|event| event.kind == i64::from(NOTE_ON));
    struck.map(|event| event.number).collect()
}

/// L on a kit's drum plays that drum once, and again at the next press; on another tile it plays the preview pattern,
/// again and again until it is pressed again.
#[test]
fn listen_on_a_drums_tile_plays_that_drum_once_and_elsewhere_the_preview_pattern() {
    let (clock, mut window) = (TestClock::default(), test_window());
    window.session.playback.use_test_clock(&clock);
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.open_instrument(KIT_TRACK), "the page opens on the first drum");
    let first = drums_listened_to(&mut reader, &clock);
    assert_eq!(first, [GmDrum::KICK]);
    assert_eq!(drums_listened_to(&mut reader, &clock), first, "the next press plays it again");
    let name = drum_name(&reader);
    assert!(reader.click(&name, UiClickCount::Single));
    assert_eq!(drums_listened_to(&mut reader, &clock), [GmDrum::SNARE], "{name}");

    assert!(reader.click(MSG_OUTPUT_TAB, UiClickCount::Single));
    let beat = drums_listened_to(&mut reader, &clock);
    assert!(beat.len() > first.len() && beat.iter().any(|drum| *drum != beat[0]), "{beat:?}");
    assert!(reader.window().session.playback.is_listening());
    reader.press(LISTEN_KEY);
    assert!(!reader.window().is_playing(), "L again stops it");
}

/// The drum's name typed in the box that ENTER on Name opens.
fn type_name(reader: &mut UiDescriptionReader, name: &str) {
    assert!(reader.move_to(MSG_NAME_LABEL), "the arrows reach Name");
    reader.press(Key::Enter);
    assert!(reader.type_in_box(name), "ENTER opens a box");
    reader.press(Key::Enter);
}

/// The name of the part shown, in the panel's top line.
fn panel_title(reader: &UiDescriptionReader) -> Option<String> {
    Some(reader.details()?.panel.as_ref()?.title.clone())
}

/// A track's Instrument page opened on a tab, by clicks.
pub(super) fn open_instrument_tab(track: &str, tab: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    assert!(reader.click(tab, UiClickCount::Single));
    reader
}

/// Name is the first row of a drum's box: ENTER on it types another name, which the tile and the panel's top line show
/// at once; Bksp gives back the drum's own name; and undo reverses each.
#[test]
fn a_drums_name_is_typed_in_its_first_row_and_given_back_by_backspace() {
    let (mut reader, own_name) = on_drum();
    assert_eq!(panel_title(&reader).as_ref(), Some(&own_name));
    let first_row = reader.details().and_then(|page| page.tab_fields().next());
    assert_eq!(first_row.map(|field| field.label.as_str()), Some(MSG_NAME_LABEL));
    assert_eq!(reader.value(MSG_NAME_LABEL), Some(own_name.as_str()));

    type_name(&mut reader, RENAMED_VOICE);
    let shows = |reader: &UiDescriptionReader, name: &str| {
        assert_eq!(drum_name(reader), name, "on its tile");
        assert_eq!(reader.value(MSG_NAME_LABEL), Some(name), "in its row");
        assert_eq!(panel_title(reader).as_deref(), Some(name), "over its settings");
        assert_eq!(reader.cursor_name().as_deref(), Some(MSG_NAME_LABEL), "the cursor on Name");
    };
    shows(&reader, RENAMED_VOICE);
    reader.press(Key::Backspace);
    shows(&reader, &own_name);
    reader.press(UNDO_KEY);
    shows(&reader, RENAMED_VOICE);
    reader.press(UNDO_KEY);
    shows(&reader, &own_name);
}

#[test]
fn reset_part_asks_then_puts_back_the_part_under_the_cursor_and_undo_brings_it_back() {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    let gauge = reader.details().and_then(|page| {
        let mut gauges =
            page.fields().filter(|field| matches!(field.control, UiFieldControl::Gauge { .. }));
        gauges.next().map(|field| field.label.clone())
    });
    let gauge = gauge.expect("the Filter tab has a gauge");
    assert!(reader.click(&gauge, UiClickCount::Single));
    reader.press(Key::Character(']'));
    let stepped = reader.value(&gauge).map(str::to_string);
    let has_entry =
        reader.legend_entries().iter().any(|(_, title)| *title == ActionTitle::RESET_PART);
    assert!(has_entry, "the legend offers it, since nothing else on the page does the same");
    reader.press(RESET_PART_KEY);
    let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, MSG_FILTER_TAB.into())]);
    assert_eq!(reader.subwindow_title(), Some(asked.as_str()), "R asks first, naming the part");
    reader.press(Key::Enter);
    let reset = reader.value(&gauge).map(str::to_string);
    assert_ne!(reset, stepped, "the part is put back");
    reader.press(RESET_PART_KEY);
    reader.press(Key::Enter);
    assert_eq!(
        reader.value(&gauge).map(str::to_string),
        reset,
        "put back, it stays as its type starts"
    );
    // A reset that changes nothing makes no step of the set's history, so one undo gives back the stepped value.
    reader.press(UNDO_KEY);
    assert_eq!(reader.value(&gauge).map(str::to_string), stepped, "undo brings the part back");

    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single));
    reader.press(Key::Escape);
    reader.press(RESET_PART_KEY);
    assert_eq!(reader.subwindow_title(), None, "Engine is no part to put back");
}

#[test]
fn reset_part_on_a_kits_drum_gives_it_back_as_its_slot_starts() {
    let (mut reader, own_name) = on_drum();
    type_name(&mut reader, RENAMED_VOICE);
    reader.press(RESET_PART_KEY);
    let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, RENAMED_VOICE.into())]);
    assert_eq!(reader.subwindow_title(), Some(asked.as_str()));
    reader.press(Key::Enter);
    assert_eq!(drum_name(&reader), own_name, "the drum is as its slot starts, its name too");
}

/// The table the page shows.
pub(super) fn table(reader: &UiDescriptionReader) -> UiFieldTable {
    reader.details().and_then(|page| page.table.clone()).expect("the page shows a table")
}

/// The label of the field of a table's row under a column, by its place from 0 in each.
pub(super) fn cell_label(table: &UiFieldTable, row: usize, column: usize) -> String {
    let cell = table.rows.get(row).and_then(|row| row.cells.get(column)?.clone());
    cell.map(|field| field.label).unwrap_or_default()
}

/// Where the cursor is, by the heading over the field, a table's column's for its cell, and its label, as a person reads
/// them.
fn cursor_name(reader: &UiDescriptionReader) -> Option<(Option<String>, String)> {
    let Focus::Field(id) = reader.cursor()? else { return None };
    let page = reader.details()?;
    let is_it = |field: &UiFieldDescription| field.id() == Some(&id);
    let in_columns = headed_fields(page).into_iter().find(|(_, field)| is_it(field));
    let in_columns =
        in_columns.map(|(over, field)| (over.map(str::to_string), field.label.clone()));
    let in_table = || {
        let table = page.table.as_ref()?;
        table.rows.iter().find_map(|row| {
            let at = row.cells.iter().position(|cell| cell.as_ref().is_some_and(is_it))?;
            let field = row.cells.get(at)?.as_ref()?;
            Some((table.columns.get(at).map(|column| column.title.clone()), field.label.clone()))
        })
    };
    in_columns.or_else(in_table)
}

#[test]
fn the_mod_matrix_is_a_table_of_lanes_under_their_headings_that_the_arrows_cross() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    let groups = reader.details().map(|page| page.groups.len());
    assert_eq!(groups, Some(0), "nothing stands empty above the table");
    let shown = table(&reader);
    let headings: Vec<String> = shown.columns.iter().map(|column| column.title.clone()).collect();
    let declared: Vec<String> =
        matrix_columns().iter().map(|column| column.heading.to_string()).collect();
    assert_eq!(headings, declared, "a heading over each column");
    let lanes: Vec<&str> = shown.rows.iter().map(|row| row.label.as_str()).collect();
    assert!(
        lanes.iter().enumerate().all(|(at, label)| *label == (at + 1).to_string()),
        "{lanes:?}"
    );

    let source = cell_label(&shown, 0, 0);
    assert!(reader.click(&source, UiClickCount::Single));
    // A click on a choice opens its picker, which ESC closes, the cursor staying on it.
    reader.press(Key::Escape);
    assert!(table(&reader).rows[0].remark.is_some(), "the lane says what it does");
    reader.press(Key::Right);
    assert_eq!(cursor_name(&reader), Some((Some(headings[1].clone()), cell_label(&shown, 0, 1))));
    reader.press(Key::Down);
    assert_eq!(cursor_name(&reader), Some((Some(headings[1].clone()), cell_label(&shown, 1, 1))));
    reader.press(Key::Up);
    reader.press(Key::Up);
    assert!(
        matches!(reader.cursor(), Some(Focus::Tab(_))),
        "Up from the first lane reaches the tabs"
    );
}

#[test]
fn a_lanes_source_stepped_onto_midi_cc_adds_the_row_holding_its_number() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    let shown = table(&reader);
    let lane_source = cell_label(&shown, MATRIX_LANE, 0);
    assert!(reader.click(&lane_source, UiClickCount::Single));
    reader.press(Key::Escape);
    let rows = shown.rows.len();
    let is_midi_cc =
        |reader: &UiDescriptionReader| reader.value(&lane_source) == Some(MSG_MIDI_CC_CHOICE);
    for _ in 0..rows * rows {
        if is_midi_cc(&reader) {
            break;
        }
        reader.press(Key::Character(']'));
    }
    assert!(is_midi_cc(&reader), "] steps the Source onto MIDI CC");
    let grown = table(&reader);
    assert_eq!(grown.rows.len(), rows + 1, "a row under the lane holds its CC");
    assert_eq!(grown.rows[MATRIX_LANE + 1].label, "", "the CC's row has no number");
    reader.press(Key::Down);
    let cc = cell_label(&grown, MATRIX_LANE + 1, 0);
    assert_eq!(
        cursor_name(&reader),
        Some((Some(shown.columns[0].title.clone()), cc)),
        "Down reaches the CC's number"
    );
}

/// The key of the preview pattern of the instrument a track's Instrument page shown plays through.
fn shown_preview(reader: &UiDescriptionReader) -> String {
    let instrument = reader.window().session.sounding_instrument();
    preview_key(&instrument.expect("an Instrument page is shown"))
}

/// Whether the set holds a preview pattern by its key.
fn has_preview(reader: &UiDescriptionReader, key: &str) -> bool {
    reader.window().session.document.setlist().pattern(key).is_some()
}

/// Preview pattern, its button under a track's Instrument page, opens the pattern editor on the instrument's own preview
/// pattern, given its starting one first, which is one undo step; there Listen plays it; ESC comes back to the
/// Instrument page; P opens it again, changing nothing.
#[test]
fn preview_pattern_opens_the_instruments_own_preview_and_esc_comes_back() {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    let side = reader.window().page_address().clone();
    let preview = shown_preview(&reader);
    assert!(!has_preview(&reader, &preview), "the instrument starts with no preview pattern");

    let buttons = reader.details().map(|page| page.buttons.clone()).unwrap_or_default();
    let first = buttons.first().map(|button| button.action);
    assert_eq!(first, Some(Command::PreviewPattern), "Preview pattern stands first under the page");
    reader.send(choose(Command::PreviewPattern));
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&preview), "its page opens");
    assert!(has_preview(&reader, &preview), "the starting preview pattern is made");
    reader.press(LISTEN_KEY);
    assert!(reader.window().is_playing(), "Listen plays the preview pattern");
    reader.press(Key::Escape);
    assert_eq!(*reader.window().page_address(), side, "ESC comes back to the Instrument page");

    reader.press(PREVIEW_PATTERN_KEY);
    assert_eq!(*reader.window().page_address(), PageAddress::pattern(&preview), "P opens it");
    reader.press(Key::Escape);
    reader.press(UNDO_KEY);
    assert!(!has_preview(&reader, &preview), "one undo takes away the preview pattern made");
}

/// Preview pattern is under an Instrument page opened from its track's header, and not under one opened from a clip,
/// where Play plays the clip.
#[test]
fn preview_pattern_is_under_an_instrument_page_with_no_clip() {
    let reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    assert!(reader.page_buttons().contains(&Command::PreviewPattern));
    assert!(!on_clips_instrument().page_buttons().contains(&Command::PreviewPattern));
}

/// On a Speech instrument's page Preview words is where another instrument has Preview pattern, and opens a box with the
/// words said now, in an area of several lines as a pattern's Words have.
#[test]
fn preview_words_stand_in_place_of_preview_pattern_on_a_speech_instrument() {
    let reader = open_instrument_tab(TEST_TRACK, MSG_OSCILLATORS_TAB);
    let offers = |reader: &UiDescriptionReader| {
        let bar = reader.page_buttons();
        [Command::PreviewPattern, Command::PreviewWords].map(|command| bar.contains(&command))
    };
    assert_eq!(offers(&reader), [true, false], "another synth's");
    let mut reader = on_speech();
    assert_eq!(offers(&reader), [false, true], "Speech's");

    reader.click_button(KeyRegion::PageButtons, Command::PreviewWords);
    assert_eq!(reader.subwindow_title(), Some(MSG_PREVIEW_WORDS_LABEL));
    assert_eq!(reader.box_text(), Some(MSG_PREVIEW_WORDS), "the words said now");
    assert!(reader.is_box_area(), "several lines may be typed");
}

/// The lines typed into the box P opens are stored as one undo step; a line Speech cannot read is refused, the lines
/// before it staying; and words cleared stay cleared.
#[test]
fn preview_words_typed_are_stored_as_one_undo_step_and_refused_where_speech_cannot_read_them() {
    let mut reader = on_speech();
    let steps = |reader: &UiDescriptionReader| reader.window().session.document.undo_step_count();
    let before = steps(&reader);
    type_preview_words(&mut reader, TYPED_WORDS);
    assert_eq!(steps(&reader), before + 1, "one undo step");
    assert_eq!(preview_words(&mut reader).as_deref(), Some(TYPED_WORDS));
    type_preview_words(&mut reader, UNREADABLE_LINE);
    assert!(reader.status().is_some_and(|status| status.is_refusal), "it is refused");
    assert_eq!(preview_words(&mut reader).as_deref(), Some(TYPED_WORDS), "the lines stay");
    reader.press(UNDO_KEY);
    assert_eq!(preview_words(&mut reader).as_deref(), Some(MSG_PREVIEW_WORDS), "undone");
    type_preview_words(&mut reader, "");
    assert_eq!(preview_words(&mut reader).as_deref(), Some(""), "cleared");
}

/// The words the box P opens holds, OK leaving them as they are.
fn preview_words(reader: &mut UiDescriptionReader) -> Option<String> {
    reader.press(PREVIEW_PATTERN_KEY);
    let text = reader.box_text().map(str::to_string);
    reader.press(Key::Enter);
    text
}

/// A line typed into Preview words that names no speech sound.
const UNREADABLE_LINE: &str = "say /hEHQQ/";

/// FluidSynth chosen in a track's Engine picker while FluidSynth plays as many melodic tracks as it has channels opens
/// the limit's dialog, and the Engine stays as it was.
#[test]
fn fluidsynth_chosen_in_the_engine_picker_past_the_limit_opens_the_limits_dialog() {
    let full = UiFluidsynthFull::new().expect("a song full of FluidSynth tracks");
    let mut reader = UiDescriptionReader::of(full.window);
    let header = Focus::TrackHeader(full.more);
    assert!(reader.click_place(&header, UiClickCount::Double), "the track's page opens");
    assert!(reader.click_context(PageName::INSTRUMENT), "the track's Instrument page opens");
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(MSG_FLUIDSYNTH_ENGINE), "FluidSynth is offered");
    assert_eq!(reader.subwindow_title(), Some(ERR_FLUIDSYNTH_LIMIT_TITLE));
    assert_eq!(reader.value(ENGINE_FIELD), Some(MSG_OFF_ENGINE), "the Engine stays as it was");
}

/// A track whose Engine plays another track's instrument has no sound of its own: its Instrument page offers no
/// Preview pattern and Keyswitch map, and K opens no Keyswitch Map (G-105a).
#[test]
fn a_track_playing_another_tracks_instrument_offers_no_preview_or_keyswitch_map() {
    let own_sound = [Command::PreviewPattern, Command::KeyswitchMap];
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    let offered = reader.page_buttons();
    assert!(own_sound.iter().all(|action| offered.contains(action)), "{offered:?}");
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(MSG_OTHER_TRACK_ENGINE), "another track's is offered");
    let offered = reader.page_buttons();
    assert!(own_sound.iter().all(|action| !offered.contains(action)), "{offered:?}");
    reader.press(KEYSWITCH_MAP_KEY);
    assert_eq!(reader.subwindow_title(), None, "K opens no Keyswitch Map");
}

/// The label of the Oscillators tab's Type, and the Drone as its picker names it.
const TYPE_FIELD: &str = "Type";
const DRONE_TYPE: &str = "Drone";

/// The tests' track's Oscillators tab with the Drone chosen.
pub(super) fn on_drone() -> UiDescriptionReader {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_OSCILLATORS_TAB);
    assert!(reader.click(TYPE_FIELD, UiClickCount::Single), "the Oscillators tab shows its Type");
    assert!(reader.click_subwindow_row(DRONE_TYPE), "Type offers the Drone");
    reader
}
