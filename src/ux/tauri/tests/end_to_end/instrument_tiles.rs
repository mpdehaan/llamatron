// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tiles of a track's page, a synth's and a kit's, each chosen in turn with its pictures arrived, in the
//! pictures' window, and in the least in the largest type with the cursor among its settings; and an effect's
//! tile dragged by the pointer onto another and onto an empty one; the parts that are drawn in ways of their own; the
//! tabs of a part that has several, in two modes, and the window of the playing style of its track; and the list of a
//! part's types open under its tile.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::generators::accompaniment::MSG_TAB_LABEL;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_strings::labels::MSG_FOLK_STRUM_BAR;
use llamatron_ux::lights::UiOutputReading;
use llamatron_ux::testing::constants::{ENGINE_FIELD, KIT_TRACK, MATRIX_TRACK, TYPE_FIELD};
use llamatron_ux::testing::live_pages::details;
use llamatron_ux::testing::UiDescriptionReader;
use llamatron_ux::window::UiWindow;
use serde_json::Value;

use crate::arrange::UiDragShown;
use crate::constants::{
    DOWN, ENTER, ESCAPE, LARGER_TYPE, LEAST_SIZE, LISTEN, MOST_ANSWERS, MOST_ANSWERS_TO_SILENCE,
    NEXT_GLASS, SINGLE_CLICK, SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE, UNDO,
};
use crate::details::{UiFieldBoxes, UiGlassType};
use crate::lists::UiCursorWords;
use crate::main_paths::open_mode;
use crate::matrix_tile::show_a_route_in_every_slot;
use crate::midi_device::stop_at_each_size;
use crate::tour::UiTour;
use crate::window::EDGE_GRAIN;
use crate::{UiDoorStep, UiSubwindowShown};

/// Checks the page as it is against every layout rule, its cursor in view, and names it.
pub(crate) fn check_look(tour: &mut UiTour, name: &str) {
    let glass: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(glass.layout.is_empty(), format!("{name} breaks {:?}", glass.layout));
    let cursor: UiCursorWords = tour.ask(&UiDoorStep::Cursor);
    tour.expect(cursor.is_in_view, format!("{name}: the cursor is out of view: {cursor:?}"));
    tour.name_look(name);
}

/// The type of synth whose tiles are shown, by the name its picker shows, and its preset, whose sound has a filter
/// that an envelope sweeps, an effect and routes of the Mod Matrix.
const SYNTH: &str = "Oh3";
const PRESET_FIELD: &str = "Preset";
const PRESET: &str = "Saw bass";
/// Two effect slots with the effects the tour puts there, and an empty one.
pub(crate) const FIRST_EFFECT: &str = "FX 1";
const CHORUS: (&str, &str) = (FIRST_EFFECT, "Chorus");
const ECHOES: (&str, &str) = ("FX 2", "MultiTap");
const EMPTY: &str = "FX 4";
/// The parts drawn in ways of their own, each chosen on its tile: a reverb's tail, echoes, a Snail's paths, and Drone's
/// oscillators, with more settings than the panel has the room for, in groups.
const DRAWN_THEIR_OWN_WAY: [(&str, &str); 4] =
    [(FIRST_EFFECT, "Reverb 1"), ("FX 2", "MultiTap"), ("Mod 1", "Snail"), (OSCILLATORS, "Drone")];
