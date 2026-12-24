// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument page: a kit's voices' names on its Oscillators tab, the voice the cursor goes to chosen with its
//! settings beside, ENTER renaming it and `Bksp` giving back its slot's name; the Mod Matrix's table; effect blocks and
//! Modulators slots in boxes; Reset part putting back the part under the cursor after asking; Preview pattern opening
//! the instrument's own preview pattern, or Preview words asking those a Speech instrument is tried with; Drone's Voices staying at either end of its range with no message, and its
//! columns in two rows, Up and Down crossing between them; Growl's Oscillators tab at its defaults; and the Growl and
//! Ladder filters each starting at its own values.

use llamatron_document::Document;
use llamatron_drawing::PICKED_MARK;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::previews::preview_key;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::matrix_table::matrix_columns;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::ERR_FLUIDSYNTH_LIMIT_TITLE;
use llamatron_strings::labels::{MSG_FLUIDSYNTH_ENGINE, MSG_OFF_ENGINE, MSG_OTHER_TRACK_ENGINE};
use llamatron_strings::messages::MSG_RESET_QUESTION;
use llamatron_strings::synths::{
    MSG_FILTER_TAB, MSG_FX_TAB, MSG_INSTRUMENT_SETTINGS_TAB, MSG_LFOS_TAB, MSG_MATRIX_TAB,
    MSG_MIDI_CC_CHOICE, MSG_OSCILLATORS_TAB, MSG_PREVIEW_WORDS, MSG_PREVIEW_WORDS_LABEL,
};
use llamatron_strings::{fill, named};

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiFieldControl,
    UiFieldDescription, UiFieldTable,
};
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{
    CHOSEN_VOICE, ENGINE_FIELD, KIT_TRACK, MATRIX_LANE, MATRIX_TRACK, RENAMED_VOICE, TEST_TRACK,
};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::{on_speech, type_preview_words, TYPED_WORDS};
use crate::window::tests::choose;
use crate::window::tests::fluidsynth_full::UiFluidsynthFull;
use crate::window::UiWindow;

/// The keys of Undo and of Reset part.
const UNDO_KEY: Key = Key::Control('z');
const RESET_PART_KEY: Key = Key::Character('r');
/// The keys of Preview pattern, or Preview words in its place, and of Listen.
const PREVIEW_PATTERN_KEY: Key = Key::Character('p');
const LISTEN_KEY: Key = Key::Character('l');
const KEYSWITCH_MAP_KEY: Key = Key::Character('k');

/// A voice's name as the page shows it, and its mark.
struct UiShownVoice {
    name: String,
    mark: String,
}

/// The kit's voices' names as the page shows them, in the kit's order.
fn voices(reader: &UiDescriptionReader) -> Vec<UiShownVoice> {
    let is_voice = |field: &&UiFieldDescription| matches!(field.id(), Some(FieldId::Item(_)));
    let shown = |field: &UiFieldDescription| UiShownVoice {
        name: field.label.clone(),
        mark: field.value_text.clone(),
    };
    let page = reader.details();
    page.map(|page| page.fields().filter(is_voice).map(shown).collect()).unwrap_or_default()
}

/// The chosen voice's name as the page shows it.
fn chosen_name(reader: &UiDescriptionReader) -> String {
    voices(reader).swap_remove(CHOSEN_VOICE - 1).name
}

/// The headings of the page's columns.
fn headings(reader: &UiDescriptionReader) -> Vec<String> {
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let columns = groups.into_iter().flat_map(|group| group.columns);
    columns.filter_map(|column| column.heading).collect()
}

/// A track's Instrument page opened on a tab, by clicks.
pub(super) fn open_instrument_tab(track: &str, tab: &str) -> UiDescriptionReader {
    open_instrument_tab_of(UiDescriptionReader::new(), track, tab)
}

/// A track's Instrument page opened on a tab of a window, by clicks.
fn open_instrument_tab_of(
    mut reader: UiDescriptionReader,
    track: &str,
    tab: &str,
) -> UiDescriptionReader {
    assert!(reader.open_instrument(track), "the track's Instrument page opens");
    assert!(reader.click(tab, UiClickCount::Single));
    reader
}

