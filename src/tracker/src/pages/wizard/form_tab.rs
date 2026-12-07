// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Form tab: a tree of the song, a node a section with its bars and its Energy, and `+ (New)`,
//! beside the panel of the node under the cursor. The song's panel holds its arc and Contrast and sums it up; a
//! section's holds its kind, bars, chords, Energy and who plays in it.

use llamatron_math::Rational;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, named};
use llamatron_wizard::chart::{Chart, OwnSection, Part, PARTS};
use llamatron_wizard::energy::{ARCS, LEAST_CONTRAST, LEAST_ENERGY, MOST_CONTRAST, MOST_ENERGY};
use llamatron_wizard::form::{FEWEST_BARS, MOST_BARS};

use super::chords_row::chords_field;
use super::entry_field::{entry_field, fade_field};
use super::marked_choice::MarkedChoice;
use super::names::{arc_name, from, section_name};
use super::section_drums_field::section_drums_field;
use super::song_fields::song_choice_fields;
use super::state::TreeTab;
use super::tree::{NodeEntry, TreeRows};
use super::verse_change_fields::verse_change_fields;
use super::SharedState;
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
use crate::fields::gauges::{bounded_gauge_text, BoundedNumber};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;
use crate::page_core::page::clock_from_rational;
use crate::widgets::controls::from_above::Above;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;
use crate::widgets::controls::toggle_mark::toggle_mark;
use crate::widgets::controls::tree_node::NodeFigures;

/// The wizard writes every song in four beats a bar.
const BEATS_IN_A_BAR: i128 = 4;
const SECONDS_A_MINUTE: i128 = 60;
/// The node the song's own settings hold, first in the tree.
const SONG_NODE: usize = 0;

/// What the Form tab shows: the page's state and the chart of the song as chosen.
pub(super) struct FormView<'a> {
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
}

/// A section's place in the form, and the page's state its panel changes.
#[derive(Clone)]
struct SectionPlace {
    state: SharedState,
    place: usize,
}

impl SectionPlace {
    fn change(&self, change: impl FnOnce(&mut OwnSection)) {
        self.state.borrow_mut().change_section(self.place, change);
    }

    fn choose_kind(&self, edit: &Edit) {
        let Edit::Choice(chosen) = edit else { return };
        let part = PARTS
            .iter()
            .copied()
            .find(|part| part.section_kind() == chosen);
        if let Some(part) = part {
            self.change(|own| own.section.part = part);
        }
    }

    fn choose_bars(&self, edit: &Edit) {
        let Edit::Number(bars) = edit else { return };
        let bars = usize::try_from(*bars).unwrap_or(FEWEST_BARS);
        self.change(|own| own.section.bars = bars);
    }

    fn set_energy(&self, energy: Option<i64>) {
        self.change(|own| own.energy = energy);
    }

    fn choose_energy(&self, edit: &Edit) {
        if let Edit::Number(energy) = edit {
            self.set_energy(Some(*energy));
        }
    }

    /// Sets whether a player plays in the section, or gives it back to the Energy with None.
    fn set_plays(&self, slot: PlayerSlot, chosen: Option<bool>) {
        self.change(|own| slot.set(&mut own.plays, chosen));
    }
}

/// A player's place among the band's players, and how many there are.
#[derive(Clone, Copy)]
struct PlayerSlot {
    place: usize,
    count: usize,
}

impl PlayerSlot {
    /// Sets the player's choice in a section's list of choices, the list grown to the band's size.
    fn set(self, plays: &mut Vec<Option<bool>>, chosen: Option<bool>) {
        plays.resize(self.count.max(plays.len()), None);
        plays[self.place] = chosen;
    }
}

/// One player as a section's Who plays shows it: its name, its slot, whether it plays, and a person's choice where
/// made.
struct PlayerInSection<'a> {
    name: &'a str,
    slot: PlayerSlot,
    plays: bool,
    chosen: Option<bool>,
}

/// A number drawn as a gauge with its value, and where the value comes from until a person sets it.
fn gauge_text(number: i64, lowest: i64, highest: i64, value: &str) -> String {
    let steps = (highest - lowest).max(1) as usize;
    bounded_gauge_text(&BoundedNumber {
        number,
        lowest,
        highest,
        value,
        layout: GaugeLayout::Bare(steps),
    })
}

