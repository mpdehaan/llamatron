// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of an instrument's parts as its page is used: all of them once the page opens, only what a changed
//! setting moves made again, and none by a key that changes nothing, by the page opened again or by another page.

use std::collections::BTreeMap;

use llamatron_drawing::part_drawing::{PartDrawing, PartFigure, PartPictures};
use llamatron_drawing::part_picture::PartPicture;
use llamatron_drawing::route_flows::RouteFlows;
use llamatron_model::addresses::sound_addresses::VoicePlace;
use llamatron_model::pages::part_tiles::MATRIX_PART;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::synths::{MSG_FILTER_TAB, MSG_MATRIX_TAB};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::pictures::text::MSG_HARMONICS;

use crate::testing::constants::{KIT_TRACK, MATRIX_TRACK, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::keyboard_keys_tests::on_speech;
use crate::window::tests::dropped_routes::choose_route;
use crate::window::tests::instrument_page::{cell_label, open_instrument_tab, table};
use crate::window::tests::ARRANGE_KEY;

const STEP_UP: Key = Key::Character(']');
const UNDO_KEY: Key = Key::Control('z');
/// The label of a setting of the filter's, whose steps move no picture of another part.
const CUTOFF: &str = "Cutoff";
/// The label of a setting of a drum's, whose steps move the drum's own picture alone.
const DRUM_DECAY: &str = "Decay";
/// The heading of the filter's picture in the panel.
const SAW_THROUGH_FILTER: &str = "Saw through filter";
/// The label of a setting of Speech's.
const SPEECH_BREATH: &str = "Breath";
/// The steps of a key pressed again and again.
const FAST_STEPS: usize = 8;
/// The most routes whose ends the Mod Matrix's tile names, and a route the tests add, by what its pickers offer.
const MOST_NAMED: usize = 5;
const ADDED_ROUTE: (&str, &str) = ("Velocity", "Amp / Level");
/// The steps of a route's Amount from +1% to more than the thinnest band shows.
const STEPS_TO_A_WIDER_BAND: usize = 30;

/// A track's Filter tab with the cursor on the Cutoff, every picture of its instrument arrived.
fn on_cutoff() -> UiDescriptionReader {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    assert!(reader.click(CUTOFF, UiClickCount::Single), "the filter has a Cutoff");
    assert!(reader.wait_for_pictures(), "every picture arrives");
    reader
}

/// How many entries of pictures the window made.
fn made_count(reader: &UiDescriptionReader) -> usize {
    reader.window().part_pictures.made_count()
}

/// The pictures that are other than they were, each by its part and its heading.
fn changed_pictures(
    before: &BTreeMap<String, PartDrawing>,
    reader: &UiDescriptionReader,
) -> Vec<(String, &'static str)> {
    let mut changed = Vec::new();
    for (part, shown) in reader.part_pictures() {
        let was_shown = |picture: &&PartPicture| {
            before.get(part).is_some_and(|before| before.pictures().contains(picture))
        };
        for picture in shown.pictures().iter().filter(|picture| !was_shown(picture)) {
            changed.push((part.clone(), picture.heading));
        }
    }
    changed
}

/// Whether there are pictures and all of them are of one part.
fn is_of_one_part(pictures: &[(String, &'static str)]) -> bool {
    let Some((part, _)) = pictures.first() else { return false };
    pictures.iter().all(|(other, _)| other == part)
}

#[test]
fn the_pictures_of_an_instruments_parts_arrive_once_its_page_opens() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.wait_for_pictures());
    assert!(reader.part_pictures().is_empty(), "Arrange shows none");
    assert_eq!(made_count(&reader), 0, "none is made while another page is shown");
    for track in [TEST_TRACK, KIT_TRACK] {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.open_instrument(track));
        assert!(reader.wait_for_pictures(), "{track}");
        let pictures = reader.part_pictures();
        assert!(
            pictures.values().any(|shown| !shown.pictures().is_empty()),
            "{track}: {pictures:?}"
        );
    }
}

/// Whether a part has a picture in the panel, as its page says once it opens, and the headings of those there now.
fn panel_pictures(reader: &UiDescriptionReader, part: &str) -> (bool, Vec<&'static str>) {
    match reader.part_pictures().get(part) {
        Some(PartDrawing::Pictures(PartPictures { has_panel_picture, made })) => {
            let in_panel = made.iter().filter(|picture| picture.is_in_panel);
            (*has_panel_picture, in_panel.map(|picture| picture.heading).collect())
        }
        other => panic!("{part} is drawn as {other:?}"),
    }
}