/// The text in the box the open dialog types in.
fn box_text(reader: &UiDescriptionReader) -> Option<String> {
    match reader.subwindow()? {
        UiSubwindowDescription::Open { text_box: Some(text_box), .. } => {
            Some(text_box.text.clone())
        }
        _ => None,
    }
}

#[test]
fn a_kits_voice_is_chosen_by_the_cursor_renamed_by_enter_and_given_back_its_name_by_backspace() {
    let mut reader = open_instrument_tab(KIT_TRACK, MSG_OSCILLATORS_TAB);
    let mark = PICKED_MARK.trim_end();
    let first = voices(&reader).first().map(|voice| voice.mark.clone());
    assert_eq!(first.as_deref(), Some(mark), "the first voice is chosen as the page opens");

    let slot_name = chosen_name(&reader);
    assert!(reader.click(&slot_name, UiClickCount::Single));
    let marked: Vec<String> = voices(&reader)
        .into_iter()
        .filter(|voice| voice.mark == mark)
        .map(|voice| voice.name)
        .collect();
    assert_eq!(marked, vec![slot_name.clone()], "the voice clicked is chosen alone");
    assert!(headings(&reader).contains(&slot_name.to_uppercase()), "its settings stand beside");

    reader.press(Key::Enter);
    assert_eq!(box_text(&reader), Some(slot_name.clone()), "ENTER opens a box holding its name");
    assert!(reader.type_in_box(RENAMED_VOICE));
    reader.press(Key::Enter);
    assert_eq!(chosen_name(&reader), RENAMED_VOICE);
    let on_name = |reader: &UiDescriptionReader| cursor_name(reader).unwrap_or_default().1;
    assert_eq!(on_name(&reader), RENAMED_VOICE, "the cursor follows the name");
    assert!(headings(&reader).contains(&RENAMED_VOICE.to_uppercase()));

    reader.press(Key::Backspace);
    assert_eq!(chosen_name(&reader), slot_name, "Bksp gives back the slot's name");
    assert_eq!(on_name(&reader), slot_name);
    reader.press(UNDO_KEY);
    assert_eq!(chosen_name(&reader), RENAMED_VOICE, "undo brings the typed name back");
    assert_eq!(on_name(&reader), RENAMED_VOICE, "the cursor stays on the voice through undo");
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

    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    let own =
        reader.details().and_then(|page| page.fields().next().map(|field| field.label.clone()));
    assert!(reader.click(&own.expect("the instrument has settings"), UiClickCount::Single));
    reader.press(RESET_PART_KEY);
    assert_eq!(
        reader.subwindow_title(),
        None,
        "the instrument's own settings are no part to put back"
    );
}

#[test]
fn reset_part_on_a_kits_voice_gives_it_back_as_its_slot_starts() {
    let mut reader = open_instrument_tab(KIT_TRACK, MSG_OSCILLATORS_TAB);
    let slot_name = chosen_name(&reader);
    assert!(reader.click(&slot_name, UiClickCount::Single));
    reader.press(Key::Enter);
    assert!(reader.type_in_box(RENAMED_VOICE));
    reader.press(Key::Enter);
    reader.press(RESET_PART_KEY);
    let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, RENAMED_VOICE.into())]);
    assert_eq!(reader.subwindow_title(), Some(asked.as_str()));
    reader.press(Key::Enter);
    assert_eq!(chosen_name(&reader), slot_name, "the voice is as its slot starts, its name too");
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

