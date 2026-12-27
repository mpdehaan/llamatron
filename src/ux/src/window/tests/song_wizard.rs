// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's page as a person uses it: opened by its button or its key, its fields filled in from the subgenre
//! until a person chooses, a choice given back to the subgenre, the song named, and Apply adding it to the set as one
//! undo step; ESC leaves the set as it was, asking first where something was chosen.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_document::history::History;
use llamatron_document::testing::fixtures::arena_rock;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::{SectionKindWords, SetSectionWords};
use llamatron_model::objects::choices::musician::GivingWay;
use llamatron_model::objects::choices::root_name::RootName;
use llamatron_model::objects::generators::constants::generators::OFTEN;
use llamatron_model::objects::generators::musician::{MSG_ACTIVITY_LABEL, MSG_GIVES_WAY_LABEL};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::constants::genres::{
    BLUES, POP, PUNK, SIXTIES_POP, SLOW_BLUES,
};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::trail::ARRANGE_PLACE;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_session::set_session::SetSession;
use llamatron_song_writing::choices::composition::CHORUS_STRUCTURE;
use llamatron_song_writing::choices::member::PLAYS;
use llamatron_song_writing::choices::{WizardChoices, KEY};
use llamatron_song_writing::chorus_methods::phrase_structures::PhraseStructure;
use llamatron_song_writing::genres::{presets_of, SUBGENRES};
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::labels::PageName;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{labels, messages, named, synths};

use crate::description::page::UiPageDescription;
use crate::testing::constants::{ADD_KEY, NEW_SONG, SONG_WIZARD_FOLDER, UNDO_KEY};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::band_tab::{go_to, GUITAR};
use crate::window::tests::import_midi::import_dialog;
use crate::window::tests::path::test_names::{PATTERN, PATTERN_PART};
use crate::window::tests::undoing_choices::{choose_last, every_field};
use crate::window::tests::{choose, new_song_address};
use crate::window::UiWindow;

/// The key that opens the song wizard wherever the cursor is.
pub(super) const SONG_WIZARD_KEY: Key = Key::Control('w');
/// The key that steps a value up, and the one that names what a page shows.
pub(super) const STEP_UP: Key = Key::Character(']');
pub(super) const STEP_DOWN: Key = Key::Character('[');
pub(super) const NAME_KEY: Key = Key::Character('n');
/// The song wizard's tabs, in their order.
pub(super) const TABS: [&str; 5] = [
    labels::MSG_WIZARD_GENRE_TAB,
    labels::MSG_WIZARD_FORM_TAB,
    labels::MSG_WIZARD_BAND_TAB,
    labels::MSG_WIZARD_COMPOSITION_TAB,
    labels::MSG_WIZARD_APPLY_TAB,
];
/// The line under the tempo of the style the wizard opens on.
const ARENA_ROCK_TEMPOS: &str = "Range: 110 to 145";
/// The seeds the tests of the wizard's songs name.
const SEEDS: [i64; 2] = [1, 17];
/// The tempo of the songs a set starts with.
const STARTING_TEMPO: i64 = 120;

/// The song wizard open on the tests' set.
pub(super) fn open_wizard() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.press(SONG_WIZARD_KEY);
    assert_eq!(reader.tab_titles(), TABS, "the wizard's page shows");
    reader
}

/// The wizard's tab of a title shown, by a click on it.
pub(super) fn show_tab(reader: &mut UiDescriptionReader, title: &str) {
    let tab = reader.tab_place(title);
    assert!(reader.click_place(&tab, UiClickCount::Single), "{title}");
    assert_eq!(reader.chosen_tab(), Some(title));
}

/// A click on the field of a label, the cursor put there.
fn click_field(reader: &mut UiDescriptionReader, label: &str) {
    let id = reader.field(label).and_then(|field| field.id().cloned());
    let field = Focus::Field(id.unwrap_or_else(|| panic!("the page shows {label}")));
    assert!(reader.click_place(&field, UiClickCount::Single), "{label}");
}

/// The rows of the picker a click on a field opens.
pub(super) fn open_picker(reader: &mut UiDescriptionReader, label: &str) -> Vec<String> {
    click_field(reader, label);
    reader.subwindow_rows()
}

/// What stands after a field's value to say where it comes from; none for a value of the song's own.
fn source(reader: &UiDescriptionReader, label: &str) -> Option<String> {
    reader.field(label).and_then(|field| field.source_text.clone())
}

pub(super) fn value(reader: &UiDescriptionReader, label: &str) -> String {
    reader.value(label).unwrap_or_else(|| panic!("the page shows {label}")).to_string()
}

fn song_names(reader: &UiDescriptionReader) -> Vec<String> {
    let setlist = reader.window().session.document.setlist();
    setlist.song_names().into_iter().map(str::to_string).collect()
}

