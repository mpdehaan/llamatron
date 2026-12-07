// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Composition tab: a tree of the song's chords, its main idea, the chain of tunes each written from
//! the one before (the main tune, the verse written against it, the pre-chorus), each holding a node a line where it
//! has lines, and a node for each other kind of section with a tune, beside the panel of the node under the cursor.

use llamatron_names::fill;
use llamatron_strings::{labels, named};
use llamatron_wizard::chart::{Chart, Part};
use llamatron_wizard::chorus_methods::lines::LINES;

use super::composition_panels::{
    chords_panel, first_of_each_kind, line_panel, main_idea_panel, main_tune, main_tune_panel,
    pre_chorus_panel, tune_panel, verse_panel, CompositionView, LineOf,
};
use super::names::tune_node_name;
use super::state::TreeTab;
use super::tree::{NodeEntry, TreeRows};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;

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
    Tune(Part),
}

/// The kinds of section whose sections carry a tune.
fn kinds_with_tunes(chart: &Chart) -> Vec<Part> {
    first_of_each_kind(chart)
        .into_iter()
        .map(|section| section.part)
        .filter(|part| has_a_tune(chart, *part))
        .collect()
}

/// Whether any section of a kind carries a tune.
fn has_a_tune(chart: &Chart, part: Part) -> bool {
    chart
        .sections
        .iter()
        .any(|section| section.part == part && !section.tune.is_empty())
}

/// The node that holds a part's tune in the chain, by its name.
fn chain_node_name(part: Part) -> &'static str {
    match part {
        Part::Verse => labels::MSG_WIZARD_VERSE_NODE,
        Part::PreChorus => labels::MSG_WIZARD_PRE_CHORUS_NODE,
        _ => labels::MSG_WIZARD_CHORUS_NODE,
    }
}

fn line_node_name(place: usize) -> String {
    named(
        labels::MSG_WIZARD_LINE_NODE,
        &[(fill::NUMBER, (place + 1).into())],
    )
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
fn chained_parts(chart: &Chart) -> Vec<Part> {
    let mut parts: Vec<Part> = main_tune(chart).map(|tune| tune.part).into_iter().collect();
    if chart.verse.is_some() {
        parts.push(Part::Verse);
    }
    if chart.pre_chorus.is_some() {
        parts.push(Part::PreChorus);
    }
    parts
}

/// The tree's nodes, in order, with what each is.
fn composition_nodes(app: &App, chart: &Chart) -> Vec<(NodeEntry, CompositionNode)> {
    let mut nodes = vec![
        (
            NodeEntry::leaf(labels::MSG_WIZARD_CHORDS_NODE),
            CompositionNode::Chords,
        ),
        (
            NodeEntry::leaf(labels::MSG_WIZARD_MAIN_IDEA_NODE),
            CompositionNode::MainIdea,
        ),
    ];
    if let Some(tune) = main_tune(chart) {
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
        nodes.extend(with_lines(
            app,
            name,
            CompositionNode::Verse,
            CompositionNode::VerseLine,
        ));
    }
    if chart.pre_chorus.is_some() {
        let name = labels::MSG_WIZARD_PRE_CHORUS_NODE;
        nodes.push((NodeEntry::leaf(name), CompositionNode::PreChorus));
    }
    let chained = chained_parts(chart);
    for part in kinds_with_tunes(chart) {
        if !chained.contains(&part) {
            nodes.push((
                NodeEntry::leaf(&tune_node_name(part)),
                CompositionNode::Tune(part),
            ));
        }
    }
    nodes
}

fn panel_of(view: &CompositionView<'_>, node: CompositionNode) -> Option<TabColumn> {
    let chart = view.chart;
    match node {
        CompositionNode::Chords => Some(chords_panel(chart)),
        CompositionNode::MainIdea => Some(main_idea_panel(view)),
        CompositionNode::MainTune => main_tune_panel(view),
        CompositionNode::MainTuneLine(place) => main_tune(chart).map(|tune| {
            line_panel(&LineOf {
                plan: tune.plan,
                operations: &tune.operations,
                place,
            })
        }),
        CompositionNode::Verse => verse_panel(view),
        CompositionNode::VerseLine(place) => chart.verse.as_ref().map(|verse| {
            line_panel(&LineOf {
                plan: verse.plan,
                operations: &[None; LINES],
                place,
            })
        }),
        CompositionNode::PreChorus => pre_chorus_panel(view),
        CompositionNode::Tune(part) => tune_panel(view, part),
    }
}

pub(super) fn composition_tab(app: &App, view: &CompositionView<'_>) -> Tab {
    let rows = TreeRows {
        state: view.state,
        tab: TreeTab::Composition,
        carried: None,
    };
    let nodes = composition_nodes(app, view.chart);
    let chosen = rows.chosen(nodes.len());
    let panel = nodes
        .get(chosen)
        .and_then(|(_, node)| panel_of(view, *node));
    let entries = nodes.into_iter().map(|(entry, _)| entry).collect();
    rows.tab(labels::MSG_WIZARD_COMPOSITION_TAB, entries, panel)
}

/// The kind of section the Composition tab's chosen node is heard in, which the Listen buttons play.
pub(super) fn composition_heard(app: &App, view: &CompositionView<'_>) -> Option<Part> {
    let nodes = composition_nodes(app, view.chart);
    let chosen = view
        .state
        .borrow()
        .chosen(TreeTab::Composition)
        .min(nodes.len().saturating_sub(1));
    nodes
        .get(chosen)
        .and_then(|(_, node)| part_of(view.chart, *node))
}

/// The kind of section a node's tune is heard in: the main tune's for the main idea and its lines, the verse's for
/// the verse and its lines; None for the chords.
fn part_of(chart: &Chart, node: CompositionNode) -> Option<Part> {
    let main_tune_part = chart.chorus.as_ref().map(|tune| tune.part);
    match node {
        CompositionNode::Chords => None,
        CompositionNode::MainIdea
        | CompositionNode::MainTune
        | CompositionNode::MainTuneLine(_) => main_tune_part,
        CompositionNode::Verse | CompositionNode::VerseLine(_) => Some(Part::Verse),
        CompositionNode::PreChorus => Some(Part::PreChorus),
        CompositionNode::Tune(part) => Some(part),
    }
}
