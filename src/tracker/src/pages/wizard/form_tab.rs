// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Form tab: a tree of the song, a node a section with its bars and its Energy, and `+ (New)`,
//! beside the panel of the node under the cursor. The song's panel holds its arc, Contrast and contrasts and sums it
//! up; a section's holds its choices, its chords and who plays in it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_math::Rational;
use llamatron_session::playback::clock::clock_from_rational;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::section::WHO_PLAYS;

use super::chords_row::chords_field;
use super::names::section_name;
use super::state::TreeTab;
use super::tree::{NodeEntry, TreeRows};
use super::wizard_ref::{WizardPlace, WizardRef};
use super::SharedState;
use crate::fields::field::{Clearing, Field};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;
use crate::widgets::controls::from_above::InheritedLabel;
use crate::widgets::controls::toggle_mark::toggle_mark;
use crate::widgets::controls::tree_node::NodeFigures;

/// The wizard writes every song in four beats a bar.
const BEATS_IN_A_BAR: i128 = 4;
const SECONDS_A_MINUTE: i128 = 60;
/// The node the song's own settings hold, first in the tree.
const SONG_NODE: usize = 0;
/// The section's fields its chords stand after: its kind and its bars.
const FIELDS_BEFORE_CHORDS: usize = 2;

/// What the Form tab shows: the page's state and the chart of the song as chosen.
pub(super) struct FormTabInputs<'a> {
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
}

/// A section's place in the form, and the page's state its Who plays changes.
#[derive(Clone)]
struct SectionPlace {
    state: SharedState,
    place: usize,
}

impl SectionPlace {
    /// Sets whether a player plays in the section, or gives it back to the Energy with None.
    fn set_plays(&self, app: &mut App, slot: MemberSlot, chosen: Option<bool>) {
        let changed = self.state.borrow_mut().change_section(self.place, |own| {
            let mut plays = own.get(&WHO_PLAYS);
            slot.set(&mut plays, chosen);
            own.set(&WHO_PLAYS, Some(plays))
        });
        app.taken(changed);
    }
}

/// A player's place among the band's players, and how many there are.
#[derive(Clone, Copy)]
struct MemberSlot {
    place: usize,
    count: usize,
}

impl MemberSlot {
    /// Sets the player's choice in a section's list of choices, the list grown to the band's size.
    fn set(self, plays: &mut Vec<Option<bool>>, chosen: Option<bool>) {
        plays.resize(self.count.max(plays.len()), None);
        plays[self.place] = chosen;
    }
}

/// One player as a section's Who plays shows it: its name, its slot, whether it plays, and a person's choice where
/// made.
struct MemberInSection<'a> {
    name: &'a str,
    slot: MemberSlot,
    plays: bool,
    chosen: Option<bool>,
}

/// The song's length in time at its tempo.
pub(super) fn song_time(chart: &Chart) -> String {
    let beats = chart.bars() as i128 * BEATS_IN_A_BAR;
    let seconds = Rational::new(beats * SECONDS_A_MINUTE, i128::from(chart.frame.tempo));
    clock_from_rational(seconds)
}

/// What the song's panel sums up: its sections, bars and time, and the section at the peak of its Energy, the last
/// where several reach it.
fn song_summary(chart: &Chart) -> Vec<String> {
    let mut lines = vec![named(
        labels::MSG_WIZARD_SONG_SUMMARY,
        &[
            (fill::COUNT, chart.sections.len().into()),
            (fill::BARS, chart.bars().into()),
            (fill::TIME, song_time(chart).as_str().into()),
        ],
    )];
    let peak = chart.sections.iter().max_by_key(|section| section.energy);
    if let Some(peak) = peak {
        let name = section_name(&chart.sections, peak);
        lines.push(named(labels::MSG_WIZARD_PEAK_SUMMARY, &[(fill::NAME, name.as_str().into())]));
    }
    lines
}

fn song_panel(app: &App, view: &FormTabInputs<'_>) -> TabColumn {
    let song = WizardRef::at(view.state, WizardPlace::Song);
    let fields = song.fields(app, labels::MSG_WIZARD_FORM_TAB);
    TabColumn::panel(labels::MSG_WIZARD_SONG_HEADING, fields).with_remarks(song_summary(view.chart))
}