pub(super) fn setlist(reader: &UiDescriptionReader) -> Setlist {
    reader.window().session.document.setlist().clone()
}

pub(super) fn is_on_arrange(reader: &UiDescriptionReader) -> bool {
    matches!(reader.page(), Some(UiPageDescription::Arrange(_)))
}

/// Tempo reached by the arrows, as it stands beside Genre, and made the song's own, one faster than the subgenre's.
pub(super) fn raise_tempo(reader: &mut UiDescriptionReader) {
    assert!(reader.move_to(labels::MSG_TEMPO_LABEL));
    reader.press(STEP_UP);
}

/// The Apply tab's button clicked.
pub(super) fn apply(reader: &mut UiDescriptionReader) {
    show_tab(reader, labels::MSG_WIZARD_APPLY_TAB);
    let buttons = reader.details().map(|details| details.buttons.clone()).unwrap_or_default();
    assert!(buttons.iter().any(|button| button.title == ActionTitle::APPLY), "{buttons:?}");
    reader.send(choose(Command::Apply));
}

/// The name of the song the wizard is filling in, as the path over its page shows it.
pub(super) fn named_song(reader: &UiDescriptionReader) -> String {
    reader.path_parts().pop().expect("the path names the page").name
}

/// The wizard's button in the top bar opens its page on Genre, one box of the genre, subgenre, scale, key and tempo, the
/// tempos the subgenre plays at under the tempo and no line under any other.
#[test]
fn the_song_wizards_button_opens_its_page_of_five_tabs_on_genre() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongWizard));
    assert_eq!(reader.tab_titles(), TABS);
    assert_eq!(reader.chosen_tab(), Some(labels::MSG_WIZARD_GENRE_TAB));
    let details = reader.details().expect("the wizard's page is shown");
    let mut columns = details.groups.iter().flat_map(|group| &group.columns);
    let column = columns.next().expect("the tab has a box");
    assert!(columns.next().is_none(), "the tab is one box");
    assert_eq!(column.heading.as_deref(), Some(labels::MSG_WIZARD_GENRE_HEADING));
    let shown = column.fields.iter().map(|field| (field.label.as_str(), field.remark.as_deref()));
    let expected = [
        (labels::MSG_GENRE_LABEL, None),
        (labels::MSG_SUBGENRE_LABEL, None),
        (labels::MSG_SCALE_LABEL, None),
        (labels::MSG_WIZARD_KEY_LABEL, None),
        (labels::MSG_TEMPO_LABEL, Some(ARENA_ROCK_TEMPOS)),
    ];
    assert_eq!(shown.collect::<Vec<_>>(), expected);
}

/// The song of the open wizard applied, and what each pattern of its tune plays in a chorus.
fn applied_tunes(reader: &mut UiDescriptionReader) -> Vec<String> {
    let before = setlist(reader);
    apply(reader);
    let set = setlist(reader);
    let is_new_tune = |name: &String| {
        let words = [MSG_WIZARD_TUNE_TRACK, SectionKindWords::CHORUS];
        words.iter().all(|word| name.contains(word)) && before.pattern(name).is_none()
    };
    let tunes = set.names_of(SetSectionWords::PATTERNS).into_iter().filter(is_new_tune);
    tunes.map(|name| format!("{:?}", set.pattern(&name))).collect()
}

/// Whether two songs have no pattern of their tunes in common, each having some.
fn are_other_tunes(one: &[String], other: &[String]) -> bool {
    !one.is_empty() && !other.is_empty() && one.iter().all(|tune| !other.contains(tune))
}

/// The label and the value of every setting on each tab of the wizard, without the rows that only describe the tunes,
/// and without the pre-chorus's, whose structure is one that fits the notes of the verse and the chorus.
fn settings_shown(reader: &mut UiDescriptionReader) -> Vec<(String, String)> {
    let pre_chorus = Some(labels::MSG_WIZARD_PRE_CHORUS_NODE.to_uppercase());
    let mut shown = Vec::new();
    for title in TABS {
        show_tab(reader, title);
        let page = reader.details().expect("the wizard's page is shown");
        let columns = page.groups.iter().flat_map(|group| &group.columns);
        let fields = columns
            .filter(|column| column.heading != pre_chorus)
            .flat_map(|column| &column.fields)
            .filter(|field| field.id().is_some());
        shown.extend(fields.map(|field| (field.label.clone(), field.value_text.clone())));
    }
    shown
}

