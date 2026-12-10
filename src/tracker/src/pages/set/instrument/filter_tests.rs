// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Filter tab.
use llamatron_core::data::Data;
use llamatron_screen_reader::reader::Screen;
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::filters::text::MSG_CUTOFF;

use super::tests::{built_in_fish, edit_field, engine_app, field_writing, fish_key, map, sound_of};
use super::wiring::Write;
use super::*;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::testing::{LARGE_HEIGHT, LARGE_WIDTH};

fn ladder_filter(cutoff: i64) -> Data {
    map(&[(spec::TYPE, Data::text(spec::LADDER)), (spec::CUTOFF, Data::Whole(cutoff.into()))])
}

#[test]
fn a_filter_cutoff_shows_in_hertz() {
    let cutoff = 1200;
    let ladder = sound_of(spec::BASIC, &[(SoundSetting::FILTER, ladder_filter(cutoff))]);
    let mut tracker = Tracker::new(engine_app(built_in_fish(ladder)).document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let page = FieldPage::new(InstrumentEditor { name: fish_key() });
    let page_name = Named::name(&page).to_string();
    tracker.app.session.chosen_tabs.insert(page_name, synths::MSG_FILTER_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    let row = screen.row_with(MSG_CUTOFF).expect("the Ladder shows its Cutoff");
    let hertz = named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, cutoff.into())]);
    assert!(row.contains(&hertz), "{row}");
}

fn is_connection_visible(app: &App, key: &'static str) -> bool {
    let field = field_writing(app, Write::Connection(key)).expect("the toggle is drawn");
    field.value() == marks::MSG_TOGGLE_ON
}

#[test]
fn choosing_a_low_pass_gate_switches_its_connections_off_in_one_undo_step() {
    use llamatron_synthesis::synth::{amp, low_pass_gate};
    let on = true;
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    // Each edit is a step, as a key leaves one.
    app.document.record_edit();
    let (to_amp, to_filter) = (spec::DISCONNECT_AMP, spec::DISCONNECT_FILTER);
    assert!(is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter));
    let amp_type = Write::PartType(spec::AMP);
    let to_amp_toggle = Write::Connection(to_amp);
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(!on));
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(on));
    app.document.record_edit();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate.clone()));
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
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(amp::clean::CLEAN.name.to_string()));
    app.document.record_edit();
    assert!(
        is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter),
        "back on"
    );
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(false));
    app.document.record_edit();
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(amp::clean::CLEAN.name.to_string()));
    app.document.record_edit();
    assert!(!is_connection_visible(&app, to_amp), "switched off by hand, it stays off");
}

fn connection_drawn(app: &App, key: &'static str) -> bool {
    field_writing(app, Write::Connection(key)).is_some()
}

#[test]
fn to_filter_is_hidden_while_the_filter_tab_holds_the_low_pass_gate() {
    use llamatron_synthesis::synth::{filters, low_pass_gate};
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let to_filter = spec::DISCONNECT_FILTER;
    let filter_type = Write::PartType(SoundSetting::FILTER);
    let in_filter = low_pass_gate::IN_FILTER.name.to_string();
    edit_field(&editor, &mut app, filter_type, Edit::Choice(in_filter));
    assert!(!connection_drawn(&app, to_filter), "nothing for To Filter to reach");
    let ladder = filters::ladder::LADDER.name.to_string();
    let filter_type = Write::PartType(SoundSetting::FILTER);
    edit_field(&editor, &mut app, filter_type, Edit::Choice(ladder));
    assert!(is_connection_visible(&app, to_filter), "back with a filter, on again");
    let amp_type = Write::PartType(spec::AMP);
    let in_amp = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(in_amp));
    assert!(connection_drawn(&app, to_filter), "a filter still stands on the Filter tab");
    assert!(
        !is_connection_visible(&app, to_filter),
        "switched off by the low-pass gate on the Amp tab"
    );
}