fn choose_arc(state: &SharedState, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let arc = ARCS.iter().copied().find(|arc| arc_name(*arc) == chosen);
    if arc.is_some() {
        state.borrow_mut().set_arc(arc);
    }
}

fn choose_contrast(state: &SharedState, edit: &Edit) {
    if let Edit::Number(contrast) = edit {
        state.borrow_mut().set_contrast(Some(*contrast));
    }
}

fn arc_field(state: &SharedState) -> Field {
    let choices = state.borrow().choices().clone();
    let usual = choices.subgenre().usual_arc();
    let values = ARCS
        .iter()
        .map(|arc| (arc_name(*arc).to_string(), arc_name(*arc).to_string()))
        .collect();
    let changed = state.clone();
    let cleared = state.clone();
    MarkedChoice {
        label: labels::MSG_WIZARD_ARC_LABEL,
        above: Above::Subgenre,
        given: arc_name(usual).to_string(),
        given_name: arc_name(usual).to_string(),
        chosen: choices.arc().map(|arc| arc_name(arc).to_string()),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_arc(&changed, edit))
    .on_clear(move |_| cleared.borrow_mut().set_arc(None))
}

fn contrast_field(state: &SharedState) -> Field {
    let choices = state.borrow().choices().clone();
    let contrast = choices.contrast();
    let number = contrast.unwrap_or(choices.subgenre().contrast.energy_contrast());
    let value = match contrast {
        Some(_) => number.to_string(),
        None => from(Above::Subgenre, &number.to_string()),
    };
    let changed = state.clone();
    let cleared = state.clone();
    let field = Field::number(NumberField {
        label: labels::MSG_WIZARD_CONTRAST_LABEL,
        number: Some(number),
        lowest: Some(LEAST_CONTRAST),
        highest: Some(MOST_CONTRAST),
        start: number,
        shown: Some(gauge_text(number, LEAST_CONTRAST, MOST_CONTRAST, &value)),
        ..NumberField::default()
    })
    .on_change(move |_, edit| choose_contrast(&changed, edit))
    .on_clear(move |_| cleared.borrow_mut().set_contrast(None));
    match contrast {
        Some(_) => field.with_clear(legends::MSG_FROM_SUBGENRE_WHAT),
        None => field,
    }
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
        lines.push(named(
            labels::MSG_WIZARD_PEAK_SUMMARY,
            &[(fill::NAME, name.as_str().into())],
        ));
    }
    lines
}

fn song_panel(view: &FormView<'_>) -> TabColumn {
    let mut fields = vec![arc_field(view.state), contrast_field(view.state)];
    fields.extend(song_choice_fields(view.state, view.chart));
    TabColumn::panel(labels::MSG_WIZARD_SONG_HEADING, fields).with_remarks(song_summary(view.chart))
}

fn kind_field(section: &SectionPlace, part: Part) -> Field {
    let choices = PARTS
        .iter()
        .map(|part| part.section_kind().to_string())
        .collect();
    let changed = section.clone();
    Field::choice(ChoiceField {
        label: labels::MSG_KIND_LABEL,
        choices,
        current: part.section_kind(),
        ..ChoiceField::default()
    })
    .on_change(move |_, edit| changed.choose_kind(edit))
}

fn bars_field(section: &SectionPlace, bars: usize) -> Field {
    let changed = section.clone();
    Field::number(NumberField {
        label: labels::MSG_WIZARD_BARS_LABEL,
        number: Some(bars as i64),
        lowest: Some(FEWEST_BARS as i64),
        highest: Some(MOST_BARS as i64),
        start: bars as i64,
        ..NumberField::default()
    })
    .on_change(move |_, edit| changed.choose_bars(edit))
}

fn energy_field(section: &SectionPlace, energy: i64, is_own: bool) -> Field {
    let value = if is_own {
        energy.to_string()
    } else {
        from(Above::Arc, &energy.to_string())
    };
    let changed = section.clone();
    let cleared = section.clone();
    let field = Field::number(NumberField {
        label: labels::MSG_WIZARD_ENERGY_LABEL,
        number: Some(energy),
        lowest: Some(LEAST_ENERGY),
        highest: Some(MOST_ENERGY),
        start: energy,
        shown: Some(gauge_text(energy, LEAST_ENERGY, MOST_ENERGY, &value)),
        ..NumberField::default()
    })
    .on_change(move |_, edit| changed.choose_energy(edit))
    .on_clear(move |_| cleared.set_energy(None));
    if is_own {
        field.with_clear(legends::MSG_FROM_ARC_WHAT)
    } else {
        field
    }
}

