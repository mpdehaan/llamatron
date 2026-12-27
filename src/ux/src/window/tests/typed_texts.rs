// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person types or pastes is only ever text: a name, a text, a number, a length, a filter, a pattern's words and
//! a file's name, typed with marks a file or a page gives a meaning, with characters that show nothing and too long.
//! The box shows it, the page shows it, and the set saved and opened again holds it. Every declared setting is typed
//! into the same way in the walk of the pages.

use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures;
use llamatron_document::Document;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_math::Rational;
use llamatron_model::objects::generators::arp::MSG_STEP_LABEL;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::instrument::PREVIEW_WORDS;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::pattern::WORDS;
use llamatron_model::objects::song;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::errors::ERR_CANT_SAVE_TITLE;
use llamatron_strings::labels::{
    MSG_ACTIVE_SONG_LABEL, MSG_DESCRIPTION_LABEL, MSG_DETAILS_TAB, MSG_NAME_LABEL,
    MSG_OVER_RAMP_PART, MSG_TEMPO_LABEL, MSG_TEMPO_RAMPS_TAB, MSG_WORDS_LABEL,
};
use llamatron_strings::messages::MSG_NEW_SONG_PROMPT;
use llamatron_strings::shown;
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;

use super::exporting::{empty_folder, export_into, files_in};
use super::saving_as::save_as;
use super::set_page::saved_path;
use crate::testing::constants::{
    ADDED_GENERATOR, INVISIBLE_TEXT, MARKED_TEXTS, TEST_SCENE, TEST_SET, TEST_TRACK, VISIBLE_LINES,
    VISIBLE_TEXT,
};
use crate::testing::live_pages::with_every_generator;
use crate::testing::{window_of, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::{on_speech, type_preview_words};
use crate::window::UiWindow;

/// The files these tests save, one a test, the pattern they rename and give words, and the letter of a long text.
mod test_names {
    pub(super) const NAMES_SET: &str = "typed_names.yml";
    pub(super) const FILTERED_SET: &str = "typed_filters.yml";
    pub(super) const WORDS_SET: &str = "typed_words.yml";
    pub(super) const LINES_SET: &str = "typed_lines.yml";
    pub(super) const PREVIEW_SET: &str = "typed_preview_words.yml";
    pub(super) const LONG_SET: &str = "typed_long.yml";
    pub(super) const MARKED_FILE: &str = "}; {name} # \"it's\" <script> a: b.yml";
    pub(super) const NULL_FILE: &str = "typed\0null.yml";
    pub(super) const DIGITS_FOLDER: &str = "typed_digits";
    pub(super) const PATTERN: &str = "pushes";
    pub(super) const LETTER: &str = "a";
}
use test_names::{
    DIGITS_FOLDER, FILTERED_SET, LETTER, LINES_SET, LONG_SET, MARKED_FILE, NAMES_SET, NULL_FILE,
    PATTERN, PREVIEW_SET, WORDS_SET,
};

/// The list's key that renames what its cursor is on.
const RENAME_KEY: Key = Key::Character('n');
/// How many letters are typed past every limit.
const TOO_MANY: usize = 3000;
/// The most characters of a text of one line and of one of several, where the field sets no limit of its own.
const LONGEST_LINE: usize = 60;
const LONGEST_LINES: usize = 2000;
/// Two plain words, which a set's file writes as they are.
const PLAIN_WORDS: &str = "plain words";
/// How a file writes a text in quotes.
const QUOTE: char = '"';

/// A letter so many times.
fn letters(count: usize) -> String {
    LETTER.repeat(count)
}

/// Every text typed, with what a box of one line, or of several, holds of it.
fn typed_texts(visible: &'static str, longest: usize) -> Vec<(String, String)> {
    let marked = MARKED_TEXTS.map(|text| (text.to_string(), text.to_string()));
    let others =
        [(INVISIBLE_TEXT.to_string(), visible.to_string()), (letters(TOO_MANY), letters(longest))];
    marked.into_iter().chain(others).collect()
}

/// The texts typed as a name.
fn typed_names() -> Vec<(String, String)> {
    let longest = usize::try_from(MAX_NAME_LENGTH).expect("a name's longest is a count");
    typed_texts(VISIBLE_TEXT, longest)
}

/// A text typed into the box open, which shows what it holds of it, and ENTER.
fn answer_box(reader: &mut UiDescriptionReader, typed: &str, shown: &str) {
    assert!(reader.type_in_box(typed), "a box is open for {typed:?}");
    assert_eq!(reader.box_text(), Some(shown), "the box shows {typed:?}");
    reader.press(Key::Enter);
    assert!(!reader.is_subwindow_open(), "{typed:?} is taken: {:?}", reader.status());
}

/// The set saved in a file by Save As and opened again, which holds the same.
fn saved_and_opened(reader: &mut UiDescriptionReader, name: &str) -> UiDescriptionReader {
    let file = saved_path(name);
    save_as(reader, &file);
    let opened = UiDescriptionReader::of(window_of(&file));
    let [saved, read] = [&*reader, &opened].map(|each| each.window().session.document.file_text());
    assert_eq!(saved, read, "the set opens as it was saved");
    opened
}

/// The page of the current song, by Arrange's gear.
fn open_song_tab(reader: &mut UiDescriptionReader) {
    assert!(reader.click_place(&Focus::Corner, UiClickCount::Single), "Arrange shows its gear");
}

/// A track, a scene and a song renamed to each text: Arrange and the set's page show it as typed, and so does the set
/// saved and opened again.
#[test]
fn a_name_typed_is_shown_and_saved_as_typed() {
    let mut reader = UiDescriptionReader::new();
    let mut before = [TEST_TRACK, TEST_SCENE].map(str::to_string);
    for (typed, name) in typed_names() {
        let [track, scene] = before;
        let headers = [reader.track_header(&track), reader.scene_header(&scene)];
        for header in headers {
            assert!(reader.click_place(&header.expect("Arrange shows it"), UiClickCount::Single));
            reader.press(RENAME_KEY);
            answer_box(&mut reader, &typed, &name);
        }
        open_song_tab(&mut reader);
        assert!(reader.move_to(MSG_NAME_LABEL));
        reader.press(Key::Enter);
        answer_box(&mut reader, &typed, &name);
        assert_eq!(
            reader.value(MSG_ACTIVE_SONG_LABEL),
            Some(name.as_str()),
            "the song's name is shown"
        );
        reader.press(Key::Escape);
        let opened = saved_and_opened(&mut reader, NAMES_SET);
        for shown in [&reader, &opened] {
            assert!(shown.track_names().contains(&name), "the track's name shows {name:?}");
            assert!(shown.scene_names().contains(&name), "the scene's name shows {name:?}");
            assert_eq!(shown.window().session.document.current_song_name(), name);
        }
        before = [name.clone(), name];
    }
}

/// The box of a dialog, New Song's, takes each text as a name, and the song added is current.
#[test]
fn a_text_typed_in_a_dialog_is_taken_as_typed() {
    let mut reader = UiDescriptionReader::new();
    open_song_tab(&mut reader);
    for (typed, name) in typed_names() {
        let songs = reader.field_place(None, MSG_ACTIVE_SONG_LABEL);
        assert!(reader.click_place(&songs, UiClickCount::Single), "the songs are listed");
        assert!(reader.click_subwindow_row(MSG_WINDOW_NEW_SONG_ROW));
        assert_eq!(reader.subwindow_title(), Some(MSG_NEW_SONG_PROMPT));
        answer_box(&mut reader, &typed, &name);
        assert_eq!(reader.value(MSG_ACTIVE_SONG_LABEL), Some(name.as_str()));
    }
}

/// A song's Description, a text of several lines, holds each text with its line breaks.
#[test]
fn a_text_of_several_lines_is_shown_and_saved_as_typed() {
    let mut reader = UiDescriptionReader::new();
    open_song_tab(&mut reader);
    // A set's file reads parts of sixty as one number, here one too large for a computer to hold.
    let sixties = format!("1{}", ":00".repeat(LONGEST_LINE));
    let mut texts = typed_texts(VISIBLE_LINES, LONGEST_LINES);
    texts.push((sixties.clone(), sixties));
    for (typed, text) in texts {
        assert!(reader.move_to(MSG_DESCRIPTION_LABEL));
        reader.press(Key::Enter);
        answer_box(&mut reader, &typed, &text);
        assert_eq!(reader.value(MSG_DESCRIPTION_LABEL), Some(text.as_str()));
        let mut opened = saved_and_opened(&mut reader, LINES_SET);
        open_song_tab(&mut opened);
        assert_eq!(opened.value(MSG_DESCRIPTION_LABEL), Some(text.as_str()));
    }
}

/// The one number among the texts typed, which a field of numbers or lengths takes.
const TAKEN_NUMBER: i64 = 12;

/// Whether a text typed is the number a field of numbers or lengths takes.
fn is_taken_number(text: &str) -> bool {
    Rational::parse_whole(text) == Ok(TAKEN_NUMBER)
}

/// A field typed into with each text that is no value of its own, which is refused with a message, the value as it was.
fn assert_refuses(reader: &mut UiDescriptionReader, label: &str, is_value: fn(&str) -> bool) {
    assert!(reader.move_to(label), "{label} is shown");
    let before = reader.value(label).map(str::to_string);
    let others = [INVISIBLE_TEXT, "{number}", "1; 2", "1e9999"];
    for typed in MARKED_TEXTS.into_iter().chain(others).filter(|text| !is_value(text)) {
        reader.press(Key::Enter);
        assert!(reader.type_in_box(typed), "ENTER opens {label}'s box");
        reader.press(Key::Enter);
        let is_refused = reader.status().is_some_and(|status| status.is_refusal);
        assert!(is_refused, "{label} refuses {typed:?}");
        assert_eq!(reader.value(label), before.as_deref(), "{label} is as it was: {typed:?}");
    }
}

/// A number's box refuses a text that is no number, takes one with characters that show nothing among its digits, and
/// a number of too many digits changes nothing or takes the highest.
#[test]
fn a_text_that_is_no_number_is_refused_and_the_number_stays() {
    let mut reader = UiDescriptionReader::new();
    open_song_tab(&mut reader);
    assert_refuses(&mut reader, MSG_TEMPO_LABEL, is_taken_number);
    reader.press(Key::Enter);
    assert!(reader.type_in_box("9\u{0}6\u{200b}"));
    let (ninety_six, nine) = (96, 9);
    let digits_shown = ninety_six.to_string();
    assert_eq!(reader.box_text(), Some(digits_shown.as_str()));
    reader.press(Key::Enter);
    let shown = reader.value(MSG_TEMPO_LABEL).map(str::to_string);
    let is_the_number = shown.is_some_and(|value| value.starts_with(&digits_shown));
    assert!(is_the_number, "the digits are the number");
    reader.press(Key::Enter);
    let digits = nine.to_string().repeat(TOO_MANY);
    assert!(reader.type_in_box(&digits));
    assert_eq!(reader.box_text().map(str::len), Some(LONGEST_LINE), "the box holds a line");
    reader.press(Key::Enter);
    assert!(reader.value(MSG_TEMPO_LABEL).is_some_and(|value| value.len() < LONGEST_LINE));
}

/// A length's box, a ramp's Over, refuses a text that is no length.
#[test]
fn a_text_that_is_no_length_is_refused_and_the_length_stays() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_TEMPO_RAMPS_TAB, UiClickCount::Single));
    assert_refuses(&mut reader, MSG_OVER_RAMP_PART, is_taken_number);
}