/// A subgenre chosen by the lists of the Genre and Subgenre fields.
fn choose_subgenre(reader: &mut UiDescriptionReader, subgenre: &Subgenre) {
    show_tab(reader, labels::MSG_WIZARD_GENRE_TAB);
    let fields =
        [(labels::MSG_GENRE_LABEL, subgenre.genre), (labels::MSG_SUBGENRE_LABEL, subgenre.name)];
    for (label, name) in fields {
        if value(reader, label) != name {
            open_picker(reader, label);
            assert!(reader.click_subwindow_row(name), "{name}");
        }
    }
}

/// Every subgenre chosen in turn on one open page has tunes of its own: no two of the songs applied share one, though
/// some are written by the same method.
#[test]
fn every_subgenre_chosen_in_turn_on_one_page_has_other_tunes() {
    let mut heard: Vec<(&str, String)> = Vec::new();
    for (place, last) in SUBGENRES.iter().enumerate() {
        let mut reader = open_wizard();
        for subgenre in &SUBGENRES[..=place] {
            choose_subgenre(&mut reader, subgenre);
        }
        for tune in applied_tunes(&mut reader) {
            let other = heard.iter().find(|(name, had)| *name != last.name && *had == tune);
            assert!(other.is_none(), "{} plays a tune of {other:?}", last.name);
            heard.push((last.name, tune));
        }
    }
}

/// Undo after a change of subgenre gives back the song that was there.
#[test]
fn undo_after_a_change_of_subgenre_gives_the_same_song_back() {
    let mut untouched = open_wizard();
    apply(&mut untouched);

    let mut undone = open_wizard();
    open_picker(&mut undone, labels::MSG_GENRE_LABEL);
    assert!(undone.click_subwindow_row(POP));
    undone.press(UNDO_KEY);
    apply(&mut undone);
    assert_eq!(setlist(&undone), setlist(&untouched));
}

/// The wizard opened again on the same set, nothing applied before, shows the same settings and writes other tunes.
#[test]
fn a_second_opening_of_the_wizard_shows_the_same_settings_and_writes_other_tunes() {
    let mut reader = open_wizard();
    let settings = settings_shown(&mut reader);
    reader.press(Key::Escape);
    assert!(is_on_arrange(&reader), "nothing chosen, nothing asked");
    reader.press(SONG_WIZARD_KEY);
    assert_eq!(settings_shown(&mut reader), settings);

    let first = applied_tunes(&mut open_wizard());
    let second = applied_tunes(&mut reader);
    assert!(are_other_tunes(&first, &second), "a second opening writes the first's tunes");
}

/// The wizard opened again after Apply writes other tunes than the song applied.
#[test]
fn a_new_song_after_apply_has_other_tunes() {
    let mut reader = open_wizard();
    let first = applied_tunes(&mut reader);
    reader.press(SONG_WIZARD_KEY);
    let second = applied_tunes(&mut reader);
    assert!(are_other_tunes(&first, &second), "a second song has the first's tunes");
}

/// While the page is open its song stays: a changed tempo changes no note of the tunes, and a key changed and undone
/// gives the song that was there before it.
#[test]
fn a_change_of_one_setting_and_its_undo_leave_the_tunes_of_the_open_wizard() {
    let mut untouched = open_wizard();
    let tunes = applied_tunes(&mut untouched);

    let mut faster = open_wizard();
    raise_tempo(&mut faster);
    assert_eq!(applied_tunes(&mut faster), tunes);

    let mut undone = open_wizard();
    assert!(undone.move_to(labels::MSG_WIZARD_KEY_LABEL));
    let key = value(&undone, labels::MSG_WIZARD_KEY_LABEL);
    undone.press(STEP_UP);
    assert_ne!(value(&undone, labels::MSG_WIZARD_KEY_LABEL), key);
    undone.press(UNDO_KEY);
    assert_eq!(value(&undone, labels::MSG_WIZARD_KEY_LABEL), key);
    apply(&mut undone);
    assert_eq!(setlist(&undone), setlist(&untouched));
}

/// Every tab shows fields of its own: the Form tab the song's, Band and Composition a column for each player and tune.
#[test]
fn every_tab_of_the_wizard_shows_its_fields() {
    let mut reader = open_wizard();
    for title in TABS {
        show_tab(&mut reader, title);
        let fields = reader.details().map(|details| details.fields().count());
        assert!(fields.is_some_and(|count| count > 0), "{title} shows no field");
    }
}

/// `]` on Tempo makes the tempo the song's own, one faster, and Bksp gives it back to the subgenre.
#[test]
fn a_stepped_tempo_is_the_songs_own_until_bksp_gives_it_back_to_the_subgenre() {
    let mut reader = open_wizard();
    let tempo = labels::MSG_TEMPO_LABEL;
    let given = value(&reader, tempo);
    assert_eq!(source(&reader, tempo), None, "the subgenre's value is shown alone");
    raise_tempo(&mut reader);
    let raised = Rational::parse_whole::<i64>(&given).expect("the tempo is a number") + 1;
    assert_eq!((value(&reader, tempo), source(&reader, tempo)), (raised.to_string(), None));
    raise_tempo(&mut reader);
    reader.press(Key::Backspace);
    assert_eq!(value(&reader, tempo), given);
}

