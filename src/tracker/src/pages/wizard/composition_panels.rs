// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The panels of the song wizard's Composition tab: the chords; the main idea, with the one thread the verse borrows
//! from it; the main tune, with its writer and line plan and what the plan makes of each line; a line alone; the verse,
//! with its plan and how it stands against the chorus; the pre-chorus, with its plan and its hand-off; and any other
//! kind of section's tune. Each node of the chain has Another Take, and says whether the wizard or a person wrote it.

use std::rc::Rc;

use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::{Chart, Section, SectionKind};
use llamatron_song_writing::choices::composition::{Composition, TuneNode};
use llamatron_song_writing::chorus_methods::lines::{LINES, STRONG_BEAT_TICKS};
use llamatron_song_writing::chorus_methods::operations::Operation;
use llamatron_song_writing::chorus_methods::plans::LinePlan;
use llamatron_strings::{legends, messages};

use super::composition_editing::{change_rewriting, edit_notes_button, CompositionChange};
use super::composition_names::{ending_name, operation_name, role_name};
use super::names::tune_node_name;
use super::wizard_ref::{WizardPlace, WizardRef};
use super::SharedState;
use crate::fields::field::Field;
use crate::fields::tab_box::TabColumn;
use crate::music::chord_text::{ChordInWords, ChordScale};
use crate::prelude::*;

/// What the Composition tab shows: the page's state and the chart of the song as chosen.
pub(super) struct CompositionTabInputs<'a> {
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
}

/// The first section of each kind the song has, in the order a song meets the kinds.
pub(super) fn first_of_each_kind(chart: &Chart) -> Vec<&Section> {
    SectionKind::ALL
        .iter()
        .filter_map(|part| chart.sections.iter().find(|section| section.part == *part))
        .collect()
}

/// The bars of a verse tune, which its notes a bar are counted over.
const VERSE_BARS: usize = 8;

/// A section's chords by name in the song's key, a bar each.
fn chord_names(chart: &Chart, section: &Section) -> String {
    let scale = ChordScale::new(chart.frame.key, &chart.frame.scale_kind());
    let names: Vec<String> = section
        .chords
        .iter()
        .map(|chord| {
            ChordInWords::of_degree(scale.clone(), chord.degree(), chord.chord_scale()).name()
        })
        .collect();
    names.join(labels::MSG_WIZARD_CHORD_JOIN)
}

/// Each kind of section's chords, the first section of the kind standing for the rest.
pub(super) fn chords_panel(chart: &Chart) -> TabColumn {
    let lines = first_of_each_kind(chart)
        .into_iter()
        .map(|section| {
            named(
                labels::MSG_WIZARD_CHORDS_SUMMARY,
                &[
                    (fill::PART, section.part.word().into()),
                    (fill::WHAT, chord_names(chart, section).as_str().into()),
                ],
            )
        })
        .collect();
    let heading = labels::MSG_WIZARD_CHORDS_NODE.to_uppercase();
    TabColumn::panel(&heading, Vec::new()).with_remarks(lines)
}

/// The composition's choices on the panel of a node of the chain, as its layout places them.
fn choice_fields(app: &App, view: &CompositionTabInputs<'_>, node: TuneNode) -> Vec<Field> {
    let composition = WizardRef::at(view.state, WizardPlace::Composition(node));
    composition.fields(app, labels::MSG_WIZARD_COMPOSITION_TAB)
}

/// Another Take on a node of the chain.
fn another_take_button(state: &SharedState, node: TuneNode) -> Field {
    let pressed = state.clone();
    Field::bracketed_button(labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON, legends::MSG_ANOTHER_TAKE_WHAT)
        .on_press(move |app| draw_another_take(app, &pressed, node))
}

fn draw_another_take(app: &mut App, state: &SharedState, node: TuneNode) {
    let take: CompositionChange = Rc::new(move |composition| {
        composition.draw_another_take(node);
        Ok(())
    });
    change_rewriting(app, state, Some(node), take);
    app.say(messages::MSG_WIZARD_ANOTHER_TAKE);
}

/// Edit Notes and Another Take on a kind of section's node where it has one; Listen and Listen With Band stand under
/// the tab's box.
fn buttons(
    view: &CompositionTabInputs<'_>,
    part: SectionKind,
    node: Option<TuneNode>,
) -> Vec<Field> {
    let mut fields = Vec::new();
    fields.extend(node.map(|node| edit_notes_button(view.state, node, part)));
    fields.extend(node.map(|node| another_take_button(view.state, node)));
    fields
}