/// Where the cursor is, by the field's column's heading, a table's column's for its cell, and its label, as a person reads
/// them.
fn cursor_name(reader: &UiDescriptionReader) -> Option<(Option<String>, String)> {
    let Focus::Field(id) = reader.cursor()? else { return None };
    let page = reader.details()?;
    let is_it = |field: &UiFieldDescription| field.id() == Some(&id);
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let in_columns = columns.into_iter().find_map(|column| {
        let field = column.fields.iter().find(|field| is_it(field))?;
        Some((column.heading.clone(), field.label.clone()))
    });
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
    let declared: Vec<String> = matrix_columns(test_window().session.document.setlist())
        .iter()
        .map(|column| column.heading.to_string())
        .collect();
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

/// The boxes the columns of the page's groups stand in, group by group.
fn frames(reader: &UiDescriptionReader) -> Vec<Vec<UiColumnFrame>> {
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    groups.iter().map(|group| group.columns.iter().map(|column| column.frame).collect()).collect()
}

#[test]
fn each_effect_block_and_modulators_slot_stands_in_a_box_of_its_own() {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FX_TAB);
    let effects: Vec<UiColumnFrame> = frames(&reader).concat();
    // The first effect block opens a box; any further columns of an effect join it.
    assert_eq!(effects.first(), Some(&UiColumnFrame::Boxed), "{effects:?}");
    assert!(!effects.contains(&UiColumnFrame::Unboxed), "{effects:?}");
    assert!(reader.click(MSG_LFOS_TAB, UiClickCount::Single));
    let slots: Vec<UiColumnFrame> = frames(&reader).concat();
    assert!(
        !slots.is_empty() && slots.iter().all(|frame| *frame == UiColumnFrame::Boxed),
        "{slots:?}"
    );
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    let filter: Vec<UiColumnFrame> = frames(&reader).concat();
    assert!(filter.iter().all(|frame| *frame == UiColumnFrame::Unboxed), "{filter:?}");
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
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_INSTRUMENT_SETTINGS_TAB);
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

/// On a Speech instrument's page Preview words stands where another instrument has Preview pattern, under the page and
/// in the top bar, and opens a box that holds the words said now, in an area of several lines as a pattern's Words have.
#[test]
fn preview_words_stand_in_place_of_preview_pattern_on_a_speech_instrument() {
    let reader = open_instrument_tab(TEST_TRACK, MSG_OSCILLATORS_TAB);
    let offers = |reader: &UiDescriptionReader| {
        let top = reader.buttons(KeyRegion::TopBar).iter().map(|button| button.action).collect();
        [reader.page_buttons(), top].map(|bar: Vec<Command>| {
            [Command::PreviewPattern, Command::PreviewWords].map(|command| bar.contains(&command))
        })
    };
    assert_eq!(offers(&reader), [[true, false]; BARS], "another synth's");
    let mut reader = on_speech();
    assert_eq!(offers(&reader), [[false, true]; BARS], "Speech's");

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

/// The bars Preview words stand in, the page's and the top one; and a line typed into them that names no speech sound.
const BARS: usize = 2;
const UNREADABLE_LINE: &str = "say /hEHQQ/";

/// FluidSynth chosen in a track's Engine picker while FluidSynth plays as many melodic tracks as it has channels opens
/// the limit's dialog, and the Engine stays as it was.
#[test]
fn fluidsynth_chosen_in_the_engine_picker_past_the_limit_opens_the_limits_dialog() {
    let full = UiFluidsynthFull::new().expect("a song full of FluidSynth tracks");
    let mut reader = UiDescriptionReader::of(full.window);
    let lower = Focus::TrackHeader { track: full.more, half: TrackHalf::Instrument };
    assert!(reader.click_place(&lower, UiClickCount::Double), "the track's Instrument page opens");
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(MSG_FLUIDSYNTH_ENGINE), "FluidSynth is offered");
    assert_eq!(reader.subwindow_title(), Some(ERR_FLUIDSYNTH_LIMIT_TITLE));
    assert_eq!(reader.value(ENGINE_FIELD), Some(MSG_OFF_ENGINE), "the Engine stays as it was");
}

