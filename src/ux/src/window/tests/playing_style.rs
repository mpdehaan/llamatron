// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The playing style of a Guitar's track, by clicks and keys: one style shown and changed on the Guitar's page and on the
//! track's Accompaniment tab, which is marked on with no switch and no Tuning; Undo from either page; and the switch back,
//! with the style as it was left, on an instrument that no hand frets.

use llamatron_model::objects::generators::accompaniment::{
    MSG_PLAYING_STYLE_HEADING, MSG_SPREAD_LABEL, MSG_TAB_LABEL, MSG_TUNING_LABEL,
};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{
    MSG_AS_WRITTEN_BAR, MSG_ENABLED_LABEL, MSG_FOLK_STRUM_BAR, MSG_OPEN_G_STRUM,
};
use llamatron_strings::synths::MSG_PART_TYPE_LABEL;

use crate::description::details::UiFieldDescription;
use crate::testing::constants::{PRESET_FIELD, TEST_TRACK, UNDO_KEY};
use crate::testing::{headed_fields, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::presets::choose_in;
use crate::window::tests::ARRANGE_KEY;

/// The Guitar and an instrument that no hand frets, as Type's picker names them, and the Guitar's tabs.
const GUITAR: &str = "Guitar";
const BASIC: &str = "Basic";
const HARDWARE: &str = "Hardware";
const STYLE: &str = "Style";
/// The Guitar's tuning with the style of an open G chosen, as its Tuning shows it.
const OPEN_G: &str = "open G";
const STEP_UP: Key = Key::Character(']');
/// The clicks on the mark of a tab that would switch it off and on again.
const CLICKS_ON_THE_MARK: usize = 2;

/// The tests' track with the Guitar as its instrument, on the Style tab of its Instrument page.
fn on_guitar() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    open_guitars_page(&mut reader);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    show(&mut reader, STYLE);
    reader
}

/// Opens the track's Instrument page from the page shown.
fn open_guitars_page(reader: &mut UiDescriptionReader) {
    reader.press(ARRANGE_KEY);
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
}

/// Opens the Accompaniment tab of the track's page from the page shown.
fn open_tracks_tab(reader: &mut UiDescriptionReader) {
    reader.press(ARRANGE_KEY);
    let track = reader.track_header(TEST_TRACK).expect("the track");
    assert!(reader.click_place(&track, UiClickCount::Double));
    show(reader, MSG_TAB_LABEL);
}

fn show(reader: &mut UiDescriptionReader, tab: &str) {
    assert!(reader.click(tab, UiClickCount::Single), "{tab} is a name on the page");
}

/// The Guitar's Tuning, as its Hardware tab shows it; its Style tab shown after.
fn guitars_tuning(reader: &mut UiDescriptionReader) -> String {
    show(reader, HARDWARE);
    let tuning = reader.value(MSG_TUNING_LABEL).map(str::to_string).expect("Tuning is shown");
    show(reader, STYLE);
    tuning
}

/// The ready-made style that the page shows, on the Guitar's page under the heading of the playing style.
fn shown_style(reader: &UiDescriptionReader) -> Option<&str> {
    let fields = headed_fields(reader.details()?);
    let is_style = |heading: Option<&str>| heading.is_none_or(|it| it == MSG_PLAYING_STYLE_HEADING);
    let style = |(heading, field): &(Option<&str>, &UiFieldDescription)| {
        is_style(*heading) && field.label == PRESET_FIELD
    };
    fields.into_iter().rfind(style).map(|(_, field)| field.value_text.as_str())
}

/// A style chosen on the Guitar's page, by clicks.
fn choose_style(reader: &mut UiDescriptionReader, style: &str) {
    let place = reader.field_place(Some(MSG_PLAYING_STYLE_HEADING), PRESET_FIELD);
    assert!(reader.click_place(&place, UiClickCount::Single));
    assert!(reader.click_subwindow_row(style), "{style} is offered");
}

/// A style chosen on the Guitar's page is the style of the track's Accompaniment tab, a Spread changed there is the
/// Spread of the Guitar's page, and Undo takes each back from either page.
#[test]
fn the_guitars_page_and_the_tracks_tab_show_and_change_one_style() {
    let mut reader = on_guitar();
    assert_eq!(shown_style(&reader), Some(MSG_AS_WRITTEN_BAR), "until one is chosen");
    choose_style(&mut reader, MSG_FOLK_STRUM_BAR);
    let spread = reader.value(MSG_SPREAD_LABEL).map(str::to_string).expect("Spread is shown");
    open_tracks_tab(&mut reader);
    assert_eq!(shown_style(&reader), Some(MSG_FOLK_STRUM_BAR));
    assert!(reader.move_to(MSG_SPREAD_LABEL));
    reader.press(STEP_UP);
    let wider = reader.value(MSG_SPREAD_LABEL).map(str::to_string).expect("Spread is shown");
    assert_ne!(wider, spread);
    open_guitars_page(&mut reader);
    show(&mut reader, STYLE);
    assert_eq!(reader.value(MSG_SPREAD_LABEL), Some(wider.as_str()));
    reader.press(UNDO_KEY);
    assert_eq!(reader.value(MSG_SPREAD_LABEL), Some(spread.as_str()));
    open_tracks_tab(&mut reader);
    reader.press(UNDO_KEY);
    assert_eq!(shown_style(&reader), Some(MSG_AS_WRITTEN_BAR));
}

/// The tab of a track of the Guitar is marked on, a click on its mark leaves it so, and it shows neither Enabled nor
/// Tuning. On another instrument it has its switch, off, and the style is the one that was left, which plays again once
/// the instrument is the Guitar.
#[test]
fn the_tracks_tab_is_always_on_for_the_guitar_and_has_its_switch_on_another_instrument() {
    let mut reader = on_guitar();
    let starting_tuning = guitars_tuning(&mut reader);
    choose_style(&mut reader, MSG_FOLK_STRUM_BAR);
    open_tracks_tab(&mut reader);
    for _ in 0..CLICKS_ON_THE_MARK {
        assert_eq!(reader.is_tab_on(MSG_TAB_LABEL), Some(true));
        assert_eq!(reader.is_on(MSG_ENABLED_LABEL), None);
        assert_eq!(reader.value(MSG_TUNING_LABEL), None);
        reader.click_tab_switch(MSG_TAB_LABEL);
    }
    open_guitars_page(&mut reader);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, BASIC);
    open_tracks_tab(&mut reader);
    assert_eq!(reader.is_on(MSG_ENABLED_LABEL), Some(false));
    assert_eq!(reader.value(MSG_TUNING_LABEL), Some(starting_tuning.as_str()));
    assert_eq!(shown_style(&reader), Some(MSG_FOLK_STRUM_BAR));
    open_guitars_page(&mut reader);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    show(&mut reader, STYLE);
    assert_eq!(shown_style(&reader), Some(MSG_FOLK_STRUM_BAR));
}

/// A style that names a tuning tunes the Guitar, and one Undo takes back both.
#[test]
fn a_style_with_a_tuning_tunes_the_guitar_and_one_undo_takes_back_both() {
    let mut reader = on_guitar();
    let starting_tuning = guitars_tuning(&mut reader);
    assert_ne!(starting_tuning, OPEN_G);
    choose_style(&mut reader, MSG_OPEN_G_STRUM);
    assert_eq!(guitars_tuning(&mut reader), OPEN_G);
    reader.press(UNDO_KEY);
    assert_eq!(guitars_tuning(&mut reader), starting_tuning);
    assert_eq!(shown_style(&reader), Some(MSG_AS_WRITTEN_BAR));
}
