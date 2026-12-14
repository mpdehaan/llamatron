// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `Bksp` on a field returns its setting to what it plays when left out, on every page drawn from an object's rows: a
//! walk down each page's fields, on the pages each step brings to the shared builder.

use llamatron_model::file::constants::file_format::SectionKindWords;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_screen_reader::interface::LegendKey;
use llamatron_screen_reader::reader::{go_down_to, go_to, press, turn_to_tab, Screen};
use llamatron_session::document::list_edits::generator_label;
use llamatron_session::document::Document;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec::DRUMS;
use llamatron_synthesis::synth::oscillators::kit::text::MSG_KIT_VOICE_NAMES;

use crate::keybindings::{
    ChoiceDialog, FieldPage, GeneratorsPage, InstrumentEditor, KitGrid, MainPage, TrackEditor,
    TreeView, ValueField,
};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::page_core::app::TrackSide;
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::prelude::*;
use crate::testing::scenarios::Scenario;
use crate::testing::sets::read_set;
use crate::testing::test_names::{LEAD, ONE};

/// Whether the footer shows `Bksp`, whatever word it gives beside it.
fn shows_bksp(tracker: &Tracker) -> bool {
    let label = ValueField::CLEAR.label();
    Screen::of(tracker).legend().iter().any(|line| line.contains(label))
}

/// The row the cursor is on, as drawn: its label and its value.
fn cursor_row(tracker: &Tracker) -> Option<String> {
    Screen::of(tracker).cursor_row().map(str::to_string)
}

/// Whether a row is a closed section's heading, its fields hidden under it.
fn is_closed_heading(row: &str) -> bool {
    row.split_whitespace().nth(1) == Some(marks::MSG_SECTION_CLOSED_MARK)
}

/// Walks down a page's fields, opening each closed section; on each, `Bksp` (where the footer offers it) leaves the
/// setting out, and once a step gives the field a value of its own the footer offers `Bksp`, which shows the left-out
/// value again. Gives how many fields it checked.
fn checked_fields(mut tracker: Tracker) -> usize {
    let mut seen = Vec::new();
    let mut checked = 0;
    if cursor_row(&tracker).is_none() {
        tracker.press(keys::DOWN);
    }
    while let Some(row) = cursor_row(&tracker).filter(|row| !seen.contains(row)) {
        if is_closed_heading(&row) {
            press(&mut tracker, &TreeView::OPEN);
        }
        seen.push(row);
        if shows_bksp(&tracker) {
            press(&mut tracker, &ValueField::CLEAR);
        }
        let left_out = cursor_row(&tracker);
        press(&mut tracker, &ValueField::MORE);
        if cursor_row(&tracker) != left_out && shows_bksp(&tracker) {
            press(&mut tracker, &ValueField::CLEAR);
            assert_eq!(cursor_row(&tracker), left_out);
            checked += 1;
        }
        seen.extend(cursor_row(&tracker));
        tracker.press(keys::DOWN);
    }
    checked
}

/// The instrument page's Kit tab, opened from a kit pattern, the cursor on its first voice's settings.
fn kit_tab() -> Tracker {
    let mut tracker = Scenario::KITS.on_clip_pattern(SectionKindWords::VERSE, DRUMS);
    press(&mut tracker, &KitGrid::INSTRUMENT);
    tracker.process_requests();
    let first_voice = MSG_KIT_VOICE_NAMES[0];
    go_down_to(&mut tracker, first_voice);
    tracker.press(keys::RIGHT);
    tracker
}

/// The Draws page, its first draw opened.
fn first_draw() -> Tracker {
    let mut tracker = Scenario::ONE_DRAW_STEPPING.on_draws();
    press(&mut tracker, &FieldPage::ENTER);
    tracker
}

/// The instrument page's Settings tab, opened from its track's page.
fn instrument_settings() -> Tracker {
    let mut tracker = Scenario::ONE_CLIP.on_track(LEAD);
    press(&mut tracker, &TrackEditor::INSTRUMENT_SIDE);
    tracker
}