/// A length of many digits is taken as the nearest simpler one, and the song it is in is exported.
#[test]
fn a_length_of_many_digits_is_taken_and_the_song_plays() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_TEMPO_RAMPS_TAB, UiClickCount::Single));
    let (three, many) = (3, 21);
    let near_a_third = format!("0.{}", three.to_string().repeat(many));
    let near_a_half = format!("{}/{}", i64::MAX / 2 + 1, i64::MAX);
    for (typed, shown) in [(near_a_third.as_str(), "1/3 bar"), (near_a_half.as_str(), "1/2 bar")] {
        assert!(reader.move_to(MSG_OVER_RAMP_PART));
        reader.press(Key::Enter);
        assert!(reader.type_in_box(typed), "ENTER opens the Over's box");
        reader.press(Key::Enter);
        assert_eq!(reader.value(MSG_OVER_RAMP_PART), Some(shown), "{typed} is taken");
        let kind = ExportKind::Multitrack;
        let folder = empty_folder(DIGITS_FOLDER, kind);
        export_into(&mut reader, kind, &folder);
        assert!(!files_in(&folder).is_empty(), "the song is exported with {typed}");
    }
}

/// A number typed as an Arp's Step is the time of the Step's list with that amount, 2 its 2 bars; a number the list
/// does not offer is refused with a message, the Step as it was.
#[test]
fn a_time_typed_is_the_listed_time_of_its_number_and_any_other_is_refused() {
    const LISTED: Rational = Rational::whole(2);
    const UNLISTED: Rational = Rational::from_lowest_terms(3, 8);
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let name = format!("{} {ADDED_GENERATOR}", generators::ARP);
    assert!(window.open(PageAddress::Item { mode: SidebarMode::Generators, name }));
    let mut reader = UiDescriptionReader::of(window);
    let (listed, unlisted) = (LISTED.to_string(), UNLISTED.to_string());
    assert!(reader.answer_field_with_text(MSG_STEP_LABEL, &listed), "the Arp has a Step");
    let two_bars = shown::bars(LISTED);
    assert_eq!(reader.value(MSG_STEP_LABEL), Some(two_bars.as_str()), "{listed} is the list's");
    assert!(reader.answer_field_with_text(MSG_STEP_LABEL, &unlisted));
    assert!(reader.status().is_some_and(|status| status.is_refusal), "{unlisted} is refused");
    assert_eq!(reader.value(MSG_STEP_LABEL), Some(two_bars.as_str()), "the Step is as it was");
}