/// A track whose Engine plays another track's instrument has no sound of its own: its Instrument page offers no
/// Preview pattern, Keyswitch map or Listen, and K opens no Keyswitch Map, as the text UI had it (G-105a).
#[test]
fn a_track_playing_another_tracks_instrument_offers_no_preview_keyswitch_map_or_listen() {
    let own_sound = [Command::PreviewPattern, Command::KeyswitchMap, Command::Listen];
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_INSTRUMENT_SETTINGS_TAB);
    let offered = reader.page_buttons();
    assert!(own_sound.iter().all(|action| offered.contains(action)), "{offered:?}");
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(MSG_OTHER_TRACK_ENGINE), "another track's is offered");
    let offered = reader.page_buttons();
    assert!(own_sound.iter().all(|action| !offered.contains(action)), "{offered:?}");
    reader.press(KEYSWITCH_MAP_KEY);
    assert_eq!(reader.subwindow_title(), None, "K opens no Keyswitch Map");
}

/// The labels of the Filter tab's Type and of the Diode filter's Circuit, whose choices show different rows, and the
/// type the test chooses.
const TYPE_FIELD: &str = "Type";
const CIRCUIT_FIELD: &str = "Circuit";
const DIODE_TYPE: &str = "Diode";
/// The most `]` presses a choice is stepped through before the test gives up on it.
const MOST_STEPS: usize = 64;

/// The rows of the tab box, which keeps the height of the tallest tab.
fn tab_box_rows(reader: &UiDescriptionReader) -> u32 {
    reader.details().map_or(0, |details| details.tab_box.rows)
}

/// A field clicked, and its value with the tab box's rows at each choice `]` steps it to, until a choice comes back.
fn rows_at_each_choice(reader: &mut UiDescriptionReader, label: &str) -> Vec<(String, u32)> {
    assert!(reader.click(label, UiClickCount::Single), "{label} shows");
    reader.press(Key::Escape);
    let mut seen: Vec<(String, u32)> = Vec::new();
    for _ in 0..MOST_STEPS {
        let value = reader.value(label).unwrap_or_default().to_string();
        if seen.iter().any(|(shown, _)| *shown == value) {
            break;
        }
        seen.push((value, tab_box_rows(reader)));
        reader.press(Key::Character(']'));
    }
    seen
}

/// The Filter tab keeps one height through every Circuit of a Diode filter, whose Modded circuit shows a row more than
/// the other, so that nothing on the page moves as Circuit changes (3513 A).
#[test]
fn the_filter_tab_keeps_one_height_through_every_circuit_of_a_diode_filter() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_FILTER_TAB);
    assert!(reader.click(TYPE_FIELD, UiClickCount::Single), "the Filter tab shows its Type");
    assert!(reader.click_subwindow_row(DIODE_TYPE), "Type offers the Diode filter");
    let circuits = rows_at_each_choice(&mut reader, CIRCUIT_FIELD);
    assert!(circuits.len() > 1, "Circuit steps to another choice");
    let height = circuits.first().map(|(_, rows)| *rows);
    assert!(circuits.iter().all(|(_, rows)| Some(*rows) == height), "{circuits:?}");
}

/// The Drone oscillator's Type and its Voices field.
const DRONE_TYPE: &str = "Drone";
const VOICES_FIELD: &str = "Voices";

/// Drone's column headings on its first row of columns and on its second.
const DRONE_FIRST_ROW: [&str; 3] = ["OSCILLATORS", "SWARM", "DIRT"];
const DRONE_SECOND_ROW: [&str; 3] = ["TONE", "SWEEP", "PULSES"];

/// The tests' track's Oscillators tab with the Drone chosen.
fn on_drone() -> UiDescriptionReader {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_OSCILLATORS_TAB);
    assert!(reader.click(TYPE_FIELD, UiClickCount::Single), "the Oscillators tab shows its Type");
    assert!(reader.click_subwindow_row(DRONE_TYPE), "Type offers the Drone");
    reader
}

/// The page's rows of columns, each its columns' headings and the places of their first and last fields.
fn column_rows(reader: &UiDescriptionReader) -> Vec<Vec<(Option<String>, Focus, Focus)>> {
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let place = |field: Option<&UiFieldDescription>| Some(Focus::Field(field?.id()?.clone()));
    let ends = |column: &UiColumnDescription| {
        let (first, last) = (place(column.fields.first())?, place(column.fields.last())?);
        Some((column.heading.clone(), first, last))
    };
    let row = |group: &UiColumnGroupDescription| group.columns.iter().filter_map(ends).collect();
    groups.iter().map(row).collect()
}

