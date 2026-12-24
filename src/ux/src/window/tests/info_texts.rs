// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sentence in the first box of a tab that tells a person what the tab does: what each generator does in its Mode,
//! on its page and on its tab of a clip and of a track, and what each tab of a scene, a clip and a track does but its
//! Settings; and Velocity, a setting of a scene's and a clip's Settings.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::{
    accompaniment, arp, chords, hocket, musician, phrasing, shapes, timing,
};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{
    MSG_CC_LANES_TAB, MSG_CLIP_GENERATORS_INFO, MSG_CLIP_RESET_DRAWS_INFO, MSG_CLIP_SHAPES_INFO,
    MSG_CLIP_VELOCITY_RAMPS_INFO, MSG_FADES_TAB, MSG_PLAYING_HEADING, MSG_RESET_DRAWS_TAB,
    MSG_SCENE_FADES_INFO, MSG_SCENE_GENERATORS_INFO, MSG_SCENE_RESET_DRAWS_INFO,
    MSG_SCENE_SHAPES_INFO, MSG_SCENE_TEMPO_RAMPS_INFO, MSG_SCENE_VELOCITY_RAMPS_INFO,
    MSG_SETTINGS_TAB, MSG_SHAPES_TAB, MSG_START_RAMP_PART, MSG_TEMPO_RAMPS_TAB,
    MSG_TRACK_CC_LANES_INFO, MSG_TRACK_GENERATORS_INFO, MSG_TRACK_SETTINGS_TAB, MSG_USER_TAB,
    MSG_VELOCITY_PERCENT_LABEL, MSG_VELOCITY_RAMPS_TAB,
};

use crate::description::details::{UiColumnDescription, UiColumnGroupDescription};
use crate::looks::measures::LEAST_INFO_CELLS;
use crate::testing::constants::{PRESET_FIELD, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::reader_on_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The setting that a generator of several modes chooses its mode in.
const MODE: &str = chords::MSG_MODE_LABEL;

/// What a generator says it does, under its mode, where it has modes; its kind, its tab and its texts.
struct UiGeneratorInfos {
    kind: &'static str,
    tab: &'static str,
    by_mode: &'static [(Option<&'static str>, &'static str)],
}

const GENERATORS: [UiGeneratorInfos; 8] = [
    UiGeneratorInfos {
        kind: generators::ACCOMPANIMENT,
        tab: accompaniment::MSG_TAB_LABEL,
        by_mode: &[
            (Some(accompaniment::MSG_GUITAR), accompaniment::MSG_GUITAR_INFO),
            (Some(accompaniment::MSG_KEYS_BAND), accompaniment::MSG_KEYS_BAND_INFO),
            (Some(accompaniment::MSG_STRUM), accompaniment::MSG_STRUM_INFO),
        ],
    },
    UiGeneratorInfos {
        kind: generators::ARP,
        tab: arp::MSG_TAB_LABEL,
        by_mode: &[(None, arp::MSG_INFO)],
    },
    UiGeneratorInfos {
        kind: generators::CHORDS,
        tab: chords::MSG_TAB_LABEL,
        by_mode: &[
            (Some(chords::MSG_AUTOCHORD_NAME), chords::MSG_AUTOCHORD_INFO),
            (Some(chords::MSG_FOLLOW_PROGRESSION_NAME), chords::MSG_FOLLOW_PROGRESSION_INFO),
            (Some(chords::MSG_PROGRESSION_NAME), chords::MSG_PROGRESSION_INFO),
            (Some(chords::MSG_VOICING_NAME), chords::MSG_VOICING_INFO),
        ],
    },
    UiGeneratorInfos {
        kind: generators::HOCKET,
        tab: hocket::MSG_LABEL,
        by_mode: &[(None, hocket::MSG_INFO)],
    },
    UiGeneratorInfos {
        kind: generators::MUSICIAN,
        tab: musician::MSG_TAB_LABEL,
        by_mode: &[(None, musician::MSG_INFO)],
    },
    UiGeneratorInfos {
        kind: generators::PHRASING,
        tab: phrasing::MSG_TAB_LABEL,
        by_mode: &[(None, phrasing::MSG_INFO)],
    },
    UiGeneratorInfos {
        kind: generators::SHAPES,
        tab: shapes::MSG_LABEL,
        by_mode: &[(None, shapes::MSG_INFO)],
    },
    UiGeneratorInfos {
        kind: generators::TIMING,
        tab: timing::MSG_TAB_LABEL,
        by_mode: &[(None, timing::MSG_INFO)],
    },
];

/// Every tab of a scene, a clip and a track that is no generator's, in their order, and what it says it does.
type UiTabInfo = (&'static str, Option<&'static str>);
const SCENE_TABS: [UiTabInfo; 7] = [
    (MSG_SETTINGS_TAB, None),
    (MSG_VELOCITY_RAMPS_TAB, Some(MSG_SCENE_VELOCITY_RAMPS_INFO)),
    (MSG_FADES_TAB, Some(MSG_SCENE_FADES_INFO)),
    (MSG_TEMPO_RAMPS_TAB, Some(MSG_SCENE_TEMPO_RAMPS_INFO)),
    (MSG_SHAPES_TAB, Some(MSG_SCENE_SHAPES_INFO)),
    (MSG_RESET_DRAWS_TAB, Some(MSG_SCENE_RESET_DRAWS_INFO)),
    (MSG_USER_TAB, Some(MSG_SCENE_GENERATORS_INFO)),
];
const CLIP_TABS: [UiTabInfo; 5] = [
    (MSG_SETTINGS_TAB, None),
    (MSG_VELOCITY_RAMPS_TAB, Some(MSG_CLIP_VELOCITY_RAMPS_INFO)),
    (MSG_SHAPES_TAB, Some(MSG_CLIP_SHAPES_INFO)),
    (MSG_RESET_DRAWS_TAB, Some(MSG_CLIP_RESET_DRAWS_INFO)),
    (MSG_USER_TAB, Some(MSG_CLIP_GENERATORS_INFO)),
];
const TRACK_TABS: [UiTabInfo; 3] = [
    (MSG_TRACK_SETTINGS_TAB, None),
    (MSG_CC_LANES_TAB, Some(MSG_TRACK_CC_LANES_INFO)),
    (MSG_USER_TAB, Some(MSG_TRACK_GENERATORS_INFO)),
];

fn on_scene() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    reader
}