/// Who wrote a node's notes: the wizard, or a person by hand.
fn written_by(composition: &Composition, node: TuneNode) -> String {
    let who = match composition.by_hand(node) {
        Some(_) => labels::MSG_WIZARD_WRITTEN_BY_HAND,
        None => labels::MSG_WIZARD_WRITTEN_BY_WIZARD,
    };
    who.to_string()
}

/// The main idea: how many notes, who wrote it, the thread the verse borrows from it where the song has a verse
/// written against its chorus, and Another Take.
pub(super) fn main_idea_panel(app: &App, view: &CompositionTabInputs<'_>) -> TabColumn {
    let composition = view.state.borrow().choices().composition().clone();
    let summary = named(
        labels::MSG_WIZARD_MAIN_IDEA_SUMMARY,
        &[(fill::COUNT, view.chart.main_idea.notes.len().into())],
    );
    let mut fields = choice_fields(app, view, TuneNode::MainIdea);
    if let Some(part) = view.chart.chorus.as_ref().map(|tune| tune.part) {
        fields.push(edit_notes_button(view.state, TuneNode::MainIdea, part));
    }
    fields.push(another_take_button(view.state, TuneNode::MainIdea));
    let heading = labels::MSG_WIZARD_MAIN_IDEA_NODE.to_uppercase();
    let remarks = vec![written_by(&composition, TuneNode::MainIdea), summary];
    TabColumn::panel(&heading, fields).with_remarks(remarks)
}

/// One line of a plan as its node and its tune's panel report it: what it is, made by which operation where the wizard
/// drew one, and how it ends.
pub(super) struct PlanLineReport<'a> {
    pub(super) plan: LinePlan,
    pub(super) operations: &'a [Option<Operation>; LINES],
    pub(super) place: usize,
}

impl PlanLineReport<'_> {
    fn summary(&self) -> String {
        let planned = self.plan.lines()[self.place];
        let role = role_name(planned.role);
        let what = match self.operations[self.place] {
            Some(operation) => named(
                labels::MSG_WIZARD_MADE_BY,
                &[(fill::WHAT, role.into()), (fill::HOW, operation_name(operation).into())],
            ),
            None => role.to_string(),
        };
        named(
            labels::MSG_WIZARD_LINE_SUMMARY,
            &[
                (fill::NUMBER, (self.place + 1).into()),
                (fill::WHAT, what.as_str().into()),
                (fill::ENDING, ending_name(planned.ending).into()),
            ],
        )
    }
}

/// Every line of a plan's summary.
fn line_summaries(plan: LinePlan, operations: &[Option<Operation>; LINES]) -> Vec<String> {
    (0..LINES).map(|place| PlanLineReport { plan, operations, place }.summary()).collect()
}

/// A line alone: what its plan makes of it.
pub(super) fn line_panel(line: &PlanLineReport<'_>) -> TabColumn {
    let heading = named(labels::MSG_WIZARD_LINE_NODE, &[(fill::NUMBER, (line.place + 1).into())]);
    TabColumn::panel(&heading.to_uppercase(), Vec::new()).with_remarks(vec![line.summary()])
}

/// The main tune: its writer and line plan, each line's summary, who wrote it, and Another Take.
pub(super) fn main_tune_panel(app: &App, view: &CompositionTabInputs<'_>) -> Option<TabColumn> {
    let tune = view.chart.main_tune()?;
    let node = view.chart.main_tune_node()?;
    let composition = view.state.borrow().choices().composition().clone();
    let mut fields = choice_fields(app, view, node);
    fields.extend(buttons(view, tune.part, Some(node)));
    let mut remarks = line_summaries(tune.plan, &tune.operations);
    remarks.insert(0, written_by(&composition, node));
    let heading = tune_node_heading(tune.part);
    Some(TabColumn::panel(&heading, fields).with_remarks(remarks))
}

fn tune_node_heading(part: SectionKind) -> String {
    let name = match part {
        SectionKind::Verse => labels::MSG_WIZARD_VERSE_NODE,
        _ => labels::MSG_WIZARD_CHORUS_NODE,
    };
    name.to_uppercase()
}

