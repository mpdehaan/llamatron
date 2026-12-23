// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's routes as a person changes the parts they name: a route stays where the new part has the same
//! source or the same setting to move, and leaves with the part where it has not, one undo bringing both back; and a
//! route's pickers offer only what the instrument's parts have.

use llamatron_model::objects::song::NewTrack;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::input::key::Key;
use llamatron_strings::synths::{
    MSG_ENVELOPES_TAB, MSG_FILTER_TAB, MSG_FX_TAB, MSG_LFOS_TAB, MSG_MATRIX_TAB,
    MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL,
};

use super::instrument_page::{cell_label, open_instrument_tab, table};
use super::track_id;
use crate::testing::constants::{MATRIX_TRACK, UNDO_KEY};
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

/// The columns of the Mod Matrix's table the tests choose in, and what a cell that names nothing shows.
const SOURCE_COLUMN: usize = 0;
const VIA_COLUMN: usize = 1;
const MOVES_COLUMN: usize = 2;
const NOTHING: &str = "(none)";
/// The lanes the tests put routes in: the tests' track's one route stands in the first.
const FIRST_LANE: usize = 0;
const SECOND_LANE: usize = 1;
const THIRD_LANE: usize = 2;
/// The part a type is chosen for, by the heading over its Type, and the first effect block, by its label.
const ENV_2: Option<&str> = Some("Env 2 (filter)");
const MOD_2: Option<&str> = Some("Mod 2");
const FX_1: &str = "FX 1";
/// The types the tests choose, as their pickers show them.
const BASIC: &str = "Basic";
const ASHEVILLE: &str = "Asheville";
const GROWL: &str = "Growl";
const ORGAN: &str = "Organ";
const DRONE: &str = "Drone";
const SID: &str = "SID";
const ULTRASAWRUS: &str = "Ultrasawrus";
const LADDER: &str = "Ladder";
/// What the tests' routes read and move, as the pickers and the table's cells show them.
const MOD_1_CHOICE: &str = "Mod 1 (LFO)";
const MOD_1: &str = "Mod 1";
const CUTOFF: &str = "Filter / Cutoff";
const VELOCITY: &str = "Velocity";
/// The kit's track the tests add.
const MADE_KIT: &str = "made kit";

/// The routes shown where no lane holds one.
const NO_ROUTES: Vec<Vec<String>> = Vec::new();

/// A route as its lane's cells show it, what it reads, what scales it and what it moves, nothing scaling it.
fn shown(source: &str, moves: &str) -> Vec<String> {
    [source, NOTHING, moves].map(str::to_string).to_vec()
}

fn click_tab(reader: &mut UiDescriptionReader, tab: &str) {
    assert!(reader.click(tab, UiClickCount::Single), "the page shows its {tab} tab");
}

/// The routes the instrument's Mod Matrix tab shows, by lane, those of its lanes that hold one.
fn routes(reader: &mut UiDescriptionReader) -> Vec<Vec<String>> {
    click_tab(reader, MSG_MATRIX_TAB);
    let lanes = table(reader).rows.into_iter().map(|row| {
        let shown = |column: usize| {
            let cell = row.cells.get(column).cloned().flatten();
            cell.map(|field| field.value_text).unwrap_or_default()
        };
        [SOURCE_COLUMN, VIA_COLUMN, MOVES_COLUMN].map(shown).to_vec()
    });
    lanes.filter(|lane| lane.iter().any(|cell| cell != NOTHING)).collect()
}

/// The picker of a lane's cell opened, by the places of the lane and of its column from 0.
fn open_picker(reader: &mut UiDescriptionReader, lane: usize, column: usize) {
    click_tab(reader, MSG_MATRIX_TAB);
    let label = cell_label(&table(reader), lane, column);
    assert!(reader.click(&label, UiClickCount::Single), "{label} is shown");
}

/// A lane's route chosen in its pickers, by the names they show: what it reads and what it moves.
fn choose_route(reader: &mut UiDescriptionReader, lane: usize, (source, moves): (&str, &str)) {
    for (column, choice) in [(SOURCE_COLUMN, source), (MOVES_COLUMN, moves)] {
        open_picker(reader, lane, column);
        let offered = reader.subwindow_rows();
        assert!(reader.click_subwindow_row(choice), "{choice} is offered of {offered:?}");
    }
}

/// What the picker of the first lane's cell in a column offers.
fn offered(reader: &mut UiDescriptionReader, column: usize) -> Vec<String> {
    open_picker(reader, FIRST_LANE, column);
    let rows = reader.subwindow_rows();
    reader.press(Key::Escape);
    rows
}