/// The cursor put on a field, any picker its click opens closed.
fn put_cursor(reader: &mut UiDescriptionReader, place: &Focus) {
    assert!(reader.click_place(place, UiClickCount::Single), "{place:?} is shown");
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
}

/// Drone's tab stands OSCILLATORS, SWARM and DIRT on a row and TONE, SWEEP and PULSES on the row under it; Down from
/// the last field of each column of the first row reaches the first field of the column at the same place in the second,
/// and Up from there comes back.
#[test]
fn drones_columns_stand_in_two_rows_down_and_up_crossing_between_them() {
    let mut reader = on_drone();
    let rows = column_rows(&reader);
    let headings = |row: &Vec<(Option<String>, Focus, Focus)>| -> Vec<String> {
        row.iter().filter_map(|(heading, ..)| heading.clone()).collect()
    };
    let second = rows.iter().position(|row| headings(row) == DRONE_SECOND_ROW);
    let second = second.expect("TONE, SWEEP and PULSES stand on a row of their own");
    let first = &rows[second - 1];
    assert_eq!(headings(first), DRONE_FIRST_ROW, "the row above");
    for ((_, _, last), (heading, below, _)) in first.iter().zip(&rows[second]) {
        put_cursor(&mut reader, last);
        reader.press(Key::Down);
        assert_eq!(reader.cursor().as_ref(), Some(below), "Down reaches {heading:?}");
        reader.press(Key::Up);
        assert_eq!(reader.cursor().as_ref(), Some(last), "Up from {heading:?} comes back");
    }
}

/// The rows of the box over Drone's columns.
const DRONE_TOP: [&str; 2] = ["Type", "Glide"];

/// Drone's Glide is on a line of its own, under the Type, over OSCILLATORS, SWARM and DIRT, never beside them (3718 A).
#[test]
fn drones_glide_is_on_its_own_line_under_the_type_over_its_columns() {
    let reader = on_drone();
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let labels = |group: &UiColumnGroupDescription| -> Vec<String> {
        let fields = group.columns.iter().flat_map(|column| &column.fields);
        fields.map(|field| field.label.clone()).collect()
    };
    let top =
        groups.iter().position(|group| labels(group).iter().any(|label| label == DRONE_TOP[1]));
    let top = top.expect("the Drone shows its Glide");
    assert_eq!(labels(&groups[top]), DRONE_TOP, "nothing else is over the columns");
    assert_eq!(groups[top].columns.len(), 1, "one box is over the columns");
    let below = groups
        .get(top + 1)
        .map(|group| group.columns.iter().filter_map(|column| column.heading.clone()));
    let below: Vec<String> = below.map(Iterator::collect).unwrap_or_default();
    assert_eq!(below, DRONE_FIRST_ROW, "the first row of columns is under it");
}

/// A key pressed on a field until its value stops changing: the value it stops at.
fn step_to_end(reader: &mut UiDescriptionReader, label: &str, key: Key) -> String {
    let mut shown = reader.value(label).unwrap_or_default().to_string();
    for _ in 0..MOST_STEPS {
        reader.press(key);
        let now = reader.value(label).unwrap_or_default().to_string();
        if now == shown {
            break;
        }
        shown = now;
    }
    shown
}

/// Drone's Voices stepped by `]` to its most and by `[` to its fewest stays there at one more press, showing no
/// message, as every number does at either end of its range.
#[test]
fn a_bracket_at_either_end_of_drones_voices_leaves_it_there_with_no_message() {
    let mut reader = on_drone();
    assert!(reader.click(VOICES_FIELD, UiClickCount::Single), "the Drone shows its Voices");
    for key in [Key::Character(']'), Key::Character('[')] {
        let end = step_to_end(&mut reader, VOICES_FIELD, key);
        let steps = reader.window().session.document.undo_step_count();
        reader.press(key);
        assert_eq!(reader.value(VOICES_FIELD), Some(end.as_str()), "{key:?} at {end}");
        let status = reader.status().map(|status| (status.is_refusal, status.text.clone()));
        assert!(status.as_ref().is_none_or(|(is_refusal, _)| !is_refusal), "{status:?}");
        assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
    }
}

