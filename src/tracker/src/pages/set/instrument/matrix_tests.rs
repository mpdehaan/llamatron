// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Mod Matrix tab.
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_screen_reader::reader::{go_to, Screen};
use llamatron_session::document::settings::named_in;
use llamatron_session::drawing::BoxCharacters;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::LFOS;
use llamatron_synthesis::effects::tilt_eq;
use llamatron_synthesis::synth::matrix::offered::{destination_names, offered, source_names};
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::matrix::text::{
    MSG_CC_SHOWN, MSG_DESTINATION, MSG_SOURCE, MSG_VIA,
};
use llamatron_synthesis::synth::matrix::{
    Destination, Source, DEFAULT_CONTROL, MATRIX_SLOTS, SOURCE,
};

use super::tests::{built_in_fish, engine_app, fish_key, map, sound_of, tab_named};
use super::*;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::fields::handlers::EditOutcome;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::testing::{test_names, LARGE_HEIGHT, LARGE_WIDTH};

/// The fish playing a type of oscillators and more of a sound's settings.
fn app_of(engine: &str, more: &[(&str, Data)]) -> App {
    engine_app(built_in_fish(sound_of(engine, more)))
}

/// A label of a lane's cell, filled with the lane's number.
fn lane_label(template: &str, lane: usize) -> String {
    named(template, &[(fill::NUMBER, lane.into())])
}

/// The fish's cell of the Mod Matrix tab under a full label.
fn cell_labeled(app: &App, label: &str) -> Option<Field> {
    let rows =
        tab_named(app, synths::MSG_MATRIX_TAB).columns.into_iter().flat_map(|column| column.fields);
    rows.flat_map(|row| row.cells().to_vec()).find(|cell| cell.label == label)
}

/// The Source of a lane of the fish's Mod Matrix, as its route holds it.
fn source_of(app: &App, lane: usize) -> String {
    let editor = InstrumentEditor { name: fish_key() };
    let sound = Sound::of(editor.instrument(app).expect(test_names::FISH));
    sound.synth().list_item::<MatrixRoute>(lane).get(&SOURCE)
}

/// Edits a lane's cell as a key does, saying what it did.
fn edit_cell(app: &mut App, label: &str, edit: Edit) -> Option<EditOutcome> {
    cell_labeled(app, label)?.handle(app, edit)
}

#[test]
fn a_midi_cc_source_holds_its_number_on_the_row_under_its_lane() {
    let mut app = app_of(spec::BASIC, &[]);
    let lane = 1;
    let (source, number) =
        (lane_label(MSG_SOURCE, lane), lane_label(synths::MSG_SLOT_SOURCE_CC_LABEL, lane));
    let cc_shown = |control: i64| named(MSG_CC_SHOWN, &[(fill::NUMBER, control.into())]);
    let cell = cell_labeled(&app, &source).expect("the Source cell");
    let midi_cc_place =
        cell.choice_labels().iter().position(|label| label == synths::MSG_MIDI_CC_CHOICE);
    let midi_cc_place = midi_cc_place.expect("the MIDI CC choice");
    let midi_cc = cell.choices()[midi_cc_place].clone();
    let handled = edit_cell(&mut app, &source, Edit::Choice(midi_cc.clone()));
    assert_eq!(handled, Some(EditOutcome::Done), "nothing asked");
    assert_eq!(source_of(&app, lane), midi_cc);
    let number_shown =
        |app: &App| cell_labeled(app, &number).map(|cell| cell.value().trim().to_string());
    assert_eq!(number_shown(&app), Some(cc_shown(DEFAULT_CONTROL)));
    let typed = 20;
    edit_cell(&mut app, &number, Edit::Number(typed));
    assert_eq!(number_shown(&app), Some(cc_shown(typed)));
    edit_cell(&mut app, &number, Edit::Clear);
    assert_eq!(source_of(&app, lane), midi_cc);
    let choices = cell_labeled(&app, &source).expect("the Source cell").choices();
    let before_midi_cc = choices[midi_cc_place - 1].clone();
    edit_cell(&mut app, &source, Edit::Choice(before_midi_cc));
    assert!(number_shown(&app).is_none(), "no CC row");
    let step = cell_labeled(&app, &source).expect("the Source cell").step_edit(1);
    let handled = edit_cell(&mut app, &source, step);
    assert_eq!(source_of(&app, lane), midi_cc, "] steps onto MIDI CC");
    assert_eq!(handled, Some(EditOutcome::Done), "stepping opens nothing");
}