/// The Patterns list's filter finds a pattern by each text it is renamed to, as typed, characters that show nothing
/// left out, in the set saved and opened again too; a text far too long finds nothing, and the filter's box takes no
/// more characters than the longest text of one line.
#[test]
fn a_text_typed_in_a_lists_filter_finds_the_name_that_holds_it() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    let mut before = PATTERN.to_string();
    for (typed, name) in typed_names().into_iter().filter(|(typed, _)| typed.len() < LONGEST_LINE) {
        assert!(reader.click(&before, UiClickCount::Single));
        reader.press(RENAME_KEY);
        answer_box(&mut reader, &typed, &name);
        let mut opened = saved_and_opened(&mut reader, FILTERED_SET);
        assert!(opened.click_mode("Patterns"));
        for shown in [&mut reader, &mut opened] {
            assert!(shown.type_in_filter(&typed));
            assert!(shown.sidebar_rows().contains(&name), "{typed:?} finds {name:?}");
            assert!(shown.type_in_filter(""));
        }
        before = name;
    }
    assert!(reader.type_in_filter(&letters(TOO_MANY)));
    assert!(!reader.sidebar_rows().contains(&before));
    let longest = reader.sidebar().map(|sidebar| sidebar.filter_longest as usize);
    assert_eq!(longest, Some(LONGEST_LINE));
}