/// The panel shows only the pictures that a tile does not: a saw through the filter and a drum's harmonics, and nothing
/// of the Amp and the envelopes; and whether it shows any is known before they arrive, so that its room is there.
#[test]
fn the_panel_shows_the_pictures_that_no_tile_does_and_their_room_is_there_before_them() {
    let first_drum = VoicePlace::KitVoice { number: 1 }.key();
    let cases = [
        (TEST_TRACK, SoundWords::FILTER.to_string(), vec![SAW_THROUGH_FILTER]),
        (TEST_TRACK, spec::AMP.to_string(), vec![]),
        (TEST_TRACK, spec::ENV1.to_string(), vec![]),
        (KIT_TRACK, first_drum, vec![MSG_HARMONICS]),
    ];
    for (track, part, expected) in cases {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.open_instrument(track));
        let (has_room, _) = panel_pictures(&reader, &part);
        assert_eq!(has_room, !expected.is_empty(), "{part}, before they arrive");
        assert!(reader.wait_for_pictures(), "{track}");
        assert_eq!(panel_pictures(&reader, &part), (has_room, expected), "{part}");
    }
}

#[test]
fn a_changed_setting_makes_again_only_the_picture_it_moves() {
    let mut reader = on_cutoff();
    let (before, made) = (reader.part_pictures().clone(), made_count(&reader));
    let value = reader.value(CUTOFF).map(str::to_string);

    reader.press(STEP_UP);
    assert_ne!(reader.value(CUTOFF).map(str::to_string), value, "the value shows at once");
    assert!(reader.wait_for_pictures());
    let changed = changed_pictures(&before, &reader);
    assert!(is_of_one_part(&changed), "the filter's alone: {changed:?}");
    let moved = made_count(&reader) - made;
    assert!((1..=changed.len()).contains(&moved), "{moved} are made, for {changed:?}");

    reader.press(UNDO_KEY);
    assert!(reader.wait_for_pictures());
    assert_eq!(made_count(&reader) - made, moved, "undo finds the pictures made before");
    assert_eq!(changed_pictures(&before, &reader), Vec::new());
}

/// Steps that do not wait for their pictures end with the pictures of the last value, as steps that wait do.
#[test]
fn fast_steps_end_with_the_pictures_of_the_last_value() {
    let mut fast = on_cutoff();
    let mut waiting = on_cutoff();
    for _ in 0..FAST_STEPS {
        fast.press(STEP_UP);
        waiting.press(STEP_UP);
        assert!(waiting.wait_for_pictures());
    }
    assert!(fast.wait_for_pictures());
    assert_eq!(changed_pictures(waiting.part_pictures(), &fast), Vec::new());
    assert!(made_count(&fast) <= made_count(&waiting), "none is made that no step asked for");
}

/// Each fast step of a drum's setting shows its value at once, whose picture is the slowest of any part's to make, and
/// the picture of the last value follows.
#[test]
fn a_drums_value_follows_each_key_before_its_picture_is_made() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(KIT_TRACK), "the page opens on the first drum");
    assert!(reader.wait_for_pictures());
    assert!(reader.click(DRUM_DECAY, UiClickCount::Single), "the first drum has a Decay");
    let before = reader.part_pictures().clone();
    for _ in 0..FAST_STEPS {
        let value = reader.value(DRUM_DECAY).map(str::to_string);
        reader.press(STEP_UP);
        assert_ne!(reader.value(DRUM_DECAY).map(str::to_string), value, "the step shows");
        assert!(reader.window().part_pictures.is_waiting(), "its picture is still to come");
    }
    assert!(reader.wait_for_pictures());
    let changed = changed_pictures(&before, &reader);
    assert!(is_of_one_part(&changed), "the drum's own alone: {changed:?}");
}

/// Each figure of a part, such as Speech's robot.
fn figures(reader: &UiDescriptionReader) -> Vec<PartFigure> {
    let figure = |drawing: &PartDrawing| match drawing {
        PartDrawing::Figure(figure) => Some(figure.clone()),
        _ => None,
    };
    reader.part_pictures().values().filter_map(figure).collect()
}

/// Speech is drawn as one figure, whose blocks change with a setting at the key itself, no picture being made for it.
#[test]
fn speechs_blocks_follow_a_setting_at_once() {
    let mut reader = on_speech();
    let before = figures(&reader);
    assert_eq!(before.len(), 1);
    assert!(reader.click(SPEECH_BREATH, UiClickCount::Single), "Speech has a Breath");
    reader.press(STEP_UP);
    let after = figures(&reader);
    assert_eq!(after[0].portrait, before[0].portrait);
    assert_ne!(after[0].blocks, before[0].blocks);
}