/// The Source, Via and Moves pickers list their choices by name, ignoring case, (none) first, whatever kinds of
/// modulator and effect the sound holds.
#[test]
fn every_matrix_picker_lists_its_choices_by_name() {
    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    let effect = |kind: &str| map(&[(spec::EFFECT, Data::text(kind))]);
    let blocks = Data::List(vec![effect(spec::ROTARY), effect(tilt_eq::constants::NAME)]);
    let app = app_of(spec::BASIC, &[(LFOS, Data::List(vec![snail])), (spec::EFFECTS, blocks)]);
    let none = named_in(source_names(), spec::NONE);
    for template in [MSG_SOURCE, MSG_VIA, MSG_DESTINATION] {
        let labels =
            cell_labeled(&app, &lane_label(template, 1)).expect("the cell").choice_labels();
        let mut sorted = labels[1..].to_vec();
        sorted.sort_by_key(|label| label.to_lowercase());
        assert_eq!(labels[0], none, "{template}");
        assert_eq!(labels[1..], sorted[..], "{template}");
    }
}

#[test]
fn the_matrix_offers_each_oscillators_destinations_by_the_engine() {
    let names = |engine: &str| -> Vec<String> {
        let app = app_of(engine, &[]);
        cell_labeled(&app, &lane_label(MSG_DESTINATION, 1)).expect("the Moves cell").choice_labels()
    };
    let shown = |key: &str| named_in(destination_names(), key);
    let asheville = names(spec::ASHEVILLE);
    let one = names(spec::BASIC);
    assert!(
        asheville.contains(&shown(spec::OSC2_PITCH)) && !asheville.contains(&shown(spec::PITCH))
    );
    assert!(one.contains(&shown(spec::PITCH)) && !one.contains(&shown(spec::OSC2_PITCH)));
    assert!(asheville.contains(&shown(spec::CUTOFF)) && one.contains(&shown(spec::CUTOFF)));
}

#[test]
fn the_matrix_offers_what_each_modulators_slot_holds() {
    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    for (slots, holds_snail) in [(Vec::new(), false), (vec![snail], true)] {
        let app = app_of(spec::BASIC, &[(LFOS, Data::List(slots))]);
        let choices = |template: &str| {
            cell_labeled(&app, &lane_label(template, 1)).expect("the cell").choices()
        };
        let (sources, destinations) = (choices(MSG_SOURCE), choices(MSG_DESTINATION));
        let has = |list: &[String], key: &str| list.iter().any(|choice| choice == key);
        assert_eq!(has(&sources, source_word(Source::Snail(0, 0))), holds_snail);
        assert_eq!(has(&sources, source_word(Source::Lfo(0))), !holds_snail);
        assert_eq!(has(&destinations, destination_word(Destination::Weight(0, 1))), holds_snail);
        assert_eq!(has(&destinations, destination_word(Destination::Rate(0))), !holds_snail);
        assert!(has(&sources, source_word(Source::Lfo(1))), "Mod 2 holds an LFO either way");
    }
}

#[test]
fn the_matrix_pickers_name_each_slots_type() {
    use llamatron_synthesis::synth::envelopes::adsr::ADSR;
    use llamatron_synthesis::synth::modulators::snail::SNAIL;

    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    let adsr = map(&[(spec::TYPE, Data::text(spec::ADSR))]);
    let lanes =
        Data::List(vec![map(&[(spec::SOURCE, Data::text(source_word(Source::Snail(0, 0))))])]);
    let more = [(LFOS, Data::List(vec![snail])), (spec::ENV1, adsr), (spec::MATRIX, lanes)];
    let app = app_of(spec::BASIC, &more);
    let with_type = |shown: &str, kind: &str| {
        named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[(fill::NAME, shown.into()), (fill::KIND, kind.into())],
        )
    };
    let source_name = |key: &str| named_in(source_names(), key);
    let source = cell_labeled(&app, &lane_label(MSG_SOURCE, 1)).expect("the Source cell");
    let sources = source.choice_labels();
    let first_slot = 1;
    let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, first_slot.into())]);
    let snail_slot = with_type(&slot, SNAIL.shown_name);
    let after_slot = |shown: &str| shown.strip_prefix(&slot).unwrap_or_default().to_string();
    let snail_output = source_name(source_word(Source::Snail(0, 0)));
    let typed_output = snail_slot.clone() + &after_slot(&snail_output);
    assert!(sources.contains(&typed_output), "{sources:?}");
    let envelope = source_name(spec::ENV1);
    assert!(sources.contains(&with_type(&envelope, ADSR.shown_name)), "{sources:?}");
    assert_eq!(source.value(), snail_output);
    let destination = cell_labeled(&app, &lane_label(MSG_DESTINATION, 1)).expect("the Moves cell");
    let snail_input = named_in(destination_names(), destination_word(Destination::Weight(0, 0)));
    let typed_input = snail_slot + &after_slot(&snail_input);
    let destinations = destination.choice_labels();
    assert!(destinations.contains(&typed_input), "{destinations:?}");
}