/// How a player gives way to the tune is on its panel of the Band tab as the subgenre states it, until a person chooses,
/// and choosing the subgenre's again in the picker gives it back.
#[test]
fn how_a_player_gives_way_comes_from_the_subgenre_until_it_is_chosen() {
    let mut reader = open_wizard();
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    let label = MSG_GIVES_WAY_LABEL;
    go_to(&mut reader, GUITAR, label);
    let given = value(&reader, label);
    open_picker(&mut reader, label);
    assert!(reader.click_subwindow_row(GivingWay::Often.word()));
    assert_eq!(value(&reader, label), OFTEN);
    open_picker(&mut reader, label);
    assert!(reader.click_subwindow_row(&given));
    assert_eq!((value(&reader, label), source(&reader, label)), (given, None));
}

/// A key picked is the song's own, and the subgenre's key picked again gives it back, each key once in the list and at
/// its place whichever is chosen.
#[test]
fn a_picked_key_is_given_back_to_the_subgenre_by_picking_its_key() {
    let mut reader = open_wizard();
    let key = labels::MSG_WIZARD_KEY_LABEL;
    let given = value(&reader, key);
    let rows = open_picker(&mut reader, key);
    assert_eq!(reader.list_cursor().as_ref(), Some(&given), "the list opens on the key shown");
    let picked = rows.iter().find(|row| **row != given).expect("another key").clone();
    assert!(reader.click_subwindow_row(&picked));
    assert_eq!(value(&reader, key), picked);
    assert_eq!(open_picker(&mut reader, key), rows, "each key stays at its place");
    assert!(reader.click_subwindow_row(&given));
    assert_eq!((value(&reader, key), source(&reader, key)), (given, None));
    assert_eq!(open_picker(&mut reader, key), rows);
}

/// Every field of the wizard on each of its tabs, by its label and its value, a genre chosen first.
fn fields_of_genre(reader: &mut UiDescriptionReader, genre: &str) -> Vec<(String, String)> {
    open_picker(reader, labels::MSG_GENRE_LABEL);
    assert!(reader.click_subwindow_row(genre));
    let mut shown = Vec::new();
    for title in TABS {
        show_tab(reader, title);
        let page = reader.details().expect("the wizard's page is shown");
        shown.extend(page.fields().map(|field| (field.label.clone(), field.value_text.clone())));
    }
    shown
}

/// Another subgenre fills every field with its own values, those a person changed included.
#[test]
fn another_subgenre_changes_the_fields_a_person_changed_too() {
    let mut changed = open_wizard();
    raise_tempo(&mut changed);
    show_tab(&mut changed, labels::MSG_WIZARD_FORM_TAB);
    open_picker(&mut changed, labels::MSG_WIZARD_ENERGY_CURVE_LABEL);
    assert!(changed.click_subwindow_row(labels::MSG_WIZARD_ENERGY_CURVE_TWO_DROPS));
    show_tab(&mut changed, labels::MSG_WIZARD_BAND_TAB);
    go_to(&mut changed, GUITAR, MSG_GIVES_WAY_LABEL);
    open_picker(&mut changed, MSG_GIVES_WAY_LABEL);
    assert!(changed.click_subwindow_row(GivingWay::Often.word()));
    show_tab(&mut changed, labels::MSG_WIZARD_GENRE_TAB);
    let untouched = fields_of_genre(&mut open_wizard(), BLUES);
    assert_eq!(fields_of_genre(&mut changed, BLUES), untouched);
}

/// The strengths of a contrast are listed from least to most, each once, the subgenre's under the cursor as the list
/// opens; the brackets step in the list's order, whichever is the subgenre's.
#[test]
fn note_density_lists_the_subgenres_strength_at_its_own_place() {
    let mut reader = open_wizard();
    show_tab(&mut reader, labels::MSG_WIZARD_FORM_TAB);
    let label = labels::MSG_WIZARD_NOTE_DENSITY_LABEL;
    let (none, low) = (labels::MSG_WIZARD_STRENGTH_NONE, labels::MSG_WIZARD_STRENGTH_LOW);
    let (medium, high) = (labels::MSG_WIZARD_STRENGTH_MEDIUM, labels::MSG_WIZARD_STRENGTH_HIGH);
    let listed = [none, low, medium, high];
    assert_eq!(open_picker(&mut reader, label), listed);
    assert_eq!(reader.list_cursor().as_deref(), Some(medium));
    reader.press(Key::Escape);
    let steps = [(STEP_UP, high), (STEP_DOWN, medium), (STEP_DOWN, low), (STEP_DOWN, none)];
    for (key, strength) in steps {
        assert!(reader.move_to(label));
        reader.press(key);
        assert_eq!((value(&reader, label), source(&reader, label)), (strength.into(), None));
        assert_eq!(open_picker(&mut reader, label), listed);
        reader.press(Key::Escape);
    }
}