/// How a verse stands against its chorus: its highest note under the chorus's, its notes a bar against the chorus's,
/// and how it hands off.
fn against_the_chorus(chart: &Chart) -> Vec<String> {
    let (Some(verse), Some(chorus)) = (chart.verse.as_ref(), chart.chorus.as_ref()) else {
        return Vec::new();
    };
    let under = peak_of(&chorus.notes) - peak_of(&verse.notes);
    let verse_a_bar = (verse.notes.len() as f64 / VERSE_BARS as f64).round() as i64;
    let chorus_a_bar = (chorus.notes.len() as f64 / chorus.bars.max(1) as f64).round() as i64;
    let hand_off = match chart.pre_chorus {
        Some(_) => labels::MSG_WIZARD_VERSE_ENDS_HALF,
        None => labels::MSG_WIZARD_VERSE_HAND_OFF,
    };
    vec![
        labels::MSG_WIZARD_AGAINST_CHORUS.to_string(),
        named(labels::MSG_WIZARD_VERSE_HIGHEST, &[(fill::COUNT, under.into())]),
        named(
            labels::MSG_WIZARD_VERSE_BUSIER,
            &[(fill::NUMBER, verse_a_bar.into()), (fill::OTHER, chorus_a_bar.into())],
        ),
        hand_off.to_string(),
    ]
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

/// The verse written against the chorus: its line plan, how it stands against the chorus, who wrote it, and Another
/// Take.
pub(super) fn verse_panel(app: &App, view: &CompositionTabInputs<'_>) -> Option<TabColumn> {
    let verse = view.chart.verse.as_ref()?;
    let composition = view.state.borrow().choices().composition().clone();
    let mut fields = choice_fields(app, view, TuneNode::Verse);
    fields.extend(buttons(view, SectionKind::Verse, Some(TuneNode::Verse)));
    let mut remarks = against_the_chorus(view.chart);
    remarks.extend(line_summaries(verse.plan, &[None; LINES]));
    remarks.insert(0, written_by(&composition, TuneNode::Verse));
    let heading = labels::MSG_WIZARD_VERSE_NODE.to_uppercase();
    Some(TabColumn::panel(&heading, fields).with_remarks(remarks))
}

/// Where the pre-chorus hands off against the chorus's first strong note.
fn hand_off_summary(chart: &Chart) -> Option<String> {
    let last = chart.pre_chorus.as_ref()?.notes.last()?.step;
    let target = chart
        .chorus
        .as_ref()?
        .notes
        .iter()
        .find(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS))?
        .step;
    let under = target - last;
    let summary = match under {
        0 => labels::MSG_WIZARD_PRE_CHORUS_COMMON_NOTE.to_string(),
        steps if steps < 0 => labels::MSG_WIZARD_PRE_CHORUS_ABOVE.to_string(),
        steps => named(labels::MSG_WIZARD_PRE_CHORUS_HAND_OFF, &[(fill::COUNT, steps.into())]),
    };
    Some(summary)
}

/// The pre-chorus: its plan, its hand-off, the plan of the chorus after it, who wrote it, and Another Take.
pub(super) fn pre_chorus_panel(app: &App, view: &CompositionTabInputs<'_>) -> Option<TabColumn> {
    view.chart.pre_chorus.as_ref()?;
    let composition = view.state.borrow().choices().composition().clone();
    let mut fields = choice_fields(app, view, TuneNode::PreChorus);
    fields.extend(buttons(view, SectionKind::PreChorus, Some(TuneNode::PreChorus)));
    let mut remarks: Vec<String> = hand_off_summary(view.chart).into_iter().collect();
    if let Some(chorus) = view.chart.chorus.as_ref() {
        remarks.push(named(
            labels::MSG_WIZARD_CHORUS_AFTER,
            &[(fill::WHAT, chorus.plan.name().into())],
        ));
    }
    remarks.insert(0, written_by(&composition, TuneNode::PreChorus));
    let heading = labels::MSG_WIZARD_PRE_CHORUS_NODE.to_uppercase();
    Some(TabColumn::panel(&heading, fields).with_remarks(remarks))
}

/// A kind of section's tune outside the chain: how many notes over how many bars, the first section of the kind
/// standing for the rest.
pub(super) fn tune_panel(view: &CompositionTabInputs<'_>, part: SectionKind) -> Option<TabColumn> {
    let section = view.chart.sections.iter().find(|section| section.part == part)?;
    let summary = named(
        labels::MSG_WIZARD_TUNE_SUMMARY,
        &[(fill::COUNT, section.tune.len().into()), (fill::BARS, section.bars().into())],
    );
    let heading = tune_node_name(part).to_uppercase();
    let fields = buttons(view, part, None);
    Some(TabColumn::panel(&heading, fields).with_remarks(vec![summary]))
}