pub(crate) const OSCILLATORS: &str = "Oscillators";
/// The part with its settings on several tabs, chosen on its tile, their names, the field that chooses its mode, on the
/// first of them, the mode it starts in, and the one that leaves a column of the other with no setting.
const WITH_TABS: (&str, &str) = (OSCILLATORS, "Guitar");
const TABS: [&str; 2] = ["Hardware", "Style"];
const MODE_FIELD: &str = "Mode";
const STARTING_MODE: &str = "Electric";
const OTHER_MODE: &str = "Bass";
/// The switch of the other mode, on the first of the tabs, that gives a column one more setting.
const FRETLESS_FIELD: &str = "Fretless";
/// The tiles whose lists of types are shown on a track's page: of parts alone, one at the glass's left edge among
/// them, and two of a tile that parts share.
const WITH_THEIR_TYPES: [&str; 5] = ["Filter", "Amp", "Mod 1", "Mod 2", FIRST_EFFECT];
/// The tile that shows the route that the cursor is on, and the name of its picture then.
pub(crate) const ROUTES: &str = "Mod Matrix";
const ROUTE_AT_THE_CURSOR: &str = "Mod Matrix route at the cursor";
const SETTING_AT_THE_CURSOR: &str = "Oscillators setting at the cursor";
/// The tiles whose pictures move while the instrument sounds.
const MOVING: [&str; 4] = ["Filter", "Env 2 (filter)", "Mod Matrix", "Output"];
const DRAGGED: &str = "effect dragged";
/// The end of the name of a picture at the least size in the largest type.
const LARGEST_TYPE: &str = " largest type";
/// The engines whose block shows their settings on any computer, by the names their picker shows.
const ENGINES_WITH_A_BLOCK: [&str; 2] = ["Sampled (FluidSynth)", "Plugin (VST3)"];
/// The keys from a tile to the last of its settings that its first lines show, which the page scrolls to.
const TO_THE_SETTINGS: [&str; 5] = [DOWN; 5];

/// Waits until every picture of the page's parts has arrived and is painted.
pub(crate) fn wait_for_pictures(tour: &mut UiTour) {
    let is_waiting = |tour: &UiTour| tour.door_window(|window| window.is_waiting_for_pictures());
    let arrived = (0..MOST_ANSWERS).any(|_| {
        let _: Value = tour.ask(&UiDoorStep::Cursor);
        !is_waiting(tour)
    });
    tour.expect(arrived, "the pictures of the instrument's parts never arrive");
    let _: Value = tour.ask(&UiDoorStep::Cursor);
}

/// Each tile of the page shown chosen by a click, checked by the rules of the layout under the names of the
/// instrument and the tile, in the pictures' window, and in the least in the largest type, there with its settings
/// scrolled to.
fn show_the_tiles(tour: &mut UiTour, instrument: &str) {
    let tabs = tour.stop().tabs;
    show_each_tile(tour, (instrument, ""), &tabs, &[]);
    tour.at_least_size(|tour| {
        tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
        show_each_tile(tour, (instrument, LARGEST_TYPE), &tabs, &TO_THE_SETTINGS);
        tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    });
}

/// Each of some tiles of an instrument chosen, some keys pressed on it, and checked in the window as it is, under a
/// name that ends in the window's size.
fn show_each_tile(
    tour: &mut UiTour,
    (instrument, size): (&str, &str),
    tabs: &[String],
    keys: &[&str],
) {
    for tab in tabs {
        tour.click(tab);
        tour.press(keys);
        wait_for_pictures(tour);
        check_look(tour, &format!("{instrument} {tab}{size}"));
    }
}

/// The frames the page paints until it has drawn what the window last said of the output.
const FRAMES_TO_DRAW_IT: usize = 2;

/// What a tour waits for the output that the page shows to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiAwaitedOutput {
    Sounding,
    Silent,
}

/// The lowest place of an output's loudest band, from the top of its drawing, that a picture shows as sounding: about
/// halfway down.
const LOWEST_LOUD_PLACE: u16 = 1000;

/// Whether an output is as it is waited for: well over the foot of its picture in one band, or silent.
fn is_as_awaited(output: &UiOutputReading, awaited: UiAwaitedOutput) -> bool {
    match awaited {
        UiAwaitedOutput::Sounding => {
            output.is_sounding && output.levels.iter().any(|place| *place <= LOWEST_LOUD_PLACE)
        }
        UiAwaitedOutput::Silent => !output.is_sounding,
    }
}

