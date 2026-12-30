// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The graph beside a column of a scene's or a clip's ramps, from the values that the column's settings show and the bars
//! that the scene or the clip plays.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::format::Template;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::plain::AsPlain;
use llamatron_core::editing::ramp_graph::{RampGraph, RampSettingIds};
use llamatron_core::editing::setting::SettingId;
use llamatron_document::Document;
use llamatron_drawing::ramp_graph::{GraphedRamp, GraphedRamps, RampPicture};
use llamatron_engine::realizer::played_bars::PlayedBars;
use llamatron_math::Rational;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::fields::shown_rows::shown_row;
use llamatron_model::objects::setlist::shown::exact_text;
use llamatron_model::objects::song;
use llamatron_model::pages::page_tab::PageRow;
use llamatron_strings::named;

/// The rows of a column, each with its facts.
#[derive(Clone, Copy)]
pub(super) struct UiColumnFacts<'a> {
    pub(super) rows: &'a [PageRow],
    pub(super) facts: &'a [Option<ResolvedRow>],
}

impl UiColumnFacts<'_> {
    /// The facts of a setting of the column.
    fn of(&self, wanted: SettingId) -> Option<&ResolvedRow> {
        let is_wanted =
            |row: &PageRow| matches!(row, PageRow::Setting { setting, .. } if *setting == wanted);
        self.facts.get(self.rows.iter().position(is_wanted)?)?.as_ref()
    }

    /// The object whose settings the column shows.
    fn address(&self) -> Option<RowsAddress> {
        self.rows.iter().find_map(|row| match row {
            PageRow::Setting { rows, .. } => Some(rows.address()),
            _ => None,
        })
    }

    /// The graph beside the column, as it is drawn; none where nothing of the column says whose it is.
    pub(super) fn picture(&self, graph: &RampGraph, document: &Document) -> Option<RampPicture> {
        let signature = document.song().get(&song::TIME_SIGNATURE);
        let beats = signature.bar_length() / signature.beat_length();
        let ramp = |ids: &RampSettingIds| self.ramp(ids, graph.measured_as);
        let ramps = GraphedRamps {
            bars: played_bars(&self.address()?, document).unwrap_or(Rational::ZERO),
            beats_a_bar: beats.floor(),
            ramp_in: ramp(&graph.ramp_in),
            ramp_out: ramp(&graph.ramp_out),
            spacing: graph.spacing,
        };
        Some(ramps.picture())
    }

    /// A ramp by the values that its settings play; none where either has none, so that nothing ramps.
    fn ramp(&self, ids: &RampSettingIds, measured_as: Option<Template>) -> Option<GraphedRamp> {
        let (level, over) = (self.of(ids.level)?, self.of(ids.over)?);
        let is_from_above = [level, over].iter().any(|facts| shown_row(facts).source.is_some());
        Some(GraphedRamp {
            percent: Rational::from_plain(level.played())?,
            over: Rational::from_plain(over.played())?,
            is_from_above,
            text: level_text(level, measured_as),
        })
    }
}

/// What a graph calls a level: its setting's measure in its text, or its value as its setting shows it; with where it
/// comes from.
fn level_text(level: &ResolvedRow, measured_as: Option<Template>) -> String {
    let shown = shown_row(level);
    let measured = measured_as.zip(level.measured).map(|(template, measured)| {
        let measured = exact_text(Rational::from_float(measured));
        named(template.text, &[(template.field, measured.as_str().into())])
    });
    let text = measured.unwrap_or_else(|| shown.text.whole());
    shown.source.and_then(|source: InheritedFrom| source.marked(&text)).unwrap_or(text)
}

/// How many bars a scene, every repeat of it together, or a clip plays; none where it could not play.
fn played_bars(address: &RowsAddress, document: &Document) -> Option<Rational> {
    let bars = PlayedBars::new(document.setlist(), document.song());
    match address {
        RowsAddress::Scene(scene) => bars.of_scene(scene.index),
        RowsAddress::Clip(clip) => bars.of_clip(clip.scene, clip.track),
        _ => None,
    }
}