/// Another genre shows its first subgenre and gives every choice back.
#[test]
fn another_genre_shows_its_first_subgenre_and_gives_every_choice_back() {
    let mut reader = open_wizard();
    raise_tempo(&mut reader);
    open_picker(&mut reader, labels::MSG_GENRE_LABEL);
    assert!(reader.click_subwindow_row(BLUES));
    assert_eq!(value(&reader, labels::MSG_GENRE_LABEL), BLUES);
    assert_eq!(value(&reader, labels::MSG_SUBGENRE_LABEL), SLOW_BLUES);
    let mut untouched = open_wizard();
    open_picker(&mut untouched, labels::MSG_GENRE_LABEL);
    assert!(untouched.click_subwindow_row(BLUES));
    let tempo = labels::MSG_TEMPO_LABEL;
    assert_eq!(value(&reader, tempo), value(&untouched, tempo), "the raised tempo is given back");
}

/// Another subgenre chosen once a tempo, an energy curve, a section, a section's bars and a player's part are a person's
/// own shows on every tab what a new song of that subgenre shows, none of those choices left.
#[test]
fn another_subgenre_changes_every_field_those_a_person_changed_with_them() {
    let mut reader = open_wizard();
    raise_tempo(&mut reader);
    show_tab(&mut reader, labels::MSG_WIZARD_FORM_TAB);
    choose_last(&mut reader, labels::MSG_WIZARD_ENERGY_CURVE_LABEL);
    reader.press(ADD_KEY);
    click_field(&mut reader, labels::MSG_WIZARD_BARS_LABEL);
    reader.press(STEP_UP);
    show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
    assert!(reader.click_tab_item(GUITAR));
    choose_last(&mut reader, MSG_ACTIVITY_LABEL);
    let changed = every_field(&mut reader);
    let mut new = open_wizard();
    assert_ne!(changed, every_field(&mut new));
    for wizard in [&mut reader, &mut new] {
        show_tab(wizard, labels::MSG_WIZARD_GENRE_TAB);
        open_picker(wizard, labels::MSG_SUBGENRE_LABEL);
        assert!(wizard.click_subwindow_row(PUNK));
    }
    assert_eq!(every_field(&mut reader), every_field(&mut new));
}

/// The genres, fewer than are searched, open with no search line, and a genre's name typed there chooses nothing.
#[test]
fn the_genres_are_too_few_to_be_searched_by_typing() {
    let mut reader = open_wizard();
    let genre = value(&reader, labels::MSG_GENRE_LABEL);
    let genres = open_picker(&mut reader, labels::MSG_GENRE_LABEL);
    assert!(reader.search_line().is_none(), "{genres:?}");
    for letter in BLUES.to_lowercase().chars() {
        reader.press(Key::Character(letter));
    }
    assert_eq!(reader.subwindow_rows(), genres);
    reader.press(Key::Escape);
    assert_eq!(value(&reader, labels::MSG_GENRE_LABEL), genre);
}

/// The genre or the subgenre shown, picked again or cleared with `Bksp`, leaves every choice as it was.
#[test]
fn the_genre_and_subgenre_shown_chosen_again_or_cleared_leave_every_choice() {
    for label in [labels::MSG_GENRE_LABEL, labels::MSG_SUBGENRE_LABEL] {
        let mut reader = open_wizard();
        raise_tempo(&mut reader);
        let (shown, tempo) = (value(&reader, label), value(&reader, labels::MSG_TEMPO_LABEL));
        open_picker(&mut reader, label);
        assert!(reader.click_subwindow_row(&shown));
        assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), tempo, "{label} picked again");
        reader.press(Key::Backspace);
        assert_eq!(value(&reader, label), shown);
        assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), tempo, "{label} cleared");
    }
}

/// `Bksp` on a subgenre that is not its genre's first gives the first back and starts every choice again, as choosing it
/// does.
#[test]
fn bksp_on_another_subgenre_gives_the_first_back_and_starts_the_choices_again() {
    let mut reader = open_wizard();
    let first = value(&reader, labels::MSG_SUBGENRE_LABEL);
    let tempo = value(&reader, labels::MSG_TEMPO_LABEL);
    open_picker(&mut reader, labels::MSG_SUBGENRE_LABEL);
    assert!(reader.click_subwindow_row(PUNK));
    raise_tempo(&mut reader);
    click_field(&mut reader, labels::MSG_SUBGENRE_LABEL);
    reader.press(Key::Escape);
    reader.press(Key::Backspace);
    assert_eq!(value(&reader, labels::MSG_SUBGENRE_LABEL), first);
    assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), tempo);
}