/// A built-in synth's instrument page on each tab that holds the sound's own settings, a part's type or an effect
/// block's, a Modulators slot's or a Mod Matrix route's: the Settings tab's Engine column, the Oscillators tab's Voice
/// column, the Envelopes, the Amp, the Effects, the Modulators and the Mod Matrix.
fn synth_tabs() -> Vec<Tracker> {
    let tabs = [
        synths::MSG_INSTRUMENT_SETTINGS_TAB,
        synths::MSG_OSCILLATORS_TAB,
        synths::MSG_ENVELOPES_TAB,
        synths::MSG_AMP_TAB,
        synths::MSG_FX_TAB,
        synths::MSG_LFOS_TAB,
        synths::MSG_MATRIX_TAB,
    ];
    let page = |tab: &str| {
        let set = read_set("playing/a_synth_used_by_two_tracks.yml");
        let mut tracker = Tracker::new(Document::new(set, None));
        let page = track_page(&tracker.app, LEAD, TrackSide::Instrument, SideCursor::InSide);
        tracker.app.show_page(page);
        tracker.process_requests();
        press(&mut tracker, &InstrumentEditor::INTO_TAB);
        turn_to_tab(&mut tracker, keys::PAGEDOWN, tab);
        tracker
    };
    tabs.map(page).into()
}

/// The mixers page, on its first mixer's tab.
fn mixers() -> Tracker {
    let mut tracker = Scenario::ONE_CLIP.open();
    press(&mut tracker, &MainPage::MIXERS);
    tracker
}

/// A new generator's page of every kind, each added on the Generators page.
fn generator_pages() -> Vec<Tracker> {
    let page = |kind: &'static str| {
        let mut tracker = Scenario::CLIP_AND_A_GENERATOR.on_generators();
        press(&mut tracker, &GeneratorsPage::ADD);
        go_to(&mut tracker, &[generator_label(kind)]);
        press(&mut tracker, &ChoiceDialog::CHOOSE);
        tracker
    };
    GENERATOR_REGISTRY.iter().map(|entry| page(entry.name)).collect()
}

/// The song wizard's tabs drawn from its choices: the Genre tab, and the panels of the song, a section, a player, the
/// drums, the main idea, the chorus, the verse and the pre-chorus, each node's panel entered from its tree.
fn wizard_tabs() -> Vec<Tracker> {
    // A node of a tree, or the first under it (the first section under the song, the first player under the band),
    // its panel entered as its tree enters it.
    let node = |tab: &str, node: &str, steps: &[&str]| {
        let mut tracker = Scenario::TWO_TRACKS.on_wizard();
        turn_to_tab(&mut tracker, keys::PAGEDOWN, tab);
        go_down_to(&mut tracker, node);
        for key in steps {
            tracker.press(key);
        }
        tracker
    };
    let (form, band) = (labels::MSG_WIZARD_FORM_TAB, labels::MSG_WIZARD_BAND_TAB);
    let composition = labels::MSG_WIZARD_COMPOSITION_TAB;
    // A node holding others, drawn closed, its mark before its name.
    let closed = |holder: &str| [marks::MSG_TREE_CLOSED_MARK, holder].concat();
    vec![
        Scenario::TWO_TRACKS.on_wizard(),
        node(form, labels::MSG_WIZARD_SONG_NODE, &[keys::ENTER]),
        node(form, labels::MSG_WIZARD_SONG_NODE, &[keys::DOWN, keys::ENTER]),
        node(band, labels::MSG_WIZARD_BAND_NODE, &[keys::DOWN, keys::ENTER]),
        node(band, &closed(labels::MSG_WIZARD_DRUMS_NODE), &[keys::RIGHT]),
        node(composition, labels::MSG_WIZARD_MAIN_IDEA_NODE, &[keys::ENTER]),
        node(composition, &closed(labels::MSG_WIZARD_CHORUS_NODE), &[keys::RIGHT]),
        node(composition, &closed(labels::MSG_WIZARD_VERSE_NODE), &[keys::RIGHT, keys::UP]),
        node(composition, labels::MSG_WIZARD_PRE_CHORUS_NODE, &[keys::ENTER]),
    ]
}

#[test]
fn bksp_returns_a_field_to_what_it_plays_when_left_out_on_every_page_drawn_from_rows() {
    let mut pages = vec![
        Scenario::FOUR_SCALES.on_scene(ONE),
        Scenario::ONE_CLIP.on_track(LEAD),
        kit_tab(),
        first_draw(),
        instrument_settings(),
        mixers(),
    ];
    pages.extend(synth_tabs());
    pages.extend(generator_pages());
    pages.extend(wizard_tabs());
    for tracker in pages {
        let page = Screen::of(&tracker).header();
        let row = cursor_row(&tracker).unwrap_or_default();
        assert!(checked_fields(tracker) > 0, "{page} at {row}: no field Bksp returns");
    }
}