/// A part's type chosen in its picker on its tab, by the heading over its Type.
fn choose_type(reader: &mut UiDescriptionReader, (tab, heading): (&str, Option<&str>), kind: &str) {
    click_tab(reader, tab);
    let field = reader.field_place(heading, MSG_PART_TYPE_LABEL);
    assert!(reader.click_place(&field, UiClickCount::Single), "{tab} shows its Type");
    assert!(reader.click_subwindow_row(kind), "Type offers {kind}");
}

/// The first effect block's effect chosen in its picker.
fn choose_effect(reader: &mut UiDescriptionReader, effect: &str) {
    click_tab(reader, MSG_FX_TAB);
    assert!(reader.click(FX_1, UiClickCount::Single), "the FX tab shows {FX_1}");
    assert!(reader.click_subwindow_row(effect), "{FX_1} offers {effect}");
}

/// The tests' track's instrument with a type of oscillators, a Ladder filter and no other route than one, in the first
/// lane.
fn with_route(oscillators: &str, route: (&str, &str)) -> UiDescriptionReader {
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), oscillators);
    choose_type(&mut reader, (MSG_FILTER_TAB, None), LADDER);
    choose_route(&mut reader, FIRST_LANE, route);
    reader
}

/// A route from Env 2 to the filter's Cutoff stays when Env 2 changes from an AR to an ADSR, and leaves when Env 2 is
/// off.
#[test]
fn an_envelopes_route_stays_through_another_type_and_leaves_with_the_envelope() {
    let env_2 = (MSG_ENVELOPES_TAB, ENV_2);
    let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
    choose_type(&mut reader, (MSG_FILTER_TAB, None), LADDER);
    choose_type(&mut reader, env_2, "AR");
    choose_route(&mut reader, FIRST_LANE, ("Env 2 (AR)", CUTOFF));
    choose_type(&mut reader, env_2, "ADSR");
    assert_eq!(routes(&mut reader), [shown("Env 2", CUTOFF)]);
    choose_type(&mut reader, env_2, "(off)");
    assert_eq!(routes(&mut reader), NO_ROUTES);
}

/// A route from Mod 1 to the filter's Cutoff stays when the filter changes from a Ladder to a Growl, and leaves when
/// the filter does.
#[test]
fn a_route_to_the_cutoff_stays_through_another_filter_and_leaves_with_the_filter() {
    let mut reader = with_route(ASHEVILLE, (MOD_1_CHOICE, CUTOFF));
    choose_type(&mut reader, (MSG_FILTER_TAB, None), GROWL);
    assert_eq!(routes(&mut reader), [shown(MOD_1, CUTOFF)]);
    choose_type(&mut reader, (MSG_FILTER_TAB, None), NOTHING);
    assert_eq!(routes(&mut reader), NO_ROUTES);
}

/// A route to Osc 1's pitch stays when the oscillators change from Asheville to Growl, which has an Osc 1 pitch too.
#[test]
fn a_route_to_osc_1s_pitch_stays_through_oscillators_that_have_one() {
    let pitch = "Osc 1 / Pitch";
    let mut reader = with_route(ASHEVILLE, (MOD_1_CHOICE, pitch));
    choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), GROWL);
    assert_eq!(routes(&mut reader), [shown(MOD_1, pitch)]);
}

/// Vibrato and a route to the pulse width stay when the oscillators change from Basic to Asheville, whose oscillators
/// all follow the note's pitch and the voice's pulse width.
#[test]
fn vibrato_and_a_swept_pulse_width_stay_from_basic_to_asheville() {
    let (pitch, pulse_width) = ("Osc (All) / Pitch", "Osc (All) / Pulse Width");
    let mut reader = with_route(BASIC, (MOD_1_CHOICE, pitch));
    choose_route(&mut reader, SECOND_LANE, (MOD_1_CHOICE, pulse_width));
    choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), ASHEVILLE);
    assert_eq!(routes(&mut reader), [shown(MOD_1, pitch), shown(MOD_1, pulse_width)]);
}

/// Vibrato to Osc (All) and to Osc 1, made on SID, whose one oscillator is both, goes on under Asheville, which has an
/// Osc 1 of its own, and back on SID; under Ultrasawrus, which numbers no oscillator, the route to Osc 1 leaves and the
/// one to Osc (All) stays.
#[test]
fn routes_to_osc_all_and_to_osc_1_go_on_from_sid_to_asheville_and_back() {
    let (all, first) = ("Osc (All) / Pitch", "Osc 1 / Pitch");
    let of_oscillators = (MSG_OSCILLATORS_TAB, None);
    let mut reader = with_route(SID, (MOD_1_CHOICE, all));
    choose_route(&mut reader, SECOND_LANE, (MOD_1_CHOICE, first));
    let both = [shown(MOD_1, all), shown(MOD_1, first)];
    for kind in [ASHEVILLE, SID] {
        choose_type(&mut reader, of_oscillators, kind);
        assert_eq!(routes(&mut reader), both, "under {kind}");
    }
    choose_type(&mut reader, of_oscillators, ULTRASAWRUS);
    assert_eq!(routes(&mut reader), [shown(MOD_1, all)]);
}

