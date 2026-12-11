// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Composition tab: a tree of the song's chords, its main idea, the chain of tunes each written from
//! the one before (the main tune, the verse written against it, the pre-chorus), each holding a node a line where it
//! has lines, and a node for each other kind of section with a tune, beside the panel of the node under the cursor.

use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::chorus_methods::lines::LINES;

use super::composition_panels::{
    chords_panel, first_of_each_kind, line_panel, main_idea_panel, main_tune_panel,
    pre_chorus_panel, tune_panel, verse_panel, CompositionTabInputs, PlanLineReport,
};
use super::names::tune_node_name;
use super::state::TreeTab;
use super::tree::{NodeEntry, TreeRows};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

/// A node of the tree, as the panel beside it is chosen by.
#[derive(Clone, Copy)]
enum CompositionNode {
    Chords,
    MainIdea,
    MainTune,
    MainTuneLine(usize),
    Verse,
    VerseLine(usize),
    PreChorus,
    Tune(SectionKind),
}

/// The kinds of section whose sections carry a tune.
fn kinds_with_tunes(chart: &Chart) -> Vec<SectionKind> {
    first_of_each_kind(chart)
        .into_iter()
        .map(|section| section.part)
        .filter(|part| has_a_tune(chart, *part))
        .collect()
}

/// Whether any section of a kind carries a tune.
fn has_a_tune(chart: &Chart, part: SectionKind) -> bool {
    chart.sections.iter().any(|section| section.part == part && !section.tune.is_empty())
}

/// The node that holds a part's tune in the chain, by its name.
fn chain_node_name(part: SectionKind) -> &'static str {
    match part {
        SectionKind::Verse => labels::MSG_WIZARD_VERSE_NODE,
        SectionKind::PreChorus => labels::MSG_WIZARD_PRE_CHORUS_NODE,
        _ => labels::MSG_WIZARD_CHORUS_NODE,
    }
}

fn line_node_name(place: usize) -> String {
    named(labels::MSG_WIZARD_LINE_NODE, &[(fill::NUMBER, (place + 1).into())])
}

/// A holder of lines, and its lines under it where it is open.
fn with_lines(
    app: &App,
    name: &str,
    holder: CompositionNode,
    line: fn(usize) -> CompositionNode,
) -> Vec<(NodeEntry, CompositionNode)> {
    let mut nodes = vec![(NodeEntry::holder(name), holder)];
    if !app.session.open_field_sections.is_open(name) {
        return nodes;
    }
    for place in 0..LINES {
        nodes.push((NodeEntry::under(&line_node_name(place)), line(place)));
    }
    nodes
}

/// The parts the chain's nodes stand for, which the other tune nodes leave out.
fn chained_parts(chart: &Chart) -> Vec<SectionKind> {
    let mut parts: Vec<SectionKind> = chart.main_tune().map(|tune| tune.part).into_iter().collect();
    if chart.verse.is_some() {
        parts.push(SectionKind::Verse);
    }
    if chart.pre_chorus.is_some() {
        parts.push(SectionKind::PreChorus);
    }
    parts
}

/// The tree's nodes, in order, with what each is.
fn composition_nodes(app: &App, chart: &Chart) -> Vec<(NodeEntry, CompositionNode)> {
    let mut nodes = vec![
        (NodeEntry::leaf(labels::MSG_WIZARD_CHORDS_NODE), CompositionNode::Chords),
        (NodeEntry::leaf(labels::MSG_WIZARD_MAIN_IDEA_NODE), CompositionNode::MainIdea),
    ];
    if let Some(tune) = chart.main_tune() {
        let name = chain_node_name(tune.part);
        nodes.extend(with_lines(
            app,
            name,
            CompositionNode::MainTune,
            CompositionNode::MainTuneLine,
        ));
    }
    if chart.verse.is_some() {
        let name = labels::MSG_WIZARD_VERSE_NODE;
        nodes.extend(with_lines(app, name, CompositionNode::Verse, CompositionNode::VerseLine));
    }
    if chart.pre_chorus.is_some() {
        let name = labels::MSG_WIZARD_PRE_CHORUS_NODE;
        nodes.push((NodeEntry::leaf(name), CompositionNode::PreChorus));
    }
    let chained = chained_parts(chart);
    for part in kinds_with_tunes(chart) {
        if !chained.contains(&part) {
            nodes.push((NodeEntry::leaf(&tune_node_name(part)), CompositionNode::Tune(part)));
        }
    }
    nodes
}

fn panel_of(
    app: &App,
    view: &CompositionTabInputs<'_>,
    node: CompositionNode,
) -> Option<TabColumn> {
    let chart = view.chart;
    match node {
        CompositionNode::Chords => Some(chords_panel(chart)),
        CompositionNode::MainIdea => Some(main_idea_panel(app, view)),
        CompositionNode::MainTune => main_tune_panel(app, view),
        CompositionNode::MainTuneLine(place) => chart.main_tune().map(|tune| {
            line_panel(&PlanLineReport { plan: tune.plan, operations: &tune.operations, place })
        }),
        CompositionNode::Verse => verse_panel(app, view),
        CompositionNode::VerseLine(place) => chart.verse.as_ref().map(|verse| {
            line_panel(&PlanLineReport { plan: verse.plan, operations: &[None; LINES], place })
        }),
        CompositionNode::PreChorus => pre_chorus_panel(app, view),
        CompositionNode::Tune(part) => tune_panel(view, part),
    }
}

pub(super) fn composition_tab(app: &App, view: &CompositionTabInputs<'_>) -> FieldTab {
    let rows = TreeRows { state: view.state, tab: TreeTab::Composition, carried: None };
    let nodes = composition_nodes(app, view.chart);
    let chosen = rows.chosen(nodes.len());
    let panel = nodes.get(chosen).and_then(|(_, node)| panel_of(app, view, *node));
    let entries = nodes.into_iter().map(|(entry, _)| entry).collect();
    rows.tab(labels::MSG_WIZARD_COMPOSITION_TAB, entries, panel)
}

/// The kind of section the Composition tab's chosen node is heard in, which the Listen buttons play.
pub(super) fn composition_heard(app: &App, view: &CompositionTabInputs<'_>) -> Option<SectionKind> {
    let nodes = composition_nodes(app, view.chart);
    let chosen =
        view.state.borrow().chosen(TreeTab::Composition).min(nodes.len().saturating_sub(1));
    nodes.get(chosen).and_then(|(_, node)| part_of(view.chart, *node))
}

/// The kind of section a node's tune is heard in: the main tune's for the main idea and its lines, the verse's for
/// the verse and its lines; None for the chords.
fn part_of(chart: &Chart, node: CompositionNode) -> Option<SectionKind> {
    let main_tune_part = chart.chorus.as_ref().map(|tune| tune.part);
    match node {
        CompositionNode::Chords => None,
        CompositionNode::MainIdea
        | CompositionNode::MainTune
        | CompositionNode::MainTuneLine(_) => main_tune_part,
        CompositionNode::Verse | CompositionNode::VerseLine(_) => Some(SectionKind::Verse),
        CompositionNode::PreChorus => Some(SectionKind::PreChorus),
        CompositionNode::Tune(part) => Some(part),
    }
}