/// One player's toggle in a section's Who plays, showing where its value comes from until a person sets it.
fn player_toggle(section: &SectionPlace, player: &MemberInSection<'_>) -> Field {
    let shown = match player.chosen {
        Some(_) => toggle_mark(player.plays).to_string(),
        None => InheritedLabel { value: toggle_mark(player.plays), above: InheritedFrom::Energy }
            .shown(),
    };
    let slot = player.slot;
    let turned = Some(!player.plays);
    let pressed = section.clone();
    let cleared = section.clone();
    let field = Field::toggle_from(player.name, player.plays, &shown)
        .on_press(move |app| pressed.set_plays(app, slot, turned))
        .on_clear(move |app| cleared.set_plays(app, slot, None));
    if player.chosen.is_some() {
        field.with_clear(Clearing::Reset)
    } else {
        field
    }
}

/// Whether each player plays in a section, under a heading that opens and closes.
fn who_plays_fields(app: &App, view: &FormTabInputs<'_>, section: &SectionPlace) -> Vec<Field> {
    let chart = view.chart;
    let Some(played) = chart.sections.get(section.place) else {
        return Vec::new();
    };
    let is_set = played.plays.iter().any(Option::is_some);
    let heading = Field::heading(labels::MSG_WIZARD_WHO_PLAYS_LABEL, is_set);
    let is_open = app.session.open_field_sections.is_open(&heading.label);
    let mut fields = vec![heading];
    if !is_open {
        return fields;
    }
    for (place, member) in chart.band.iter().enumerate() {
        let player = MemberInSection {
            name: member.style.track,
            slot: MemberSlot { place, count: chart.band.len() },
            plays: chart.plays(place, played),
            chosen: played.plays.get(place).copied().flatten(),
        };
        fields.push(player_toggle(section, &player));
    }
    fields
}

fn section_panel(app: &App, view: &FormTabInputs<'_>, place: usize) -> Option<TabColumn> {
    let chart = view.chart;
    let played = chart.sections.get(place)?;
    let section = WizardRef::at(view.state, WizardPlace::Section(place));
    let mut fields = section.fields(app, labels::MSG_WIZARD_FORM_TAB);
    let chords = chords_field(view.state, chart, place);
    let at = FIELDS_BEFORE_CHORDS.min(fields.len());
    fields.splice(at..at, chords);
    let section = SectionPlace { state: view.state.clone(), place };
    fields.extend(who_plays_fields(app, view, &section));
    let heading = section_name(&chart.sections, played).to_uppercase();
    Some(TabColumn::panel(&heading, fields))
}

/// The tree's nodes: the song, a node a section with its bars and Energy, and `+ (New)`.
fn form_nodes(chart: &Chart) -> Vec<NodeEntry> {
    let mut nodes = vec![NodeEntry::leaf(labels::MSG_WIZARD_SONG_NODE)];
    for (place, section) in chart.sections.iter().enumerate() {
        let figures = NodeFigures { count: section.bars(), level: section.energy };
        let name = section_name(&chart.sections, section);
        nodes.push(NodeEntry::listed(&name, place, figures));
    }
    nodes.push(NodeEntry::new_row());
    nodes
}

/// The tree with its `+ (New)` row adding a section like the last, as A does.
fn with_adding(state: &SharedState, tree: &mut TabColumn) {
    let Some(new_row) = tree.fields.pop() else {
        return;
    };
    let adding = state.clone();
    tree.fields.push(new_row.on_open(move |app| super::add_section(app, &adding, None)));
}

pub(super) fn form_tab(app: &App, view: &FormTabInputs<'_>) -> FieldTab {
    let carried = view.state.borrow().carried();
    let rows = TreeRows { state: view.state, tab: TreeTab::Form, carried };
    let nodes = form_nodes(view.chart);
    let chosen = rows.chosen(nodes.len());
    let panel = match chosen {
        SONG_NODE => Some(song_panel(app, view)),
        node => section_panel(app, view, node - 1),
    };
    let mut tab = rows.tab(labels::MSG_WIZARD_FORM_TAB, nodes, panel);
    if let Some(tree) = tab.columns.first_mut() {
        with_adding(view.state, tree);
    }
    tab
}

/// The kind of the Form tab's chosen section, which the Listen buttons play; None on the song's node.
pub(super) fn form_heard(view: &FormTabInputs<'_>) -> Option<SectionKind> {
    let chosen = view.state.borrow().chosen(TreeTab::Form);
    let place = chosen.checked_sub(1)?;
    view.chart.sections.get(place).map(|section| section.part)
}