/// The oscillator type Growl, its toggle Duo, and each of its other fields with the value it starts at, as its
/// Oscillators tab shows them.
const GROWL_TYPE: &str = "Growl";
const GROWL_DUO: &str = "Duo";
const GROWL_STARTS: [(&str, &str); 11] = [
    ("Wave 1", "Saw"),
    ("Octave 1", "8'"),
    ("Wave 2", "Saw"),
    ("Octave 2", "8'"),
    ("Detune", "+0.10 st"),
    ("FM", "0%"),
    ("Level 1", "70%"),
    ("Level 2", "70%"),
    ("Noise", "0%"),
    ("Uneven", "30%"),
    ("Drift", "15%"),
];

/// Growl chosen as an instrument's oscillator type shows its Oscillators tab with every field at its start.
#[test]
fn growl_chosen_shows_its_oscillators_tab_at_its_defaults() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_OSCILLATORS_TAB);
    assert!(reader.click(TYPE_FIELD, UiClickCount::Single), "the Oscillators tab shows its Type");
    assert!(reader.click_subwindow_row(GROWL_TYPE), "Type offers Growl");
    for (label, starts) in GROWL_STARTS {
        assert_eq!(reader.value(label), Some(starts), "{label}");
    }
    assert_eq!(reader.is_on(GROWL_DUO), Some(false), "Duo starts off");
}

/// The filter types Growl and Ladder, and the fields each starts at values of its own, as the Filter tab shows them.
const GROWL_FILTER_STARTS: [(&str, &str); 3] =
    [("Resonance", "50%"), ("Drive", "50%"), ("Uneven", "50%")];
const LADDER_TYPE: &str = "Ladder";
const LADDER_STARTS: [(&str, &str); 2] = [("Resonance", "25%"), ("Drive", "0%")];

/// The Filter tab with a type chosen from Type's picker.
fn filter_chosen(reader: &mut UiDescriptionReader, kind: &str) {
    assert!(reader.click(TYPE_FIELD, UiClickCount::Single), "the Filter tab shows its Type");
    assert!(reader.click_subwindow_row(kind), "Type offers {kind}");
}

/// A Growl filter chosen starts its Resonance, Drive and Uneven at half, and a Ladder chosen after it still starts its
/// Resonance at a quarter and its Drive at none.
#[test]
fn a_growl_filter_starts_at_half_resonance_drive_and_uneven_and_a_ladder_at_its_own() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_FILTER_TAB);
    filter_chosen(&mut reader, GROWL_TYPE);
    for (label, starts) in GROWL_FILTER_STARTS {
        assert_eq!(reader.value(label), Some(starts), "Growl's {label}");
    }
    filter_chosen(&mut reader, LADDER_TYPE);
    for (label, starts) in LADDER_STARTS {
        assert_eq!(reader.value(label), Some(starts), "the Ladder's {label}");
    }
}

/// A Growl filter at its starts, the set saved and opened again, shows the same Resonance, Drive and Uneven.
#[test]
fn a_growl_filter_at_its_starts_reads_back_the_same_from_a_saved_set() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_FILTER_TAB);
    filter_chosen(&mut reader, GROWL_TYPE);
    let text = reader.window().session.document.file_text();
    let setlist = Setlist::read_text(&text).expect("the saved set opens");
    let opened = UiWindow::new(SetSession::new(Document::new(setlist, None)));
    let reader =
        open_instrument_tab_of(UiDescriptionReader::of(opened), MATRIX_TRACK, MSG_FILTER_TAB);
    let kind = reader.value(TYPE_FIELD);
    assert!(kind.is_some_and(|kind| kind.starts_with(GROWL_TYPE)), "still a Growl: {kind:?}");
    for (label, starts) in GROWL_FILTER_STARTS {
        assert_eq!(reader.value(label), Some(starts), "Growl's {label}");
    }
}
