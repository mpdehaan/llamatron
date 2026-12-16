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
use llamatron_strings::text::fill;
use llamatron_strings::{named, synths};
use llamatron_synthesis::constants::file_format::BIPOLAR_SOURCES;
use llamatron_synthesis::synth::matrix::offered::{destination_names, source_names};
use llamatron_synthesis::synth::matrix::settings::{MatrixRoute, Polarity};
use llamatron_synthesis::synth::matrix::{
    self, AMOUNT, DESTINATION, MATRIX_SLOTS, MOST_AMOUNT, POLARITY, SOURCE, VIA,
};
use llamatron_synthesis::synth::sound::list_item::SoundListItem as _;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::scope::ReadScope;
use crate::addresses::sound_addresses::{SoundItemRef, SoundOwner};
use crate::fields::shown_numbers::shown_number;
use crate::objects::instrument::sound::Sound;
use crate::objects::setlist::shown::named_in;
use crate::objects::setlist::Setlist;
use crate::pages::page_tab::{PageRow, PageTable, PageTableColumn, PageTableRow};

/// A column of the Mod Matrix: the route's setting under it, its heading, and every value it can show.
struct MatrixColumn {
    setting: SettingId,
    heading: &'static str,
    values: fn(&Setlist) -> Vec<String>,
}

impl MatrixColumn {
    /// The column of a route's setting, under its shorter label where it has one.
    fn new<K: ValueKind>(
        setting: &Setting<K>,
        values: fn(&Setlist) -> Vec<String>,
    ) -> MatrixColumn {
        let heading = setting.short_label().unwrap_or(setting.label());
        MatrixColumn { setting: setting.id(), heading, values }
    }
}

/// The settings of a route its lane shows, a column each, in order.
fn every_matrix_column() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn::new(&SOURCE, every_source_label),
        MatrixColumn::new(&VIA, every_source_label),
        MatrixColumn::new(&DESTINATION, every_destination_label),
        MatrixColumn::new(&POLARITY, every_polarity_label),
        MatrixColumn::new(&AMOUNT, every_amount_label),
    ]
}

/// The Mod Matrix's columns, each under its heading, with every value it can show.
pub fn matrix_columns(setlist: &Setlist) -> Vec<PageTableColumn> {
    let column = |column: MatrixColumn| PageTableColumn {
        heading: column.heading,
        values: (column.values)(setlist),
    };
    every_matrix_column().into_iter().map(column).collect()
}

/// The Mod Matrix of a sound and its owner as a table, each lane's rows under its label, where its routes stand worked
/// out once for every lane.
pub fn matrix_table(scope: ReadScope<'_>, owner: &SoundOwner, sound: &Sound) -> PageTable {
    let context = Arc::new(MatrixRoute::context(sound.synth()));
    let lane = |number: usize| {
        let route =
            SoundItemRef::<MatrixRoute>::from_context(owner.clone(), number, Arc::clone(&context));
        let label = named(matrix::text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        let remark = route_remark(&sound.synth().list_item(number), scope.setlist());
        let rows = lane_rows(scope, &route);
        let row = move |(place, cells): (usize, Vec<Option<PageRow>>)| PageTableRow {
            label: if place == 0 { label.clone() } else { String::new() },
            cells,
            remark: Some(remark.clone()),
        };
        rows.into_iter().enumerate().map(row).collect::<Vec<_>>()
    };
    let rows = (1..=MATRIX_SLOTS as usize).flat_map(lane).collect();
    PageTable { columns: matrix_columns(scope.setlist()), rows }
}

/// A lane's rows: its route's setting under each column, and, where its Source or Via reads a MIDI CC, the row under it
/// with the setting of each CC's number under its Source or its Via, none under the others.
fn lane_rows(scope: ReadScope<'_>, route: &SoundItemRef<MatrixRoute>) -> Vec<Vec<Option<PageRow>>> {
    let rows: SharedRows = route.shared();
    let cell = |setting: SettingId| Some(PageRow::Setting { rows: rows.clone(), setting });
    let settings: Vec<SettingId> =
        every_matrix_column().iter().map(|column| column.setting).collect();
    let is_shown =
        |setting: SettingId| route.row_facts(scope, setting).is_some_and(|facts| facts.is_visible);
    let control = |setting: &SettingId| {
        let control = setting.again();
        ([SOURCE.id(), VIA.id()].contains(setting) && is_shown(control)).then(|| cell(control))?
    };
    let controls: Vec<Option<PageRow>> = settings.iter().map(control).collect();
    let mut lanes = vec![settings.iter().map(|setting| cell(*setting)).collect()];
    if controls.iter().any(Option::is_some) {
        lanes.push(controls);
    }
    lanes
}

/// A route's Amount as its cell shows it.
fn amount_text(amount: i64, setlist: &Setlist) -> String {
    shown_number(&AMOUNT.format(), amount, setlist)
}

/// A CC a route reads, as its cell names it.
fn control_text(number: i64) -> String {
    named(matrix::text::MSG_CC_SHOWN, &[(fill::NUMBER, number.into())])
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
fn route_remark(route: &MatrixRoute, setlist: &Setlist) -> String {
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