/// A file named with marks in Save As is saved under that name and opens again; a name with a null character, and one
/// too long for a file, are refused with a message, and the set has no file.
#[test]
fn a_file_name_typed_in_save_as_is_the_files_name_or_is_refused() {
    let new_reader =
        || UiDescriptionReader::of(UiWindow::new(SetSession::new(fixtures::empty_set())));
    let mut reader = new_reader();
    let opened = saved_and_opened(&mut reader, MARKED_FILE);
    assert_eq!(opened.window().session.document.path(), Some(saved_path(MARKED_FILE).as_path()));
    for refused in [NULL_FILE.to_string(), letters(TOO_MANY)] {
        let mut reader = new_reader();
        save_as(&mut reader, &saved_path(&refused));
        assert_eq!(reader.subwindow_title(), Some(ERR_CANT_SAVE_TITLE));
        assert_eq!(reader.window().session.document.path(), None, "the set has no file");
    }
}

/// A pattern's Words hold each text a line each, as typed, in the set saved and opened again.
#[test]
fn a_patterns_words_are_saved_as_typed() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Patterns"));
    assert!(reader.click(PATTERN, UiClickCount::Double));
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single), "the pattern's page is shown");
    for (typed, text) in typed_texts(VISIBLE_LINES, LONGEST_LINES) {
        assert!(reader.move_to(MSG_WORDS_LABEL));
        reader.press(Key::Enter);
        answer_box(&mut reader, &typed, &text);
        assert_eq!(reader.value(MSG_WORDS_LABEL), Some(text.as_str()));
        let opened = saved_and_opened(&mut reader, WORDS_SET);
        let setlist = opened.window().session.document.setlist();
        let words = setlist.pattern(PATTERN).map(|pattern| pattern.get(&WORDS));
        assert_eq!(words, Some(text.lines().map(str::to_string).collect()));
    }
}