/// The routes of the Mod Matrix as they are drawn.
fn route_flows(reader: &UiDescriptionReader) -> RouteFlows {
    match reader.part_pictures().get(MATRIX_PART) {
        Some(PartDrawing::Flows(flows)) => flows.clone(),
        other => panic!("the Mod Matrix is drawn as {other:?}"),
    }
}

/// The Mod Matrix's tile names the ends of up to five routes, and of six shows the bands alone.
#[test]
fn the_mod_matrixs_tile_names_up_to_five_routes() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    for lane in 1..table(&reader).rows.len() {
        choose_route(&mut reader, lane, ADDED_ROUTE);
        let drawn = route_flows(&reader);
        assert_eq!(drawn.flows.len(), lane + 1);
        assert_eq!(drawn.is_named, drawn.flows.len() <= MOST_NAMED, "{drawn:?}");
    }
}

/// With another tile chosen, the Mod Matrix's tile draws as many routes as its heading counts.
#[test]
fn the_mod_matrixs_tile_draws_every_route_its_heading_counts_while_another_tile_is_chosen() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    for lane in 1..MOST_NAMED {
        choose_route(&mut reader, lane, ADDED_ROUTE);
        assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single), "the Filter tile is chosen");
        let drawn = route_flows(&reader).flows.len();
        let tabs = &reader.details().expect("the Instrument page").tabs;
        let mut tiles = tabs.labels.iter().filter_map(|tab| tab.tile.as_ref());
        let matrix = tiles.find(|tile| tile.part.as_deref() == Some(MATRIX_PART));
        let counted = matrix.and_then(|tile| tile.detail.split(' ').next());
        assert_eq!(counted, Some(drawn.to_string().as_str()));
        assert_eq!(drawn, lane + 1);
        assert!(reader.click(MSG_MATRIX_TAB, UiClickCount::Single), "the Mod Matrix is chosen");
    }
}

/// The bands of the Mod Matrix follow a route's Amount at the key itself.
#[test]
fn the_mod_matrixs_band_follows_its_routes_amount_at_once() {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    let flows = |reader: &UiDescriptionReader| route_flows(reader).flows;
    let before = flows(&reader);
    assert_eq!(before.len(), 1, "the track's one route");
    let lanes = table(&reader);
    let amount = cell_label(&lanes, 0, lanes.columns.len() - 1);
    assert!(reader.click(&amount, UiClickCount::Single), "the first route has an Amount");
    for _ in 0..STEPS_TO_A_WIDER_BAND {
        reader.press(STEP_UP);
    }
    let after = flows(&reader);
    assert!(after[0].thickness > before[0].thickness, "{before:?} to {after:?}");
}

#[test]
fn an_arrow_makes_no_picture() {
    let mut reader = on_cutoff();
    let made = made_count(&reader);
    for arrow in [Key::Down, Key::Up, Key::Right, Key::Left] {
        reader.press(arrow);
        assert!(reader.wait_for_pictures());
    }
    assert_eq!(made_count(&reader), made);
}

/// Undo on Arrange changes the instrument whose page was left, and no picture of it is made until its page opens again.
#[test]
fn an_instrument_changed_while_another_page_is_shown_is_drawn_once_its_page_opens() {
    let mut reader = on_cutoff();
    for _ in 0..FAST_STEPS {
        reader.press(STEP_UP);
    }
    let value = reader.value(CUTOFF).map(str::to_string);
    assert!(reader.wait_for_pictures(), "none is still being made");
    reader.press(ARRANGE_KEY);
    assert_eq!(*reader.window().page_address(), PageAddress::Arrange);
    assert!(reader.wait_for_pictures());
    let made = made_count(&reader);
    reader.press(UNDO_KEY);
    assert!(reader.wait_for_pictures());
    assert_eq!(*reader.window().page_address(), PageAddress::Arrange);
    assert_eq!(made_count(&reader), made, "none is made on Arrange");

    assert!(reader.open_instrument(TEST_TRACK));
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    assert_ne!(reader.value(CUTOFF).map(str::to_string), value, "undo moved the Cutoff");
    assert!(reader.wait_for_pictures());
    assert!(reader.part_pictures().values().any(|shown| !shown.pictures().is_empty()));
}

#[test]
fn the_page_opened_again_makes_no_picture() {
    let mut reader = on_cutoff();
    let (before, made) = (reader.part_pictures().clone(), made_count(&reader));
    reader.press(ARRANGE_KEY);
    assert!(reader.wait_for_pictures());
    assert!(reader.open_instrument(TEST_TRACK), "the page opens again");
    assert!(reader.wait_for_pictures());
    assert_eq!(made_count(&reader), made);
    assert_eq!(changed_pictures(&before, &reader), Vec::new());
}
