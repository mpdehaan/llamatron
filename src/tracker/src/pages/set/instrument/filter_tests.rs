// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Filter tab.
use llamatron_core::data::Data;
use llamatron_screen_reader::reader::Screen;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::filters::text::MSG_CUTOFF;

use super::tests::{
    built_in_fish, edit_labeled, engine_app, field_labeled, fish_key, map, sound_of,
};
use super::values::part_label;
use super::*;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::testing::{LARGE_HEIGHT, LARGE_WIDTH};

fn ladder_filter(cutoff: i64) -> Data {
    map(&[(spec::TYPE, Data::text(spec::LADDER)), (spec::CUTOFF, Data::Whole(cutoff.into()))])
}

/// The fish's instrument page, opened on its Filter tab.
fn on_the_filter_tab(sound: Data) -> Tracker {
    let mut tracker = Tracker::new(engine_app(built_in_fish(sound)).document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let page = FieldPage::new(InstrumentEditor { name: fish_key() });
    let page_name = HasKeyClass::name(&page).to_string();
    tracker.app.session.chosen_tabs.insert(page_name, synths::MSG_FILTER_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    tracker
}

/// The Cutoff row as drawn, and whether it shows a number of hertz.
fn shows_cutoff(tracker: &Tracker, cutoff: i64) -> bool {
    let screen = Screen::of(tracker);
    let row = screen.row_with(MSG_CUTOFF).expect("the filter shows its Cutoff");
    row.contains(&named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, cutoff.into())]))
}

#[test]
fn a_filter_cutoff_shows_in_hertz() {
    let cutoff = 1200;
    let ladder = sound_of(spec::BASIC, &[(SoundWords::FILTER, ladder_filter(cutoff))]);
    assert!(shows_cutoff(&on_the_filter_tab(ladder), cutoff));
}

#[test]
fn a_cutoff_set_to_its_filters_own_default_over_an_engine_that_starts_it_elsewhere_shows_and_plays_as_set(
) {
    let (engines_cutoff, filters_own) = (400, 1200);
    let mut tracker = on_the_filter_tab(sound_of(spec::OH3, &[]));
    assert!(shows_cutoff(&tracker, engines_cutoff), "the Oh3 starts its filter at 400 Hz");
    let cutoff = part_label(SoundWords::FILTER, MSG_CUTOFF);
    edit_labeled(&mut tracker.app, &cutoff, Edit::Number(filters_own));
    tracker.process_requests();
    assert!(
        shows_cutoff(&tracker, filters_own),
        "set to the filter's own default, it shows as set"
    );
    let instrument = tracker.app.document.setlist().instrument(&fish_key()).expect("the fish");
    let played = Sound::of(instrument).synth().part_value(SoundWords::FILTER, spec::CUTOFF);
    assert_eq!(played, Data::Whole(filters_own.into()), "and plays as set");
}

/// The full label of a part's Type field.
fn type_of(part: &str) -> String {
    part_label(part, synths::MSG_PART_TYPE_LABEL)
}

/// Whether a connection's switch is drawn on: a field of the label that shows its mark on.
fn is_connection_visible(app: &App, label: &str) -> bool {
    let field = field_labeled(app, label).expect("the toggle is drawn");
    field.value() == marks::MSG_TOGGLE_ON
}

#[test]
fn choosing_a_low_pass_gate_switches_its_connections_off_in_one_undo_step() {
    use llamatron_synthesis::synth::{amp, low_pass_gate};
    let on = true;
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    // Each edit is a step, as a key leaves one.
    app.document.record_edit();
    let (to_amp, to_filter) = (synths::MSG_TO_AMP_LABEL, synths::MSG_TO_FILTER_LABEL);
    assert!(is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter));
    let amp_type = type_of(spec::AMP);
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_labeled(&mut app, to_amp, Edit::Toggle(!on));
    edit_labeled(&mut app, to_amp, Edit::Toggle(on));
    app.document.record_edit();
    edit_labeled(&mut app, &amp_type, Edit::Choice(gate.clone()));
    app.document.record_edit();
    assert!(
        !is_connection_visible(&app, to_amp),
        "choosing the low-pass gate hides To Amp, even when a person had switched it On"
    );
    assert!(!is_connection_visible(&app, to_filter));
    app.document.undo();
    assert!(
        is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter),
        "one undo step"
    );
    edit_labeled(&mut app, &amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_labeled(&mut app, &amp_type, Edit::Choice(amp::clean::CLEAN.name.to_string()));
    app.document.record_edit();
    assert!(
        is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter),
        "back on"
    );
    edit_labeled(&mut app, to_amp, Edit::Toggle(false));
    app.document.record_edit();
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_labeled(&mut app, &amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_labeled(&mut app, &amp_type, Edit::Choice(amp::clean::CLEAN.name.to_string()));
    app.document.record_edit();
    assert!(!is_connection_visible(&app, to_amp), "switched off by hand, it stays off");
}

#[test]
fn to_filter_is_hidden_while_the_filter_tab_holds_the_low_pass_gate() {
    use llamatron_synthesis::synth::{filters, low_pass_gate};
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let to_filter = synths::MSG_TO_FILTER_LABEL;
    let filter_type = type_of(SoundWords::FILTER);
    let in_filter = low_pass_gate::IN_FILTER.name.to_string();
    edit_labeled(&mut app, &filter_type, Edit::Choice(in_filter));
    assert!(field_labeled(&app, to_filter).is_none(), "nothing for To Filter to reach");
    let ladder = filters::ladder::LADDER.name.to_string();
    edit_labeled(&mut app, &filter_type, Edit::Choice(ladder));
    assert!(is_connection_visible(&app, to_filter), "back with a filter, on again");
    let in_amp = low_pass_gate::IN_AMP.name.to_string();
    edit_labeled(&mut app, &type_of(spec::AMP), Edit::Choice(in_amp));
    assert!(field_labeled(&app, to_filter).is_some(), "a filter still stands on the Filter tab");
    assert!(
        !is_connection_visible(&app, to_filter),
        "switched off by the low-pass gate on the Amp tab"
    );
}