/// A Speech instrument's Preview words hold each text as typed, in the set saved and opened again.
#[test]
fn a_speech_instruments_preview_words_are_saved_as_typed() {
    let mut reader = on_speech();
    for (typed, text) in typed_texts(VISIBLE_LINES, LONGEST_LINES) {
        type_preview_words(&mut reader, &typed);
        assert!(!reader.is_subwindow_open(), "{typed:?} is taken");
        let opened = saved_and_opened(&mut reader, PREVIEW_SET);
        let setlist = opened.window().session.document.setlist();
        let instruments = setlist.sounding_instruments();
        let mut words = instruments.iter().map(|(_, instrument)| instrument.get(&PREVIEW_WORDS));
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        assert!(words.any(|words| words == lines), "an instrument says {text:?}");
    }
}

/// A text longer than its box takes today, as an older file may hold, opens whole, and ENTER in its box with nothing
/// typed changes nothing.
#[test]
fn a_longer_text_in_a_file_opens_whole_and_an_unchanged_box_leaves_it() {
    let longer = letters(TOO_MANY);
    let mut document = fixtures::empty_set();
    let name = document.current_song_name().to_string();
    document.change_set(|set| {
        let song = set.song_mut(&name).expect("the current song");
        song.set(&song::DESCRIPTION, Some(longer.clone())).expect("a song takes any text");
    });
    let file = saved_path(LONG_SET);
    document.save(&file).expect("the set saves");
    let mut reader = UiDescriptionReader::of(window_of(&file));
    open_song_tab(&mut reader);
    assert_eq!(reader.value(MSG_DESCRIPTION_LABEL), Some(longer.as_str()));
    assert!(reader.move_to(MSG_DESCRIPTION_LABEL));
    reader.press(Key::Enter);
    assert_eq!(reader.box_text(), Some(longer.as_str()), "the box opens on all of it");
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_DESCRIPTION_LABEL), Some(longer.as_str()));
    assert!(!reader.window().session.document.is_dirty(), "nothing is changed");
}

/// The file of a set writes plain words as they are, with no quotes round them.
#[test]
fn plain_words_are_written_without_quotes() {
    let mut reader = UiDescriptionReader::new();
    open_song_tab(&mut reader);
    assert!(reader.move_to(MSG_DESCRIPTION_LABEL));
    reader.press(Key::Enter);
    answer_box(&mut reader, PLAIN_WORDS, PLAIN_WORDS);
    let text = reader.window().session.document.file_text();
    let line = text.lines().find(|line| line.contains(PLAIN_WORDS)).expect("the words are saved");
    assert!(!line.contains(QUOTE), "{line}");
}