/// Waits until the output that the page shows sounds, or no longer sounds, and is drawn so.
fn wait_for_output(tour: &mut UiTour, awaited: UiAwaitedOutput) {
    let is_awaited = move |window: &mut UiWindow| {
        window.frame().output.is_some_and(|output| is_as_awaited(&output, awaited))
    };
    let arrived = (0..MOST_ANSWERS_TO_SILENCE).any(|_| {
        tour.press(&[]);
        tour.door_window(is_awaited)
    });
    tour.expect(arrived, format!("the output is never shown as {awaited:?}"));
    for _ in 0..FRAMES_TO_DRAW_IT {
        tour.press(&[]);
    }
}

/// The tiles whose pictures move while the instrument is listened to, each as it sounds and once it has stopped.
fn show_what_moves(tour: &mut UiTour) {
    tour.press(&[LISTEN]);
    for tile in MOVING {
        tour.click(tile);
        wait_for_output(tour, UiAwaitedOutput::Sounding);
        tour.name_look(&format!("{tile} playing"));
    }
    tour.press(&[LISTEN]);
    for tile in MOVING {
        tour.click(tile);
        wait_for_output(tour, UiAwaitedOutput::Silent);
        check_look(tour, &format!("{tile} played"));
    }
}

/// The type of a part, such as an effect, chosen in the list of its tile.
pub(crate) fn choose_on_tile(tour: &mut UiTour, (tile, choice): (&str, &str)) {
    tour.click_type_on_tile(tile);
    tour.click(choice);
}

/// The list of the types of a part of a page open under its type, at both sizes, lined up with the part's block, and
/// closed by ESC.
fn show_the_types_on(tour: &mut UiTour, (page, tile): (&str, &str)) {
    let show = |tour: &mut UiTour, size: &str| {
        tour.click_type_on_tile(tile);
        let list: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
        let is_in_place = list.as_ref().is_some_and(|list| list.is_in_place);
        tour.expect(is_in_place, format!("{tile}: its types are not at its block: {list:?}"));
        check_look(tour, &format!("{page} {tile} types{size}"));
        tour.press(&[ESCAPE]);
    };
    show(tour, "");
    tour.at_least_size(|tour| show(tour, LEAST_SIZE));
}

/// The tile of the Mod Matrix with the cursor on a route in its table, at both sizes.
fn show_the_route_at_the_cursor(tour: &mut UiTour) {
    tour.click(ROUTES);
    tour.press(&[DOWN]);
    check_look(tour, ROUTE_AT_THE_CURSOR);
    tour.at_least_size(|tour| {
        check_look(tour, &format!("{ROUTE_AT_THE_CURSOR}{LEAST_SIZE}"));
    });
}

/// The first setting of a panel with several tabs with the cursor on it, in the least window, on each color of the
/// glass.
fn show_a_setting_at_the_cursor(tour: &mut UiTour) {
    wait_for_pictures(tour);
    tour.at_least_size(|tour| {
        tour.press(&[DOWN]);
        check_look(tour, &format!("{SETTING_AT_THE_CURSOR}{LEAST_SIZE}"));
        tour.press(&[NEXT_GLASS]);
        check_look(tour, &format!("{SETTING_AT_THE_CURSOR} on the other glass{LEAST_SIZE}"));
        tour.press(&[NEXT_GLASS]);
    });
}

/// The parts that are drawn in ways of their own, each with its settings, at both sizes; the synth as it was after.
fn show_parts_drawn_their_own_way(tour: &mut UiTour) {
    for (tile, choice) in DRAWN_THEIR_OWN_WAY {
        choose_on_tile(tour, (tile, choice));
        wait_for_pictures(tour);
        check_look(tour, choice);
        tour.at_least_size(|tour| check_look(tour, &format!("{choice}{LEAST_SIZE}")));
    }
    tour.press(&[UNDO; DRAWN_THEIR_OWN_WAY.len()]);
}

/// Each tab of the part that has several, by a click on its name, in each of two modes, at both sizes, and a strumming
/// style; the synth as it was after.
fn show_a_parts_tabs(tour: &mut UiTour) {
    choose_on_tile(tour, WITH_TABS);
    show_a_setting_at_the_cursor(tour);
    show_each_tab(tour, STARTING_MODE);
    show_a_strumming_style(tour);
    let [first, _] = TABS;
    tour.click(first);
    tour.click(MODE_FIELD);
    tour.click(OTHER_MODE);
    tour.click(FRETLESS_FIELD);
    tour.press(&[ENTER]);
    show_each_tab(tour, OTHER_MODE);
    tour.press(&[UNDO, UNDO, UNDO]);
}