/// N asks for the song's name on every tab, the tab staying shown, and the name typed is the one the path over the page
/// and the Apply tab show.
#[test]
fn n_asks_for_the_songs_name_on_every_tab() {
    for (place, title) in TABS.into_iter().enumerate() {
        let mut reader = open_wizard();
        let name = format!("{NEW_SONG} {place}");
        show_tab(&mut reader, title);
        reader.press(NAME_KEY);
        assert_eq!(reader.subwindow_title(), Some(messages::MSG_NEW_SONG_PROMPT), "{title}");
        assert!(reader.type_in_box(&name));
        reader.press(Key::Enter);
        assert_eq!(reader.chosen_tab(), Some(title));
        assert_eq!(named_song(&reader), name, "typed on {title}");
        show_tab(&mut reader, labels::MSG_WIZARD_APPLY_TAB);
        assert_eq!(value(&reader, labels::MSG_WIZARD_SONG_LABEL), name, "typed on {title}");
    }
}

/// A name a song of the set has, and no name at all, are refused, the song's name left as it was.
#[test]
fn a_name_the_set_has_and_an_empty_one_are_refused() {
    let mut reader = open_wizard();
    let taken = song_names(&reader)[0].clone();
    for own_name in [None, Some(NEW_SONG)] {
        if let Some(name) = own_name {
            type_name(&mut reader, name);
            assert_eq!(named_song(&reader), name);
        }
        let given = named_song(&reader);
        for refused in [taken.as_str(), ""] {
            type_name(&mut reader, refused);
            assert!(reader.status().is_some_and(|status| status.is_refusal), "{refused:?}");
            assert_eq!(named_song(&reader), given, "{refused:?}");
        }
    }
}

/// A name typed for the song in the box N opens, and ENTER.
fn type_name(reader: &mut UiDescriptionReader, name: &str) {
    reader.press(NAME_KEY);
    assert!(reader.type_in_box(name));
    reader.press(Key::Enter);
}

/// The Apply tab sums the song up in one box of its name, genre, key, tempo and length, and shows neither the band nor
/// the form, which have tabs of their own.
#[test]
fn the_apply_tab_shows_the_song_alone_in_five_lines() {
    let mut reader = open_wizard();
    show_tab(&mut reader, labels::MSG_WIZARD_APPLY_TAB);
    let details = reader.details().expect("the wizard's page is shown");
    let columns: Vec<_> = details.groups.iter().flat_map(|group| &group.columns).collect();
    let headings: Vec<_> = columns.iter().map(|column| column.heading.as_deref()).collect();
    assert_eq!(headings, [Some(labels::MSG_WIZARD_SONG_HEADING)]);
    let fields = columns.iter().flat_map(|column| &column.fields);
    let shown: Vec<&str> = fields.map(|field| field.label.as_str()).collect();
    let expected = [
        labels::MSG_WIZARD_SONG_LABEL,
        labels::MSG_GENRE_LABEL,
        labels::MSG_WIZARD_KEY_LABEL,
        labels::MSG_TEMPO_LABEL,
        labels::MSG_WIZARD_LENGTH_LABEL,
    ];
    assert_eq!(shown, expected);
}

/// Apply adds one song, current on Arrange, and says so; the set is unsaved from then on, and one undo removes the song.
#[test]
fn apply_adds_one_song_as_one_undo_step_and_shows_it_on_arrange() {
    let mut reader = open_wizard();
    raise_tempo(&mut reader);
    let (before, songs) = (setlist(&reader), song_names(&reader));
    let name = named_song(&reader);
    assert!(!reader.window().session.document.is_dirty(), "a choice changes nothing in the set");
    apply(&mut reader);
    assert!(is_on_arrange(&reader));
    assert_eq!(song_names(&reader), [songs, vec![name.clone()]].concat());
    assert_eq!(reader.window().session.document.current_song_name(), name);
    let said = named(messages::MSG_WIZARD_SONG_ADDED, &[(fill::NAME, name.as_str().into())]);
    assert_eq!(reader.status().map(|status| status.text.clone()), Some(said));
    assert!(reader.window().session.document.is_dirty());
    reader.press(UNDO_KEY);
    assert_eq!(setlist(&reader), before, "one undo takes the song out");
}

