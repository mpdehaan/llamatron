// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's table: its columns, each a route's setting under its heading, with every value it can show, so that
//! a front end makes it as wide as its widest; and its lanes, each a row of its route's settings, a row under it holding
//! the number of each MIDI CC its Source or Via reads, and the line saying what it does.

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_model::addresses::sound_addresses::{SoundItemRef, SoundOwner};
use llamatron_model::fields::shown_numbers::shown_number;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::setlist::shown::named_in;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::BIPOLAR_SOURCES;
use llamatron_synthesis::synth::matrix::offered::{destination_names, source_names};
use llamatron_synthesis::synth::matrix::settings::{MatrixRoute, Polarity};
use llamatron_synthesis::synth::matrix::{
    self, AMOUNT, DESTINATION, MATRIX_SLOTS, MOST_AMOUNT, POLARITY, SOURCE, VIA,
};
use llamatron_synthesis::synth::sound::list_item::SoundListItem as _;

use crate::document::Document;
use crate::prelude::*;

pub struct MatrixColumn {
    pub heading: &'static str,
    pub values: fn(&Setlist) -> Vec<String>,
    pub is_picker: bool,
    pub setting: SettingId,
}

pub fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&SOURCE),
            values: every_source_label,
            is_picker: true,
            setting: SOURCE.id(),
        },
        MatrixColumn {
            heading: shown_name(&VIA),
            values: every_source_label,
            is_picker: true,
            setting: VIA.id(),
        },
        MatrixColumn {
            heading: shown_name(&DESTINATION),
            values: every_destination_label,
            is_picker: true,
            setting: DESTINATION.id(),
        },
        MatrixColumn {
            heading: shown_name(&POLARITY),
            values: every_polarity_label,
            is_picker: true,
            setting: POLARITY.id(),
        },
        MatrixColumn {
            heading: shown_name(&AMOUNT),
            values: every_amount_label,
            is_picker: false,
            setting: AMOUNT.id(),
        },
    ]
}

/// A route's Amount as its cell shows it.
pub fn amount_text(amount: i64, setlist: &Setlist) -> String {
    shown_number(&AMOUNT.format(), amount, setlist)
}

/// A CC a route reads, as its cell names it.
pub fn control_text(number: i64) -> String {
    named(matrix::text::MSG_CC_SHOWN, &[(fill::NUMBER, number.into())])
}

fn shown_name<K: ValueKind>(setting: &Setting<K>) -> &'static str {
    setting.short_label().unwrap_or(setting.label())
}

fn names_of(table: &[(&str, &str)]) -> Vec<String> {
    table.iter().map(|(_, name)| name.to_string()).collect()
}

fn every_source_label(_setlist: &Setlist) -> Vec<String> {
    let mut sources = names_of(source_names());
    sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
    sources.push(control_text(MAX_CC_NUMBER));
    sources
}

fn every_destination_label(_setlist: &Setlist) -> Vec<String> {
    names_of(destination_names())
}

fn every_polarity_label(_setlist: &Setlist) -> Vec<String> {
    matrix::text::MSG_POLARITY_MARKS.map(str::to_string).to_vec()
}

fn every_amount_label(setlist: &Setlist) -> Vec<String> {
    [-MOST_AMOUNT, MOST_AMOUNT].map(|amount| amount_text(amount, setlist)).to_vec()
}

/// A lane of the Mod Matrix as its table shows it: its number from 1 and its label, its number as shown; its rows, the lane's own with its route's setting
/// under each column, and, where its Source or Via reads a MIDI CC, the row under it with the setting of each CC's number
/// under its Source or its Via, none under the others; and the line saying what it does.
pub struct MatrixLane {
    pub number: usize,
    pub label: String,
    pub rows: Vec<Vec<Option<SettingId>>>,
    pub remark: String,
}

/// Every lane of the Mod Matrix of a sound and its owner, in order, where its routes stand worked out once for them all.
pub fn matrix_lanes(document: &Document, owner: &SoundOwner, sound: &Sound) -> Vec<MatrixLane> {
    let context = Arc::new(MatrixRoute::context(sound.synth()));
    let lane = |number: usize| {
        let route =
            SoundItemRef::<MatrixRoute>::from_context(owner.clone(), number, Arc::clone(&context));
        let is_shown = |setting: SettingId| {
            route.row_facts(document.scope(), setting).is_some_and(|facts| facts.is_visible)
        };
        let columns = matrix_columns();
        let mut rows = vec![columns.iter().map(|column| Some(column.setting)).collect()];
        let controls = columns.iter().map(|column| {
            let control = column.setting.again();
            ([SOURCE.id(), VIA.id()].contains(&column.setting) && is_shown(control))
                .then_some(control)
        });
        let controls: Vec<Option<SettingId>> = controls.collect();
        if controls.iter().any(Option::is_some) {
            rows.push(controls);
        }
        let remark = route_remark(&sound.synth().list_item(number), document.setlist());
        let label = named(matrix::text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        MatrixLane { number, label, rows, remark }
    };
    (1..=MATRIX_SLOTS as usize).map(lane).collect()
}

/// The range a route moves its destination over: both ways where it reads a source swinging both ways and is not
/// Unipolar, else from none.
fn amount_range(route: &MatrixRoute, setlist: &Setlist) -> String {
    let amount = route.get(&AMOUNT);
    let both_ways = route.get(&POLARITY) != Polarity::Unipolar
        && BIPOLAR_SOURCES.contains(&route.get(&SOURCE).as_str());
    let low = if both_ways { -amount } else { 0 };
    let (low, high) = (amount_text(low, setlist), amount_text(amount, setlist));
    named(
        synths::MSG_PERCENT_RANGE_SHOWN,
        &[(fill::LOW, low.as_str().into()), (fill::HIGH, high.as_str().into())],
    )
}

/// The line saying what a lane does: what it reads, what it moves, and over what range.
pub fn route_remark(route: &MatrixRoute, setlist: &Setlist) -> String {
    let control = MatrixRoute::row(SOURCE.id().again()).map(|row| row.value().own(route));
    let source_shown = match control {
        Some(PlainValue::Whole(control)) => control_text(control),
        _ => named_in(source_names(), &route.get(&SOURCE)),
    };
    let destination = named_in(destination_names(), route.get(&DESTINATION));
    let range = amount_range(route, setlist);
    named(
        matrix::text::MSG_ROUTE_REMARK,
        &[
            (fill::SOURCE, source_shown.as_str().into()),
            (fill::DESTINATION, destination.as_str().into()),
            (fill::RANGE, range.as_str().into()),
        ],
    )
}