/// A strumming style chosen in the window that the button Style over the tiles opens, at both sizes; as it was after.
fn show_a_strumming_style(tour: &mut UiTour) {
    let button = tour.door_window(|window| {
        let buttons = details(window).map(|page| page.tab_row_buttons).unwrap_or_default();
        let style = buttons.iter().find(|placed| placed.button.action == Command::Style);
        style.map(|placed| placed.target)
    });
    let Some(button) = button else {
        return tour.fault("the page has no button Style over its tiles");
    };
    tour.click_place(button, SINGLE_CLICK);
    tour.click(PRESET_FIELD);
    tour.click(MSG_FOLK_STRUM_BAR);
    let (_, part) = WITH_TABS;
    let name = format!("{part} {MSG_TAB_LABEL} window");
    check_look(tour, &name);
    tour.at_least_size(|tour| check_look(tour, &format!("{name}{LEAST_SIZE}")));
    tour.press(&[UNDO, ESCAPE]);
}

fn show_each_tab(tour: &mut UiTour, mode: &str) {
    let (_, part) = WITH_TABS;
    for tab in TABS {
        tour.click(tab);
        wait_for_pictures(tour);
        let name = format!("{part} {mode} {tab}");
        check_look(tour, &name);
        tour.at_least_size(|tour| check_look(tour, &format!("{name}{LEAST_SIZE}")));
    }
}

/// A slot's tile dragged by the pointer over another's and not let go: the block on the pointer names the effect that
/// the slot has, and the other tile is outlined.
fn drag_over(tour: &mut UiTour, (from, effect): (&str, &str), onto: &str) {
    let step = UiDoorStep::DragOver { from: from.to_string(), onto: onto.to_string() };
    let shown: UiDragShown = tour.ask(&step);
    let problem = format!("{from} dragged over {onto} shows {effect}: {shown:?}");
    tour.expect(shown.is_outline_drawn(effect), problem);
}

/// Checks that a slot has an effect, by a drag of its tile put back by ESC.
fn expect_effect(tour: &mut UiTour, slot: (&str, &str)) {
    let onto = if slot.0 == EMPTY { CHORUS.0 } else { EMPTY };
    drag_over(tour, slot, onto);
    tour.press(&[ESCAPE]);
}

/// The tile of one effect dragged onto another's, which swap, then onto an empty one, which takes it; one undo puts back
/// each.
fn drag_an_effect(tour: &mut UiTour) {
    choose_on_tile(tour, CHORUS);
    choose_on_tile(tour, ECHOES);
    drag_over(tour, CHORUS, ECHOES.0);
    check_look(tour, DRAGGED);
    let _: Value = tour.ask(&UiDoorStep::LetGo);
    expect_effect(tour, (CHORUS.0, ECHOES.1));
    expect_effect(tour, (ECHOES.0, CHORUS.1));
    tour.press(&[UNDO]);
    expect_effect(tour, CHORUS);
    expect_effect(tour, ECHOES);
    drag_over(tour, CHORUS, EMPTY);
    let _: Value = tour.ask(&UiDoorStep::LetGo);
    expect_effect(tour, (EMPTY, CHORUS.1));
    tour.press(&[UNDO]);
    expect_effect(tour, CHORUS);
    tour.press(&[UNDO, UNDO]);
}

/// The pages of the engines that show their settings in their own block, each first with the cursor in the block, then
/// with its first effect chosen, whose settings are in the panel, at both sizes.
pub(crate) fn an_engines_block_of_settings_is_shown_beside_a_chosen_effect(tour: &mut UiTour) {
    tour.open_track_page(&crate::first_track());
    for engine in ENGINES_WITH_A_BLOCK {
        tour.click(ENGINE_FIELD);
        tour.click(engine);
        let block = tour.stop().tabs.swap_remove(0);
        tour.click(&block);
        tour.press(&[DOWN]);
        wait_for_pictures(tour);
        stop_at_each_size(tour, engine);
        tour.click(FIRST_EFFECT);
        wait_for_pictures(tour);
        stop_at_each_size(tour, &format!("{engine} with its first effect chosen"));
    }
}