/// ESC closes a wizard nothing was chosen in at once, and the set is as it was.
#[test]
fn esc_closes_an_untouched_wizard_with_the_set_unchanged() {
    let mut reader = open_wizard();
    let before = setlist(&reader);
    while reader.chosen_tab().is_some() && !reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
    assert!(!reader.is_subwindow_open(), "nothing is asked");
    assert!(is_on_arrange(&reader));
    assert_eq!(setlist(&reader), before);
}

/// ESC on a wizard with choices asks first: NO leaves it open with its choices, YES closes it with the set unchanged.
#[test]
fn esc_asks_before_closing_a_wizard_with_choices() {
    let mut reader = open_wizard();
    raise_tempo(&mut reader);
    let (before, chosen) = (setlist(&reader), value(&reader, labels::MSG_TEMPO_LABEL));
    reader.press(Key::Escape);
    assert_eq!(reader.subwindow_title(), Some(messages::MSG_WIZARD_CLOSE_QUESTION));
    reader.press(Key::Escape);
    assert!(!reader.is_subwindow_open());
    assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), chosen, "NO leaves the choices");
    reader.press(Key::Escape);
    assert_eq!(reader.subwindow_title(), Some(messages::MSG_WIZARD_CLOSE_QUESTION));
    reader.press(Key::Enter);
    assert!(is_on_arrange(&reader));
    assert_eq!(setlist(&reader), before);
}

/// A wizard with choices opened over the set's page.
fn wizard_over_a_page() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SetSettings));
    reader.press(SONG_WIZARD_KEY);
    raise_tempo(&mut reader);
    reader
}

/// The same with a pattern's page opened over the wizard.
fn wizard_between_pages() -> UiDescriptionReader {
    let mut reader = wizard_over_a_page();
    assert!(reader.click_mode(PageName::PATTERNS));
    assert!(reader.click(PATTERN, UiClickCount::Double));
    assert_eq!(reader.caption().as_deref(), Some(PATTERN_PART));
    reader
}

/// A way a person leaves the wizard for a page under it.
#[derive(Clone, Copy, Debug)]
enum UiWayOut {
    BackToArrange,
    /// A click on the path's part at a place, Arrange's at the first.
    PathPart(usize),
}

impl UiWayOut {
    /// Go that way; the place among the pages open of the page asked for.
    fn take(self, reader: &mut UiDescriptionReader) -> usize {
        match self {
            UiWayOut::BackToArrange => {
                reader.send(choose(Command::BackToArrange));
                ARRANGE_PLACE
            }
            UiWayOut::PathPart(at) => {
                let name = reader.path_parts()[at].name.clone();
                assert!(reader.click_path_part(&name), "the path shows {name}");
                at
            }
        }
    }
}

/// Back to Arrange, and a click on each part of the path under a wizard with choices, ask before it closes, its pages
/// all as they were while the question stands: NO leaves every page open, those over the wizard too, and YES shows the
/// page asked for.
#[test]
fn leaving_a_wizard_with_choices_for_a_page_under_it_shows_that_page_only_once_answered_yes() {
    let ways = [UiWayOut::BackToArrange, UiWayOut::PathPart(0), UiWayOut::PathPart(1)];
    let left_from = ways
        .into_iter()
        .flat_map(|way| [wizard_over_a_page(), wizard_between_pages()].map(|reader| (way, reader)));
    for (way, mut reader) in left_from {
        let open = reader.path();
        way.take(&mut reader);
        assert_eq!(reader.subwindow_title(), Some(messages::MSG_WIZARD_CLOSE_QUESTION));
        assert_eq!(reader.path(), open, "{way:?}: the pages stay while the question stands");
        reader.press(Key::Escape);
        assert!(!reader.is_subwindow_open());
        assert_eq!(reader.path(), open, "{way:?}: NO leaves every page open");
        let place = way.take(&mut reader);
        reader.press(Key::Enter);
        assert_eq!(reader.path(), open[..=place], "{way:?}: YES shows the page asked for");
    }
}

/// ESC on a wizard with choices opened over another page asks, and YES shows that page.
#[test]
fn esc_answered_yes_shows_the_page_the_wizard_was_opened_over() {
    let mut reader = wizard_over_a_page();
    let open = reader.path();
    reader.press(Key::Escape);
    assert_eq!(reader.subwindow_title(), Some(messages::MSG_WIZARD_CLOSE_QUESTION));
    reader.press(Key::Enter);
    assert_eq!(reader.path(), open[..=1]);
}

