// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Mod Matrix tab.
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_model::schema::tables::limits::MATRIX_SLOTS;
use llamatron_screen_reader::reader::{go_to, Screen};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::LFOS;
use llamatron_synthesis::synth::matrix::text::{
    MSG_DESTINATION, MSG_MATRIX_DESTINATION_NAMES, MSG_MATRIX_SOURCE_NAMES, MSG_SOURCE,
};

use super::matrix::sources::{CONTROL_PREFIX, DEFAULT_CC, SOURCES_ONLY};
use super::matrix::{MatrixChoices, SourceCell};
use super::tests::{
    built_in_fish, edit_field, engine_app, field_writing, fish_key, instrument_of, map, sound_of,
};
use super::wiring::Write;
use super::*;
use crate::constants::pages;
use crate::constants::spec::SOURCE_CC;
use crate::document::settings::named_in;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::fields::handlers::EditOutcome;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::screen::drawing::BoxCharacters;
use crate::testing::{test_names, LARGE_HEIGHT, LARGE_WIDTH};

fn matrix_choices(engine: &str, slots: &[Data]) -> MatrixChoices {
    let more = [(LFOS, Data::List(slots.to_vec()))];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(engine, &more))));
    MatrixChoices::of(&sound)
}

#[test]
fn a_midi_cc_source_holds_its_number_on_the_row_under_its_lane() {
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let lane = 1;
    let source = Write::Item(spec::MATRIX, lane, spec::SOURCE);
    let number_cell = Write::Item(spec::MATRIX, lane, SOURCE_CC);
    let source_read = |app: &App| {
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(app).expect(test_names::FISH));
        sound.matrix_route(lane).get(&llamatron_synthesis::synth::matrix::SOURCE)
    };
    let cell_shown =
        |app: &App, write: Write| field_writing(app, write).map(|cell| cell.value().to_string());
    let first = format!("{CONTROL_PREFIX}{DEFAULT_CC}");
    let source_cell = source;
    let handled =
        edit_field(&editor, &mut app, source_cell, Edit::Choice(pages::MIDI_CC.to_string()));
    assert_eq!(source_read(&app), first);
    assert_eq!(handled, EditOutcome::Done, "nothing asked");
    assert_eq!(cell_shown(&app, number_cell), Some(InstrumentEditor::cc_text(DEFAULT_CC)));
    let typed = 20;
    let number_id = number_cell;
    edit_field(&editor, &mut app, number_id, Edit::Number(typed));
    assert_eq!(source_read(&app), format!("{CONTROL_PREFIX}{typed}"));
    edit_field(&editor, &mut app, number_id, Edit::Clear);
    assert_eq!(source_read(&app), first);
    let cleared = field_writing(&app, source).expect("the Source cell");
    let choices = &cleared.choices();
    let before_midi_cc = 2;
    let last_source = choices[choices.len() - before_midi_cc].clone();
    edit_field(&editor, &mut app, source_cell, Edit::Choice(last_source));
    let on_last = field_writing(&app, source).expect("the Source cell");
    assert!(cell_shown(&app, number_cell).is_none(), "no CC row");
    let handled = edit_field(&editor, &mut app, source_cell, on_last.step_edit(1));
    assert_eq!(source_read(&app), first, "] steps onto InstrumentKind::MIDI CC");
    assert_eq!(handled, EditOutcome::Done, "stepping opens nothing");
}

#[test]
fn the_matrix_offers_each_oscillators_destinations_by_the_engine() {
    let names = |engine: &str| -> Vec<String> {
        let field = InstrumentEditor::destination_field(
            MSG_DESTINATION,
            spec::NONE,
            &matrix_choices(engine, &[]),
        );
        field.choice_labels()
    };
    let shown = |key: &str| named_in(MSG_MATRIX_DESTINATION_NAMES, key);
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
    let choices = |field: Field| -> Vec<String> { field.choices() };
    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    for (slots, holds_snail) in [(Vec::new(), false), (vec![snail], true)] {
        let matrix_choices = matrix_choices(spec::BASIC, &slots);
        let cell = SourceCell { label: MSG_SOURCE, current: spec::NONE, via: false };
        let sources = choices(InstrumentEditor::source_field(&cell, &matrix_choices));
        let destinations = choices(InstrumentEditor::destination_field(
            MSG_DESTINATION,
            spec::NONE,
            &matrix_choices,
        ));
        let has = |list: &[String], key: &str| list.iter().any(|choice| choice == key);
        assert_eq!(has(&sources, spec::LFO1_SLOWEST_Z), holds_snail);
        assert_eq!(has(&sources, spec::LFO1), !holds_snail);
        assert_eq!(has(&destinations, spec::LFO1_SLOWER), holds_snail);
        assert_eq!(has(&destinations, spec::LFO1_RATE), !holds_snail);
        assert!(has(&sources, spec::LFO2), "Mod 2 holds an LFO either way");
    }
}

