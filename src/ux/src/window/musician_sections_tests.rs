// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Musician's table of sections as a person uses it: a row for each kind of section the song's scenes are or the
//! Musician names, none where there is no such kind; Space on Plays stops it playing there, as one undo step, Played
//! then standing fixed under its mark; `]` on Played steps how it plays there. The tests' set's scenes are of no kind.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::musician_section::MusicianSectionRef;
use llamatron_model::addresses::SceneRef;
use llamatron_model::objects::choices::musician::SectionForm;
use llamatron_model::objects::choices::scene_section::SceneSection;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::musician::{self, MusicianSection, PLAYED, PLAYS};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::scene::SECTION;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::marks;

use crate::description::details::{UiFieldControl, UiFieldTable};
use crate::testing::constants::{ADDED_GENERATOR, TEST_SET};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::UiWindow;

/// The kind of section the tests' first scene is made.
const SCENE_KIND: SceneSection = SceneSection::Verse;
/// The scene the tests make of that kind: the song's first.
const KIND_SCENE: usize = 0;
const UNDO_KEY: Key = Key::Control('z');

/// The name of the Musician generator the tests edit.
fn musician_name() -> String {
    format!("{} {ADDED_GENERATOR}", generators::MUSICIAN)
}

/// What the tests' set is given before its page opens.
#[derive(Clone, Copy, PartialEq, Eq)]
enum UiSectionsSetup {
    /// Nothing more.
    Plain,
    /// The song's first scene is made of the tests' kind.
    SceneOfKind,
    /// The Musician names the tests' kind, sitting out there, and no scene is of it.
    MusicianNamesKind,
}

/// A reader on the page of a Musician generator, with every kind of generator added to the tests' set, as set up.
fn on_musician_page(setup: UiSectionsSetup) -> UiDescriptionReader {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut document = with_every_generator(document);
    if setup == UiSectionsSetup::SceneOfKind {
        let kind = Some(Data::text(SCENE_KIND.word()));
        let scene = SceneRef { index: KIND_SCENE };
        let made = document.change_whole_set(|scope, _| scene.write(scope, SECTION.id(), kind));
        made.expect("the scene takes its kind");
    }
    if setup == UiSectionsSetup::MusicianNamesKind {
        let section = MusicianSectionRef { musician: musician_address(), kind: SCENE_KIND };
        let off = Some(Data::Bool(false));
        let named = document.change_whole_set(|scope, _| section.write(scope, PLAYS.id(), off));
        named.expect("the Musician names the kind");
    }
    document.record_edit();
    let mut window = UiWindow::new(SetSession::new(document));
    let address = PageAddress::Item { mode: SidebarMode::Generators, name: musician_name() };
    assert!(window.open(address), "the Musician's page opens");
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    reader
}

/// Where the Musician the tests edit is.
fn musician_address() -> GeneratorAddress {
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.name == generators::MUSICIAN);
    let section = entry.expect("a Musician kind").section;
    GeneratorAddress::Named { section, name: musician_name() }
}

/// The Musician's section of the tests' kind, as the set holds it.
fn held_section(reader: &UiDescriptionReader) -> MusicianSection {
    let settings = musician_address().settings(reader.window().session.document.scope());
    musician::section(&settings.expect("the Musician"), SCENE_KIND.word())
}

/// Whether the Plays toggle of the table's first row shows on; None where it shows no toggle.
fn plays_is_on(reader: &UiDescriptionReader) -> Option<bool> {
    match reader.field(PLAYS.label())?.control {
        UiFieldControl::Toggle { is_on } => Some(is_on),
        _ => None,
    }
}

fn table(reader: &UiDescriptionReader) -> Option<UiFieldTable> {
    reader.details().and_then(|page| page.table.clone())
}

#[test]
fn a_musicians_table_has_a_row_for_each_kind_of_section_the_songs_scenes_are() {
    let reader = on_musician_page(UiSectionsSetup::SceneOfKind);
    let shown = table(&reader).expect("the table of sections");
    let kinds: Vec<&str> = shown.rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(kinds, [SCENE_KIND.word()]);
    let headings: Vec<&str> = shown.columns.iter().map(|column| column.title.as_str()).collect();
    assert_eq!(headings, [PLAYS.label(), PLAYED.label()]);
    assert_eq!(plays_is_on(&reader), Some(true));
    assert_eq!(reader.value(PLAYED.label()), Some(SectionForm::Whole.word()));
}

#[test]
fn a_musicians_page_shows_no_table_where_no_scene_is_of_a_kind() {
    let reader = on_musician_page(UiSectionsSetup::Plain);
    assert!(table(&reader).is_none(), "no table of sections");
    assert!(reader.field(musician::MSG_SECTIONS_CAPTION).is_none(), "no field of the sections");
}

#[test]
fn space_on_plays_stops_the_musician_playing_there_and_played_stands_under_its_mark() {
    let mut reader = on_musician_page(UiSectionsSetup::SceneOfKind);
    assert!(reader.move_to(PLAYS.label()), "the cursor reaches Plays");
    reader.press(Key::Space);
    assert!(!held_section(&reader).get(&PLAYS), "it no longer plays there");
    assert_eq!(reader.value(PLAYED.label()), Some(marks::MSG_SITS_OUT_SHOWN));
    reader.press(UNDO_KEY);
    assert!(held_section(&reader).get(&PLAYS), "one undo step plays there again");
}

#[test]
fn a_kind_the_musician_names_has_its_row_where_no_scene_is_of_it() {
    let reader = on_musician_page(UiSectionsSetup::MusicianNamesKind);
    let shown = table(&reader).expect("the table of sections");
    let kinds: Vec<&str> = shown.rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(kinds, [SCENE_KIND.word()]);
    assert_eq!(plays_is_on(&reader), Some(false));
}

#[test]
fn a_bracket_on_played_steps_how_the_musician_plays_there() {
    let mut reader = on_musician_page(UiSectionsSetup::SceneOfKind);
    assert!(reader.move_to(PLAYED.label()), "the cursor reaches Played");
    reader.press(Key::Character(']'));
    assert_eq!(held_section(&reader).get(&PLAYED), SectionForm::Softer);
    assert_eq!(reader.value(PLAYED.label()), Some(SectionForm::Softer.word()));
}

#[test]
fn up_from_the_tables_first_row_reaches_the_settings_above_and_down_comes_back() {
    let mut reader = on_musician_page(UiSectionsSetup::SceneOfKind);
    assert!(reader.move_to(PLAYS.label()), "the cursor reaches Plays");
    let on_plays = reader.cursor();
    reader.press(Key::Up);
    let above = reader.cursor();
    assert!(matches!(above, Some(Focus::Field(_))) && above != on_plays, "{above:?}");
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), on_plays);
}