fn on_clip() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    reader
}

fn on_track() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    let track = reader.track_header(TEST_TRACK).expect("the track");
    assert!(reader.click_place(&track, UiClickCount::Double));
    reader
}

fn groups(reader: &UiDescriptionReader) -> &[UiColumnGroupDescription] {
    &reader.details().expect("a page of settings").groups
}

/// The box at the top of the tab shown.
fn first_box(reader: &UiDescriptionReader) -> &UiColumnDescription {
    groups(reader).first().and_then(|group| group.columns.first()).expect("a box")
}

/// Checks that a generator shown says what it does in each of its modes, each chosen in turn from its list, as the last
/// row of the box that its mode is in.
fn check_infos(reader: &mut UiDescriptionReader, infos: &UiGeneratorInfos) {
    for (mode, info) in infos.by_mode {
        if let Some(mode) = mode {
            assert!(reader.click(MODE, UiClickCount::Single));
            assert!(reader.click_subwindow_row(mode), "{mode} is offered");
        }
        assert_eq!(reader.info_text(), Some(*info), "{} in {mode:?}", infos.kind);
        let top = first_box(reader);
        assert!(top.info.is_some(), "it is in the first box");
        let last = top.fields.last().map(|field| field.label.as_str());
        assert!(mode.is_none() || matches!(last, Some(MODE | PRESET_FIELD)), "under {last:?}");
    }
}

/// Each kind of generator says what it does on its page and on its tab of a clip and of a track, and says it anew as
/// its Mode is chosen.
#[test]
fn a_generator_says_what_it_does_in_its_mode_wherever_it_is_shown() {
    for entry in GENERATOR_REGISTRY {
        let infos = GENERATORS.iter().find(|infos| infos.kind == entry.name).expect("its texts");
        check_infos(&mut reader_on_generator(infos.kind), infos);
        for mut reader in [on_clip(), on_track()] {
            if reader.click(infos.tab, UiClickCount::Single) && entry.built_in_place.is_some() {
                check_infos(&mut reader, infos);
            }
        }
    }
}