/// A route to Osc 2's Detune goes on from Asheville to Growl, whose picker shows that name once.
#[test]
fn a_route_to_osc_2s_detune_goes_on_under_growl_which_lists_it_once() {
    let detune = "Osc 2 / Detune";
    let mut reader = with_route(ASHEVILLE, (MOD_1_CHOICE, detune));
    choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), GROWL);
    assert_eq!(routes(&mut reader), [shown(MOD_1, detune)]);
    let listed = offered(&mut reader, MOVES_COLUMN);
    assert_eq!(listed.iter().filter(|name| *name == detune).count(), 1, "{listed:?}");
}

/// A route goes on from one type of oscillators to every other that shows the name of what it moves, and back.
#[test]
fn a_route_goes_on_under_other_oscillators_that_show_the_name_it_moves() {
    let shown_by_both = [
        (ULTRASAWRUS, DRONE, "Osc / Spread"),
        (ULTRASAWRUS, DRONE, "Osc / Sub"),
        (DRONE, GROWL, "Osc / Drift"),
        (BASIC, GROWL, "Osc 1 / Level"),
        (DRONE, GROWL, "Osc 2 / Detune"),
    ];
    for (first, second, moves) in shown_by_both {
        for (before, after) in [(first, second), (second, first)] {
            let mut reader = with_route(before, (MOD_1_CHOICE, moves));
            choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), after);
            assert_eq!(routes(&mut reader), [shown(MOD_1, moves)], "from {before} to {after}");
        }
    }
}

/// The pickers list all of the oscillators together right before Osc 1: Osc (All), then Osc 1, Osc 2 and Osc 3 to read,
/// and Osc (All) / Detune, Fine, Pitch and Pulse Width before Osc 1 / Detune to move.
#[test]
fn a_routes_pickers_list_all_the_oscillators_right_before_the_first() {
    let mut reader = with_route(ASHEVILLE, (MOD_1_CHOICE, CUTOFF));
    let mut listed_from_all = |column: usize, count: usize| {
        let names = offered(&mut reader, column);
        let first = names.iter().position(|name| name.starts_with("Osc (All)"));
        names[first.expect("Osc (All) is offered")..][..count].to_vec()
    };
    let read = ["Osc (All)", "Osc 1", "Osc 2", "Osc 3"];
    assert_eq!(listed_from_all(SOURCE_COLUMN, read.len()), read);
    let moved = [
        "Osc (All) / Detune",
        "Osc (All) / Fine",
        "Osc (All) / Pitch",
        "Osc (All) / Pulse Width",
        "Osc 1 / Detune",
    ];
    assert_eq!(listed_from_all(MOVES_COLUMN, moved.len()), moved);
}

/// A route to an Organ's 16' drawbar leaves when the oscillators change to a Drone, with no message, the route in the
/// next lane staying there, and one undo brings back the Organ and the route.
#[test]
fn a_route_to_a_drawbar_leaves_with_the_organ_and_one_undo_brings_both_back() {
    let drawbar = "Osc / 16'";
    let mut reader = with_route(ORGAN, (MOD_1_CHOICE, drawbar));
    choose_route(&mut reader, SECOND_LANE, (MOD_1_CHOICE, CUTOFF));
    let before = reader.status().cloned();
    choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), DRONE);
    assert_eq!(reader.status().cloned(), before, "no message says so");
    assert!(!reader.is_subwindow_open(), "no dialog says so");
    assert_eq!(routes(&mut reader), [shown(MOD_1, CUTOFF)]);
    let lane = cell_label(&table(&reader), SECOND_LANE, SOURCE_COLUMN);
    assert_eq!(reader.value(&lane), Some(MOD_1), "in the lane it stood in");
    reader.press(UNDO_KEY);
    assert_eq!(routes(&mut reader), [shown(MOD_1, drawbar), shown(MOD_1, CUTOFF)]);
    click_tab(&mut reader, MSG_OSCILLATORS_TAB);
    assert_eq!(reader.value(MSG_PART_TYPE_LABEL), Some(ORGAN), "the Organ came back with it");
}