/// One player's toggle in a section's Who plays, showing where its value comes from until a person sets it.
fn player_toggle(section: &SectionPlace, player: &PlayerInSection<'_>) -> Field {
    let shown = match player.chosen {
        Some(_) => toggle_mark(player.plays).to_string(),
        None => from(Above::Energy, toggle_mark(player.plays)),
    };
    let slot = player.slot;
    let turned = Some(!player.plays);
    let pressed = section.clone();
    let cleared = section.clone();
    let field = Field::toggle_from(player.name, player.plays, &shown)
        .on_press(move |_| pressed.set_plays(slot, turned))
        .on_clear(move |_| cleared.set_plays(slot, None));
    if player.chosen.is_some() {
        field.with_clear(legends::MSG_FROM_ENERGY_WHAT)
    } else {
        field
    }
}

/// Whether each player plays in a section, under a heading that opens and closes.
fn who_plays_fields(app: &App, view: &FormView<'_>, section: &SectionPlace) -> Vec<Field> {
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
        let player = PlayerInSection {
            name: member.style.track,
            slot: PlayerSlot {
                place,
                count: chart.band.len(),
            },
            plays: chart.plays(place, played),
            chosen: played.plays.get(place).copied().flatten(),
        };
        fields.push(player_toggle(section, &player));
    }
    fields
}

fn section_panel(app: &App, view: &FormView<'_>, place: usize) -> Option<TabColumn> {
    let chart = view.chart;
    let played = chart.sections.get(place)?;
    let is_own = view
        .state
        .borrow()
        .choices()
        .form()
        .and_then(|form| form.get(place))
        .is_some_and(|own| own.energy.is_some());
    let section = SectionPlace {
        state: view.state.clone(),
        place,
    };
    let mut fields = vec![
        kind_field(&section, played.part),
        bars_field(&section, played.bars()),
    ];
    fields.extend(chords_field(view.state, chart, place));
    fields.push(energy_field(&section, played.energy, is_own));
    fields.extend(entry_field(view.state, chart, place));
    fields.extend(fade_field(view.state, chart, place));
    fields.extend(section_drums_field(view.state, chart, place));
    fields.extend(verse_change_fields(view.state, chart, place));
    fields.extend(who_plays_fields(app, view, &section));
    let heading = section_name(&chart.sections, played).to_uppercase();
    Some(TabColumn::panel(&heading, fields))
}

/// The tree's nodes: the song, a node a section with its bars and Energy, and `+ (New)`.
fn form_nodes(chart: &Chart) -> Vec<NodeEntry> {
    let mut nodes = vec![NodeEntry::leaf(labels::MSG_WIZARD_SONG_NODE)];
    for (place, section) in chart.sections.iter().enumerate() {
        let figures = NodeFigures {
            count: section.bars(),
            level: section.energy,
        };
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
    tree.fields
        .push(new_row.on_open(move |app| super::add_section(app, &adding, None)));
}

pub(super) fn form_tab(app: &App, view: &FormView<'_>) -> Tab {
    let carried = view.state.borrow().carried();
    let rows = TreeRows {
        state: view.state,
        tab: TreeTab::Form,
        carried,
    };
    let nodes = form_nodes(view.chart);
    let chosen = rows.chosen(nodes.len());
    let panel = match chosen {
        SONG_NODE => Some(song_panel(view)),
        node => section_panel(app, view, node - 1),
    };
    let mut tab = rows.tab(labels::MSG_WIZARD_FORM_TAB, nodes, panel);
    if let Some(tree) = tab.columns.first_mut() {
        with_adding(view.state, tree);
    }
    tab
}

/// The kind of the Form tab's chosen section, which the Listen buttons play; None on the song's node.
pub(super) fn form_heard(view: &FormView<'_>) -> Option<Part> {
    let chosen = view.state.borrow().chosen(TreeTab::Form);
    let place = chosen.checked_sub(1)?;
    view.chart.sections.get(place).map(|section| section.part)
}