/// Every tab of a scene, a clip and a track says in its first box what it does to the thing that the page is of, but
/// the tab of its Settings.
#[test]
fn every_tab_but_settings_says_what_it_does_to_the_scene_the_clip_or_the_track() {
    let pages = [(on_scene(), &SCENE_TABS[..]), (on_clip(), &CLIP_TABS), (on_track(), &TRACK_TABS)];
    for (mut reader, tabs) in pages {
        let is_generators = |title: &String| GENERATORS.iter().any(|infos| infos.tab == title);
        let is_listed = |title: &String| tabs.iter().any(|(tab, _)| tab == title);
        let titles = reader.tab_titles();
        let others: Vec<&String> =
            titles.iter().filter(|title| is_listed(title) || !is_generators(title)).collect();
        assert_eq!(others, tabs.iter().map(|(tab, _)| tab).collect::<Vec<_>>());
        for (tab, info) in tabs {
            assert!(reader.click(tab, UiClickCount::Single));
            assert_eq!(reader.info_text(), *info, "{tab}");
            assert_eq!(first_box(&reader).info.is_some(), info.is_some(), "{tab}: the first box");
        }
    }
}

/// A box with an info text and no setting is as wide as the boxes under it together, and the arrows pass over it: Down
/// from the tabs goes to the first setting.
#[test]
fn a_box_of_an_info_text_alone_spans_the_boxes_under_it_and_the_cursor_passes_it() {
    let mut reader = on_scene();
    assert!(reader.click(MSG_VELOCITY_RAMPS_TAB, UiClickCount::Single));
    let shown = first_box(&reader);
    assert!(shown.fields.is_empty(), "the info text is alone in its box");
    let under = &groups(&reader)[1].columns;
    let spanned = shown.info.as_ref().and_then(|info| usize::try_from(info.spanned_boxes).ok());
    assert_eq!(spanned, Some(under.len()), "Ramp In and Ramp Out");
    let settings: u32 =
        under.iter().map(|column| column.measure.label_cells + column.measure.value_cells).sum();
    assert!(shown.measure.value_cells > settings, "the gaps between the boxes are in its width");
    assert!(reader.move_to(MSG_VELOCITY_RAMPS_TAB));
    reader.press(Key::Down);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_START_RAMP_PART));
}

/// A box of settings with an info text has the room of the longest text, on every generator's page.
#[test]
fn a_box_with_an_info_text_is_wide_enough_for_it() {
    for infos in &GENERATORS {
        let reader = reader_on_generator(infos.kind);
        let measure = first_box(&reader).measure;
        assert!(measure.label_cells + measure.value_cells >= LEAST_INFO_CELLS, "{}", infos.kind);
    }
}

/// Choosing another mode moves nothing in the first box of a generator: its labels and its values start where they did,
/// and the values of the box under it start in line with them.
#[test]
fn a_mode_chosen_leaves_the_first_box_where_it_is() {
    for infos in &GENERATORS {
        let mut reader = reader_on_generator(infos.kind);
        let shown = first_box(&reader).measure;
        for mode in infos.by_mode.iter().filter_map(|(mode, _)| *mode) {
            assert!(reader.click(MODE, UiClickCount::Single));
            assert!(reader.click_subwindow_row(mode), "{mode} is offered");
            assert_eq!(first_box(&reader).measure, shown, "{} in {mode}", infos.kind);
            let under = groups(&reader)[1].columns[0].measure.label_cells;
            assert_eq!(under, shown.label_cells, "{} in {mode}: the box under it", infos.kind);
        }
    }
}

/// Velocity is the last setting of Playing on a scene's and a clip's Settings, and not on Velocity Ramps.
#[test]
fn velocity_is_the_last_of_playing_on_settings() {
    for mut reader in [on_scene(), on_clip()] {
        let mut columns = groups(&reader).iter().flat_map(|group| &group.columns);
        let playing = columns.find(|column| column.heading.as_deref() == Some(MSG_PLAYING_HEADING));
        let last = playing.and_then(|column| column.fields.last()).expect("Playing");
        assert_eq!(last.label, MSG_VELOCITY_PERCENT_LABEL);
        assert!(reader.click(MSG_VELOCITY_RAMPS_TAB, UiClickCount::Single));
        assert_eq!(reader.value(MSG_VELOCITY_PERCENT_LABEL), None);
    }
}