/// Mod 2 changed from an LFO to a Snail takes with it the routes that read the LFO, move its rate or are scaled by it;
/// Mod 1's stays.
#[test]
fn an_lfos_routes_leave_with_it_and_another_lfos_stay() {
    let mod_2 = "Mod 2 (LFO)";
    let mut reader = with_route(ASHEVILLE, (MOD_1_CHOICE, CUTOFF));
    choose_route(&mut reader, SECOND_LANE, (mod_2, CUTOFF));
    choose_route(&mut reader, THIRD_LANE, (MOD_1_CHOICE, "Mod 2 (LFO) / Rate"));
    let scaled_lane = 3;
    choose_route(&mut reader, scaled_lane, (MOD_1_CHOICE, "Amp / Level"));
    open_picker(&mut reader, scaled_lane, VIA_COLUMN);
    assert!(reader.click_subwindow_row(mod_2), "Via offers {mod_2}");
    let every_route = 4;
    assert_eq!(routes(&mut reader).len(), every_route);
    choose_type(&mut reader, (MSG_LFOS_TAB, MOD_2), "Snail");
    assert_eq!(routes(&mut reader), [shown(MOD_1, CUTOFF)]);
}

/// A route to an effect's knob stays when another effect with that knob takes its place, and leaves when one without it
/// does, or when the block is emptied.
#[test]
fn a_route_to_an_effects_knob_stays_with_an_effect_that_has_it_and_leaves_with_one_that_has_not() {
    let knob = "FX 1 / Low Freq";
    for without_it in ["Rotary", "(empty)"] {
        let mut reader = open_instrument_tab(MATRIX_TRACK, MSG_MATRIX_TAB);
        choose_effect(&mut reader, "Program EQ");
        choose_route(&mut reader, FIRST_LANE, (MOD_1_CHOICE, knob));
        choose_effect(&mut reader, "Shelf EQ");
        assert_eq!(routes(&mut reader), [shown(MOD_1, knob)]);
        choose_effect(&mut reader, without_it);
        assert_eq!(routes(&mut reader), NO_ROUTES, "under {without_it}");
    }
}

/// The tests' set with a kit's track added last, its instrument made of a synth's sound that has three envelopes.
fn with_a_kit_made_of_a_synth() -> UiWindow {
    let mut window = test_window();
    let synth = window.session.document.song().track(track_id(&window, MATRIX_TRACK));
    let synth = synth.expect("the tests' track").own_instrument().clone();
    let added = window.session.edit(|scope, _| {
        let track = NewTrack { place: None, name: MADE_KIT, kind: TrackType::Kit };
        Ok(scope.song().map(|song| song.add_track(&track, synth)))
    });
    added.expect("the track is added").expect("the set has its song");
    window
}

/// A kit's Source and Via list no envelope, since a kit has none, though its instrument was a synth's with three; they
/// list what a kit's hits have, such as Velocity.
#[test]
fn a_kits_pickers_list_no_envelope() {
    let mut reader = UiDescriptionReader::of(with_a_kit_made_of_a_synth());
    assert!(reader.open_instrument(MADE_KIT), "the kit's Instrument page opens");
    for column in [SOURCE_COLUMN, VIA_COLUMN] {
        let sources = offered(&mut reader, column);
        assert!(sources.iter().any(|name| name == VELOCITY), "{sources:?}");
        assert!(!sources.iter().any(|name| name.starts_with("Env")), "{sources:?}");
    }
}

/// A route's pickers offer only what the instrument's parts have: the Cutoff with a filter alone, the Organ's drawbars
/// with the Organ alone, and Env 2, as a Source and as a Via, with an envelope in its place alone.
#[test]
fn a_routes_pickers_offer_only_what_the_instruments_parts_have() {
    let drawbar = "Osc / 16'".to_string();
    let env_2 = (MSG_ENVELOPES_TAB, ENV_2);
    let is_env_2 = |name: &String| name.starts_with("Env 2");
    let mut reader = with_route(ORGAN, (MOD_1_CHOICE, CUTOFF));
    choose_type(&mut reader, env_2, "ADSR");
    let moves = offered(&mut reader, MOVES_COLUMN);
    assert!(moves.contains(&drawbar) && moves.contains(&CUTOFF.to_string()), "{moves:?}");
    for column in [SOURCE_COLUMN, VIA_COLUMN] {
        assert!(offered(&mut reader, column).iter().any(is_env_2), "Env 2 is there to read");
    }
    choose_type(&mut reader, (MSG_OSCILLATORS_TAB, None), DRONE);
    choose_type(&mut reader, (MSG_FILTER_TAB, None), NOTHING);
    choose_type(&mut reader, env_2, "(off)");
    let moves = offered(&mut reader, MOVES_COLUMN);
    assert!(!moves.contains(&drawbar) && !moves.contains(&CUTOFF.to_string()), "{moves:?}");
    for column in [SOURCE_COLUMN, VIA_COLUMN] {
        let sources = offered(&mut reader, column);
        assert!(!sources.iter().any(is_env_2), "{sources:?}");
    }
}