/// How tall the first effect's tile is in the pictures' window and in the least, nothing where the page has none.
#[derive(Debug, Default)]
struct UiEffectTileHeights {
    in_pictures: f64,
    in_least: f64,
}

impl UiEffectTileHeights {
    fn of_page(tour: &mut UiTour) -> UiEffectTileHeights {
        let height = |tour: &mut UiTour| {
            let shown: UiFieldBoxes = tour.ask(&UiDoorStep::Boxes);
            shown.tile_heights.get(FIRST_EFFECT).copied().unwrap_or_default()
        };
        let mut heights =
            UiEffectTileHeights { in_pictures: height(tour), ..UiEffectTileHeights::default() };
        tour.at_least_size(|tour| heights.in_least = height(tour));
        heights
    }

    /// Whether the tile is as tall as another, neither being missing.
    fn is_as_tall_as(&self, other: &UiEffectTileHeights) -> bool {
        let is_alike = |one: f64, other: f64| one > 0.0 && (one - other).abs() < EDGE_GRAIN;
        is_alike(self.in_pictures, other.in_pictures) && is_alike(self.in_least, other.in_least)
    }
}

/// The row of the effects is as tall on the page of each engine that shows its settings in its block, and on a mixer's,
/// as on a synth's, at both sizes.
pub(crate) fn the_effects_row_is_as_tall_on_every_sounds_page_as_on_a_synths(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK);
    let synths = UiEffectTileHeights::of_page(tour);
    let expect_as_tall = |tour: &mut UiTour, page: &str| {
        let shown = UiEffectTileHeights::of_page(tour);
        let problem = format!("{page}: the effects' row is {shown:?} tall, a synth's {synths:?}");
        tour.expect(shown.is_as_tall_as(&synths), problem);
    };
    for engine in ENGINES_WITH_A_BLOCK {
        tour.click(ENGINE_FIELD);
        tour.click(engine);
        expect_as_tall(tour, engine);
    }
    let names = open_mode(tour, UiDescriptionReader::new(), SidebarMode::Mixers);
    for mixer in names {
        tour.click_row(&mixer);
        expect_as_tall(tour, &mixer);
    }
}

/// The tiles of a synth and of a kit, at both sizes.
pub(crate) fn every_tile_of_a_synth_and_of_a_kit_shows_its_part_at_both_sizes(tour: &mut UiTour) {
    tour.open_track_page(MATRIX_TRACK);
    tour.click(TYPE_FIELD);
    tour.click(SYNTH);
    tour.click(PRESET_FIELD);
    tour.click(PRESET);
    show_the_tiles(tour, SYNTH);
    show_the_route_at_the_cursor(tour);
    show_a_route_in_every_slot(tour);
    show_parts_drawn_their_own_way(tour);
    show_a_parts_tabs(tour);
    for tile in WITH_THEIR_TYPES {
        show_the_types_on(tour, (SYNTH, tile));
    }
    show_what_moves(tour);
    drag_an_effect(tour);
    tour.press(&[UNDO, UNDO]);
    tour.open_track_page(KIT_TRACK);
    show_the_tiles(tour, KIT_TRACK);
    let _: Value = tour.ask(&UiDoorStep::Back);
    show_the_types_on_a_mixer(tour);
}

/// The list of the types of an effect slot open on the first mixer's page.
fn show_the_types_on_a_mixer(tour: &mut UiTour) {
    let names = open_mode(tour, UiDescriptionReader::new(), SidebarMode::Mixers);
    let mixer = names.first().map(String::as_str).unwrap_or_default();
    tour.click_row(mixer);
    show_the_types_on(tour, (mixer, FIRST_EFFECT));
}
