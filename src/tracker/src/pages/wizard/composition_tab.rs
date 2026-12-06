// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Composition tab: a tree of the song's chords, its main idea and a node for each kind of section
//! that has a tune, beside the panel of the node under the cursor. The chords' panel lists each kind of section's
//! chords in the song's key; the main idea's holds Another Take, which draws the song again.

use llamatron_names::fill;
use llamatron_strings::{labels, legends, messages, named};
use llamatron_wizard::chart::{Chart, Part, Section, PARTS};

use super::names::tune_node_name;
use super::state::TreeTab;
use super::tree::{NodeEntry, TreeRows};
use super::SharedState;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::music::chord_text::{spelled_chord, ChordScale};
use crate::page_core::app::App;

/// The nodes before the tunes: the chords and the main idea.
const CHORDS_NODE: usize = 0;
const MAIN_IDEA_NODE: usize = 1;

/// What the Composition tab shows: the page's state and the chart of the song as chosen.
pub(super) struct CompositionView<'a> {
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
}

/// The first section of each kind the song has, in the order a song meets the kinds.
fn first_of_each_kind(chart: &Chart) -> Vec<&Section> {
    PARTS
        .iter()
        .filter_map(|part| chart.sections.iter().find(|section| section.part == *part))
        .collect()
}

/// The kinds of section whose sections carry a tune.
fn kinds_with_tunes(chart: &Chart) -> Vec<Part> {
    let mut kinds = Vec::new();
    for section in first_of_each_kind(chart) {
        let has_tune = chart
            .sections
            .iter()
            .any(|other| other.part == section.part && !other.tune.is_empty());
        if has_tune {
            kinds.push(section.part);
        }
    }
    kinds
}

/// A section's chords by name in the song's key, a bar each.
fn chord_names(chart: &Chart, section: &Section) -> String {
    let scale = ChordScale::new(chart.frame.key, &chart.frame.scale_kind());
    let names: Vec<String> = section
        .chords
        .iter()
        .map(|chord| {
            spelled_chord(
                scale.as_ref(),
                chord.degree(),
                None,
                chord.chord_scale(),
                None,
                &[],
                None,
            )
            .name
        })
        .collect();
    names.join(labels::MSG_WIZARD_CHORD_JOIN)
}

/// Each kind of section's chords, the first section of the kind standing for the rest.
fn chords_panel(chart: &Chart) -> TabColumn {
    let lines = first_of_each_kind(chart)
        .into_iter()
        .map(|section| {
            named(
                labels::MSG_WIZARD_CHORDS_SUMMARY,
                &[
                    (fill::PART, section.part.section_kind().into()),
                    (fill::WHAT, chord_names(chart, section).as_str().into()),
                ],
            )
        })
        .collect();
    let heading = labels::MSG_WIZARD_CHORDS_NODE.to_uppercase();
    TabColumn::panel(&heading, Vec::new()).with_remarks(lines)
}

fn another_take_button(state: &SharedState) -> Field {
    let pressed = state.clone();
    Field::button(
        labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON,
        "",
        legends::MSG_ANOTHER_TAKE_WHAT,
    )
    .on_press(move |app| draw_another_take(app, &pressed))
}

fn draw_another_take(app: &mut App, state: &SharedState) {
    state.borrow_mut().draw_another_take();
    app.say(messages::MSG_WIZARD_ANOTHER_TAKE);
}

fn main_idea_panel(view: &CompositionView<'_>) -> TabColumn {
    let summary = named(
        labels::MSG_WIZARD_MAIN_IDEA_SUMMARY,
        &[(fill::COUNT, view.chart.main_idea.notes.len().into())],
    );
    let heading = labels::MSG_WIZARD_MAIN_IDEA_NODE.to_uppercase();
    let button = another_take_button(view.state);
    TabColumn::panel(&heading, vec![button]).with_remarks(vec![summary])
}

/// A kind of section's tune: how many notes over how many bars, the first section of the kind standing for the rest.
fn tune_panel(chart: &Chart, part: Part) -> Option<TabColumn> {
    let section = chart.sections.iter().find(|section| section.part == part)?;
    let summary = named(
        labels::MSG_WIZARD_TUNE_SUMMARY,
        &[
            (fill::COUNT, section.tune.len().into()),
            (fill::BARS, section.bars().into()),
        ],
    );
    let heading = tune_node_name(part).to_uppercase();
    Some(TabColumn::panel(&heading, Vec::new()).with_remarks(vec![summary]))
}

pub(super) fn composition_tab(view: &CompositionView<'_>) -> Tab {
    let rows = TreeRows {
        state: view.state,
        tab: TreeTab::Composition,
        carried: None,
    };
    let kinds = kinds_with_tunes(view.chart);
    let mut entries = vec![
        NodeEntry::leaf(labels::MSG_WIZARD_CHORDS_NODE),
        NodeEntry::leaf(labels::MSG_WIZARD_MAIN_IDEA_NODE),
    ];
    for part in &kinds {
        entries.push(NodeEntry::leaf(&tune_node_name(*part)));
    }
    let chosen = rows.chosen(entries.len());
    let panel = match chosen {
        CHORDS_NODE => Some(chords_panel(view.chart)),
        MAIN_IDEA_NODE => Some(main_idea_panel(view)),
        node => kinds
            .get(node - MAIN_IDEA_NODE - 1)
            .and_then(|part| tune_panel(view.chart, *part)),
    };
    rows.tab(labels::MSG_WIZARD_COMPOSITION_TAB, entries, panel)
}