/// Ctrl+W starts a new song where the page open is of another object a person fills in, such as a MIDI file's import.
#[test]
fn the_wizards_key_starts_a_song_over_another_kind_of_page_filled_in() {
    let import = import_dialog(SONG_WIZARD_FOLDER);
    let Some(OpenDialog::Settings(dialog)) = import.window().session.dialog() else {
        panic!("the import's dialog is open");
    };
    let mut window = test_window();
    assert!(window.open(PageAddress::Pending(History::new(dialog.object().clone()))));
    let mut reader = UiDescriptionReader::of(window);
    reader.press(SONG_WIZARD_KEY);
    assert_eq!(reader.tab_titles(), TABS);
}

/// Ctrl+W over another page opened from the wizard shows the same wizard again, its choices as they were.
#[test]
fn the_wizards_key_brings_back_the_wizard_already_open() {
    let mut reader = open_wizard();
    raise_tempo(&mut reader);
    let chosen = value(&reader, labels::MSG_TEMPO_LABEL);
    reader.send(choose(Command::SetSettings));
    assert_ne!(reader.tab_titles(), TABS, "the set's page is over the wizard");
    reader.press(SONG_WIZARD_KEY);
    assert_eq!(reader.tab_titles(), TABS);
    assert_eq!(value(&reader, labels::MSG_TEMPO_LABEL), chosen);
}

/// A set of so many songs, saved nowhere.
pub(super) fn set_of_songs(count: i64) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    for number in 1..=count {
        set.add_song(&format!("{NEW_SONG} {number}"), STARTING_TEMPO).expect("the song is added");
    }
    set
}

/// The song wizard open on a set, on a new song of some choices.
pub(super) fn wizard_on(choices: &WizardChoices, set: &Setlist) -> UiDescriptionReader {
    let mut window = UiWindow::new(SetSession::new(Document::new(set.clone(), None)));
    assert!(window.open(new_song_address(choices.clone())));
    UiDescriptionReader::of(window)
}

/// The song wizard open on a set, on a new song of arena rock written from a seed.
pub(super) fn wizard_at(seed: i64, set: &Setlist) -> UiDescriptionReader {
    wizard_on(&WizardChoices::new(arena_rock(), seed), set)
}

/// Holds that the song Apply adds to a set is the one the wizard's writer makes from the choices given.
pub(super) fn assert_applies(
    mut reader: UiDescriptionReader,
    set: &Setlist,
    choices: &WizardChoices,
) {
    let name = named_song(&reader);
    apply(&mut reader);
    let written = make_song(set, choices, &name);
    assert_eq!(setlist(&reader), written.expect("the song is written"), "{name}");
}

/// The song Apply adds is the one the wizard's writer makes from the same choices, at each seed its own tests name.
#[test]
fn the_song_applied_is_the_one_written_from_the_same_choices() {
    for seed in SEEDS {
        let set = set_of_songs(1);
        assert_applies(wizard_at(seed, &set), &set, &WizardChoices::new(arena_rock(), seed));
    }
}

/// The same after a person changed the key by `]`, a player by Space and the chorus's line plan by its picker, at each
/// seed: the song applied is the one written from those choices.
#[test]
fn the_song_applied_after_changes_by_keys_and_clicks_is_the_one_written_from_them() {
    let subgenre = presets_of(POP, SIXTIES_POP).expect("the wizard writes sixties pop");
    let left_out = 0;
    let (player, chorus) =
        (subgenre.players[left_out].track, labels::MSG_WIZARD_CHORUS_NODE.to_uppercase());
    for seed in SEEDS {
        let set = set_of_songs(1);
        let mut choices = WizardChoices::new(subgenre, seed);
        let mut reader = wizard_on(&choices, &set);
        assert!(reader.move_to(labels::MSG_WIZARD_KEY_LABEL));
        reader.press(STEP_UP);
        let key = RootName::from_word(&value(&reader, labels::MSG_WIZARD_KEY_LABEL));
        assert!(choices.set(&KEY, Some(key.expect("the field shows a key"))).is_ok());

        show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
        assert!(reader.click_tab_item(&player.to_uppercase()));
        assert!(reader.move_to(synths::MSG_PLAYS_LABEL));
        reader.press(Key::Space);
        let member = choices.player_mut(left_out).expect("the band has the player");
        assert!(member.set(&PLAYS, Some(false)).is_ok());

        show_tab(&mut reader, labels::MSG_WIZARD_COMPOSITION_TAB);
        let plan = reader.field_place(Some(&chorus), labels::MSG_WIZARD_PHRASE_STRUCTURE_LABEL);
        assert!(reader.click_place(&plan, UiClickCount::Single));
        assert!(reader.click_subwindow_row(labels::MSG_WIZARD_STRUCTURE_AABB));
        let composition = choices.composition_mut();
        assert!(composition.set(&CHORUS_STRUCTURE, Some(PhraseStructure::Aabb)).is_ok());

        assert_applies(reader, &set, &choices);
    }
}