#[test]
fn the_matrix_names_its_oscillators_and_keeps_per_note_sh_a_source() {
    let names_of = |engine: &str, template: &str| -> Vec<String> {
        let app = app_of(engine, &[]);
        cell_labeled(&app, &lane_label(template, 1)).expect("the cell").choice_labels()
    };
    let first = named_in(source_names(), spec::OSC);
    let per_note = named_in(source_names(), spec::RANDOM);
    let one = names_of(spec::BASIC, MSG_SOURCE);
    assert_eq!(one.iter().filter(|name| **name == first).count(), 1, "{one:?}");
    let three = names_of(spec::ASHEVILLE, MSG_SOURCE);
    for source in [spec::OSC1, spec::OSC2, spec::OSC3] {
        assert!(three.contains(&named_in(source_names(), source)), "{three:?}");
    }
    assert_eq!(
        three.iter().filter(|name| **name == first).count(),
        1,
        "Osc 1 once on Asheville: {three:?}"
    );
    assert!(one.contains(&per_note) && !names_of(spec::BASIC, MSG_VIA).contains(&per_note));
}

#[test]
fn the_mod_matrix_draws_its_lanes_as_a_table() {
    use llamatron_synthesis::synth::matrix::{text, AMOUNT, DESTINATION, POLARITY, VIA};
    let amount = 30;
    let lane = map(&[
        (spec::SOURCE, Data::text(source_word(Source::Lfo(0)))),
        (spec::DESTINATION, Data::text(spec::CUTOFF)),
        (spec::AMOUNT, Data::Whole(amount.into())),
    ]);
    let none = map(&[]);
    let lanes = Data::List(vec![none, lane]);
    let app = app_of(spec::BASIC, &[(spec::MATRIX, lanes)]);
    let mut tracker = Tracker::new(app.session.document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let editor = InstrumentEditor { name: fish_key() };
    let page = FieldPage::new(editor);
    let page_name = HasKeyClass::name(&page).to_string();
    tracker.app.view.chosen_tabs.insert(page_name, synths::MSG_MATRIX_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    let source = named_in(source_names(), source_word(Source::Lfo(0)));
    let destination = named_in(destination_names(), spec::CUTOFF);
    let routed_lane = 2;
    let lane_two = named(text::MSG_LANE_LABEL, &[(fill::NUMBER, routed_lane.into())]);
    go_to(&mut tracker, &[&source, &destination]);
    let screen = Screen::of(&tracker);
    let shown = screen.lines();
    let headings = [
        SOURCE.short_label().unwrap_or(SOURCE.label()),
        VIA.short_label().unwrap_or(VIA.label()),
        DESTINATION.short_label().unwrap_or(DESTINATION.label()),
        POLARITY.short_label().unwrap_or(POLARITY.label()),
        AMOUNT.short_label().unwrap_or(AMOUNT.label()),
    ];
    assert!(
        shown.iter().any(|line| headings.iter().all(|heading| line.contains(heading))),
        "{shown:#?}"
    );
    let row = screen.cursor_row().expect("the cursor on lane 2");
    assert!(row.contains(&lane_two), "{row}");
    let signed =
        |amount: i64| named(synths::MSG_SIGNED_PERCENT_SHOWN, &[(fill::NUMBER, amount.into())]);
    assert!(row.contains(&signed(amount)), "{row}");
    for number in 1..=MATRIX_SLOTS as usize {
        let label = named(text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        let none_label = named_in(source_names(), spec::NONE);
        assert!(
            shown.iter().any(|line| line.contains(&format!("{label} "))
                && (line.contains(&none_label) || line.contains(&source))),
            "lane {number}: {shown:#?}"
        );
    }
    let range = named(
        synths::MSG_PERCENT_RANGE_SHOWN,
        &[
            (fill::LOW, signed(-amount).as_str().into()),
            (fill::HIGH, signed(amount).as_str().into()),
        ],
    );
    let said = named(
        text::MSG_ROUTE_REMARK,
        &[
            (fill::SOURCE, source.as_str().into()),
            (fill::DESTINATION, destination.as_str().into()),
            (fill::RANGE, range.as_str().into()),
        ],
    );
    let edge = shown.iter().find(|line| line.contains(&said)).expect("the lane's route said");
    assert!(edge.starts_with(BoxCharacters::BOTTOM_LEFT), "{edge}");
}

/// The word a route names a source by, as the parts offer it.
fn source_word(reads: Source) -> &'static str {
    let offer = offered().sources.iter().find(|offer| offer.what == reads);
    &offer.expect("a source the parts offer").word
}

/// The word a route names a destination by, as the parts offer it.
fn destination_word(moves: Destination) -> &'static str {
    let offer = offered().destinations.iter().find(|offer| offer.what == moves);
    &offer.expect("a destination the parts offer").word
}