#[test]
fn the_matrix_pickers_name_each_slots_type() {
    use llamatron_synthesis::synth::envelopes::adsr::ADSR;
    use llamatron_synthesis::synth::modulators::snail::SNAIL;

    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    let adsr = map(&[(spec::TYPE, Data::text(spec::ADSR))]);
    let more = [(LFOS, Data::List(vec![snail])), (spec::ENV1, adsr)];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(spec::BASIC, &more))));
    let matrix_choices = MatrixChoices::of(&sound);
    let with_type = |shown: &str, kind: &str| {
        named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[(fill::NAME, shown.into()), (fill::KIND, kind.into())],
        )
    };
    let listed = |field: &Field| field.choice_labels();
    let source_name = |key: &str| named_in(MSG_MATRIX_SOURCE_NAMES, key);
    let cell = SourceCell { label: MSG_SOURCE, current: spec::LFO1_SLOW_X, via: false };
    let source = InstrumentEditor::source_field(&cell, &matrix_choices);
    let sources = listed(&source);
    let first_slot = 1;
    let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, first_slot.into())]);
    let snail_slot = with_type(&slot, SNAIL.shown_name);
    let after_slot = |shown: &str| shown.strip_prefix(&slot).unwrap_or_default().to_string();
    let snail_output = source_name(spec::LFO1_SLOW_X);
    let typed_output = snail_slot.clone() + &after_slot(&snail_output);
    assert!(sources.contains(&typed_output), "{sources:?}");
    let envelope = source_name(spec::ENV1);
    assert!(sources.contains(&with_type(&envelope, ADSR.shown_name)), "{sources:?}");
    assert_eq!(source.value(), snail_output);
    let destination =
        InstrumentEditor::destination_field(MSG_DESTINATION, spec::NONE, &matrix_choices);
    let snail_input = named_in(MSG_MATRIX_DESTINATION_NAMES, spec::LFO1_SLOW);
    let typed_input = snail_slot + &after_slot(&snail_input);
    let destinations = listed(&destination);
    assert!(destinations.contains(&typed_input), "{destinations:?}");
}

#[test]
fn the_matrix_names_its_oscillators_and_keeps_per_note_sh_a_source() {
    let (as_source, as_via) = (false, true);
    let names_of = |engine: &str, via: bool| -> Vec<String> {
        let cell = SourceCell { label: MSG_SOURCE, current: spec::NONE, via };
        let field = InstrumentEditor::source_field(&cell, &matrix_choices(engine, &[]));
        field.choice_labels()
    };
    let first = named_in(MSG_MATRIX_SOURCE_NAMES, spec::OSC);
    let per_note = named_in(MSG_MATRIX_SOURCE_NAMES, SOURCES_ONLY[0]);
    let one = names_of(spec::BASIC, as_source);
    assert_eq!(one.iter().filter(|name| **name == first).count(), 1, "{one:?}");
    let three = names_of(spec::ASHEVILLE, as_source);
    for source in [spec::OSC1, spec::OSC2, spec::OSC3] {
        assert!(three.contains(&named_in(MSG_MATRIX_SOURCE_NAMES, source)), "{three:?}");
    }
    assert_eq!(
        three.iter().filter(|name| **name == first).count(),
        1,
        "Osc 1 once on Asheville: {three:?}"
    );
    assert!(one.contains(&per_note) && !names_of(spec::BASIC, as_via).contains(&per_note));
}

#[test]
fn the_mod_matrix_draws_its_lanes_as_a_table() {
    use llamatron_synthesis::synth::matrix::{text, AMOUNT, DESTINATION, SOURCE, VIA};
    let amount = 30;
    let lane = map(&[
        (spec::SOURCE, Data::text(spec::LFO1)),
        (spec::DESTINATION, Data::text(spec::CUTOFF)),
        (spec::AMOUNT, Data::Whole(amount.into())),
    ]);
    let none = map(&[]);
    let lanes = Data::List(vec![none, lane]);
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[(spec::MATRIX, lanes)])));
    let mut tracker = Tracker::new(app.document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let editor = InstrumentEditor { name: fish_key() };
    let page = FieldPage::new(editor);
    let page_name = HasKeyClass::name(&page).to_string();
    tracker.app.session.chosen_tabs.insert(page_name, synths::MSG_MATRIX_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    let source = named_in(MSG_MATRIX_SOURCE_NAMES, spec::LFO1);
    let destination = named_in(MSG_MATRIX_DESTINATION_NAMES, spec::CUTOFF);
    let routed_lane = 2;
    let lane_two = named(text::MSG_LANE_LABEL, &[(fill::NUMBER, routed_lane.into())]);
    go_to(&mut tracker, &[&source, &destination]);
    let screen = Screen::of(&tracker);
    let shown = screen.lines();
    let headings = [
        SOURCE.short_label().unwrap_or(SOURCE.label()),
        VIA.short_label().unwrap_or(VIA.label()),
        DESTINATION.short_label().unwrap_or(DESTINATION.label()),
        text::MSG_POLARITY_HEADING,
        AMOUNT.short_label().unwrap_or(AMOUNT.label()),
    ];
    assert!(
        shown.iter().any(|line| headings.iter().all(|heading| line.contains(heading))),
        "{shown:#?}"
    );
    let row = screen.cursor_row().expect("the cursor on lane 2");
    assert!(row.contains(&lane_two), "{row}");
    let signed = named(synths::MSG_SIGNED_PERCENT_SHOWN, &[(fill::NUMBER, amount.into())]);
    assert!(row.contains(&signed), "{row}");
    for number in 1..=MATRIX_SLOTS as usize {
        let label = named(text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        let none_label = named_in(MSG_MATRIX_SOURCE_NAMES, spec::NONE);
        assert!(
            shown.iter().any(|line| line.contains(&format!("{label} "))
                && (line.contains(&none_label) || line.contains(&source))),
            "lane {number}: {shown:#?}"
        );
    }
    let range = InstrumentEditor::amount_range(amount, spec::LFO1, spec::BIPOLAR);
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
