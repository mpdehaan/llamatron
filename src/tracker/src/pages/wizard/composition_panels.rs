// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The panels of the song wizard's Composition tab: the chords; the main idea, with the one thread the verse borrows
//! from it; the main tune, with its writer and line plan and what the plan makes of each line; a line alone; the verse,
//! with its plan and how it stands against the chorus; the pre-chorus, with its plan and its hand-off; and any other
//! kind of section's tune. Each node of the chain has Another Take, and says whether the wizard or a person wrote it.

use std::rc::Rc;

use llamatron_music_theory::tune::TuneNote;
use llamatron_names::fill;
use llamatron_strings::{labels, legends, messages, named};
use llamatron_wizard::chart::{Chart, Part, Section, PARTS};
use llamatron_wizard::chorus_methods::lines::{LINES, STRONG_BEAT_TICKS};
use llamatron_wizard::chorus_methods::operations::Operation;
use llamatron_wizard::chorus_methods::plans::{LinePlan, LINE_PLANS, REFRAIN_PLANS, VERSE_PLANS};
use llamatron_wizard::chorus_methods::ChorusWriter;
use llamatron_wizard::chorus_tune::{ChorusTune, CHORUS_TUNE_BARS};
use llamatron_wizard::composition::{Composition, TuneNode};
use llamatron_wizard::pre_chorus_tune::{PreChorusPlan, PRE_CHORUS_PLANS};
use llamatron_wizard::verse_tune::Thread;

use super::composition_editing::{change_rewriting, edit_notes_button, CompositionChange};
use super::composition_listening::{listen_button, Hearing, Listened};
use super::composition_names::{
    ending_name, operation_name, plan_name, pre_chorus_plan_name, role_name, thread_name,
    writer_name, THREADS, WRITERS,
};
use super::marked_choice::MarkedChoice;
use super::names::tune_node_name;
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::fields::tab_box::TabColumn;
use crate::music::chord_text::{spelled_chord, ChordScale};
use crate::page_core::app::App;
use crate::widgets::controls::from_above::Above;

/// What the Composition tab shows: the page's state, the chart of the song as chosen, and the chart of what the
/// subgenre would draw for the tab's choices.
pub(super) struct CompositionView<'a> {
    pub(super) app: &'a App,
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
    pub(super) drawn: &'a Chart,
}

/// The song's main tune where it is a tune of four lines, as the chain's main tune node shows it.
pub(super) fn main_tune(chart: &Chart) -> Option<&ChorusTune> {
    chart
        .chorus
        .as_ref()
        .filter(|tune| tune.bars == CHORUS_TUNE_BARS)
}

/// The first section of each kind the song has, in the order a song meets the kinds.
pub(super) fn first_of_each_kind(chart: &Chart) -> Vec<&Section> {
    PARTS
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
pub(super) fn chords_panel(chart: &Chart) -> TabColumn {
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

/// Another Take on a node of the chain.
fn another_take_button(state: &SharedState, node: TuneNode) -> Field {
    let pressed = state.clone();
    Field::bracketed_button(
        labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON,
        legends::MSG_ANOTHER_TAKE_WHAT,
    )
    .on_press(move |app| draw_another_take(app, &pressed, node))
}

fn draw_another_take(app: &mut App, state: &SharedState, node: TuneNode) {
    let take: CompositionChange = Rc::new(move |composition| composition.draw_another_take(node));
    change_rewriting(app, state, node, take);
    app.say(messages::MSG_WIZARD_ANOTHER_TAKE);
}

/// Listen and Listen With Band for a kind of section, then Edit Notes and Another Take on its node where it has one.
fn buttons(view: &CompositionView<'_>, part: Part, node: Option<TuneNode>) -> Vec<Field> {
    let mut fields: Vec<Field> = [Hearing::Alone, Hearing::WithBand]
        .into_iter()
        .map(|hearing| listen_button(view.app, view.state, Listened { part, hearing }))
        .collect();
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

/// A choice of the Composition tab: its label, the value the subgenre gives and its name, the value a person chose,
/// and every value's name.
struct CompositionChoice<'a> {
    label: &'a str,
    /// The node the choice rewrites, which asks first where its notes were written by hand; None for a choice whose
    /// change leaves notes written by hand standing.
    node: Option<TuneNode>,
    given: &'static str,
    chosen: Option<&'static str>,
    names: Vec<&'static str>,
}

impl CompositionChoice<'_> {
    /// The field, each change found among the values by its name and handed to the composition.
    fn field<T: Copy + 'static>(
        self,
        state: &SharedState,
        values: Vec<(T, &'static str)>,
        set: fn(&mut Composition, Option<T>),
    ) -> Field {
        let setting = CompositionSetting {
            state: state.clone(),
            node: self.node,
            set,
        };
        let cleared = setting.clone();
        MarkedChoice {
            label: self.label,
            above: Above::Subgenre,
            given: self.given.to_string(),
            given_name: self.given.to_string(),
            chosen: self.chosen.map(str::to_string),
            values: self
                .names
                .iter()
                .map(|name| (name.to_string(), name.to_string()))
                .collect(),
        }
        .field()
        .on_change(move |app, edit| choose(app, &setting, &values, edit))
        .on_clear(move |app| cleared.made(app, None))
    }
}

/// What a Composition choice sets: the page's state, the node the choice rewrites where it rewrites one, and how the
/// choice is kept in the composition.
struct CompositionSetting<T> {
    state: SharedState,
    node: Option<TuneNode>,
    set: fn(&mut Composition, Option<T>),
}

impl<T> Clone for CompositionSetting<T> {
    fn clone(&self) -> Self {
        CompositionSetting {
            state: self.state.clone(),
            node: self.node,
            set: self.set,
        }
    }
}

impl<T: Copy + 'static> CompositionSetting<T> {
    /// A choice made, or given back to the subgenre with None: at once, or after asking where it rewrites a node's
    /// notes written by hand.
    fn made(&self, app: &mut App, value: Option<T>) {
        let set = self.set;
        let change: CompositionChange = Rc::new(move |composition| set(composition, value));
        match self.node {
            Some(node) => change_rewriting(app, &self.state, node, change),
            None => self
                .state
                .borrow_mut()
                .change_composition(|composition| change(composition)),
        }
    }
}

fn choose<T: Copy + 'static>(
    app: &mut App,
    setting: &CompositionSetting<T>,
    values: &[(T, &'static str)],
    edit: &Edit,
) {
    let Edit::Choice(chosen) = edit else { return };
    let Some((value, _)) = values.iter().find(|(_, name)| name == chosen) else {
        return;
    };
    setting.made(app, Some(*value));
}

fn set_writer(composition: &mut Composition, writer: Option<ChorusWriter>) {
    composition.chorus_writer = writer;
}

fn set_chorus_plan(composition: &mut Composition, plan: Option<LinePlan>) {
    composition.chorus_plan = plan;
}

fn set_verse_plan(composition: &mut Composition, plan: Option<LinePlan>) {
    composition.verse_plan = plan;
}

fn set_thread(composition: &mut Composition, thread: Option<Thread>) {
    composition.thread = thread;
}

fn set_pre_chorus_plan(composition: &mut Composition, plan: Option<PreChorusPlan>) {
    composition.pre_chorus_plan = plan;
}

/// The main idea: how many notes, who wrote it, the thread the verse borrows from it where the song has a verse
/// written against its chorus, and Another Take.
pub(super) fn main_idea_panel(view: &CompositionView<'_>) -> TabColumn {
    let choices = view.state.borrow().choices().clone();
    let composition = choices.composition();
    let summary = named(
        labels::MSG_WIZARD_MAIN_IDEA_SUMMARY,
        &[(fill::COUNT, view.chart.main_idea.notes.len().into())],
    );
    let mut fields = Vec::new();
    if view.chart.verse.is_some() {
        let given = thread_name(choices.subgenre().thread);
        let choice = CompositionChoice {
            label: labels::MSG_WIZARD_THREAD_LABEL,
            node: Some(TuneNode::Verse),
            given,
            chosen: composition.thread.map(thread_name),
            names: THREADS.iter().map(|thread| thread_name(*thread)).collect(),
        };
        let values = THREADS
            .iter()
            .map(|thread| (*thread, thread_name(*thread)))
            .collect();
        fields.push(choice.field(view.state, values, set_thread));
    }
    if let Some(part) = view.chart.chorus.as_ref().map(|tune| tune.part) {
        let alone = Listened {
            part,
            hearing: Hearing::Alone,
        };
        fields.push(listen_button(view.app, view.state, alone));
        fields.push(edit_notes_button(view.state, TuneNode::MainIdea, part));
    }
    fields.push(another_take_button(view.state, TuneNode::MainIdea));
    let heading = labels::MSG_WIZARD_MAIN_IDEA_NODE.to_uppercase();
    let remarks = vec![written_by(composition, TuneNode::MainIdea), summary];
    TabColumn::panel(&heading, fields).with_remarks(remarks)
}

/// One line of a plan as its node and its tune's panel report it: what it is, made by which operation where the wizard
/// drew one, and how it ends.
pub(super) struct LineOf<'a> {
    pub(super) plan: LinePlan,
    pub(super) operations: &'a [Option<Operation>; LINES],
    pub(super) place: usize,
}

impl LineOf<'_> {
    fn summary(&self) -> String {
        let planned = self.plan.lines()[self.place];
        let role = role_name(planned.role);
        let what = match self.operations[self.place] {
            Some(operation) => named(
                labels::MSG_WIZARD_MADE_BY,
                &[
                    (fill::WHAT, role.into()),
                    (fill::HOW, operation_name(operation).into()),
                ],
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
    (0..LINES)
        .map(|place| {
            LineOf {
                plan,
                operations,
                place,
            }
            .summary()
        })
        .collect()
}

/// A line alone: what its plan makes of it.
pub(super) fn line_panel(line: &LineOf<'_>) -> TabColumn {
    let heading = named(
        labels::MSG_WIZARD_LINE_NODE,
        &[(fill::NUMBER, (line.place + 1).into())],
    );
    TabColumn::panel(&heading.to_uppercase(), Vec::new()).with_remarks(vec![line.summary()])
}

/// The node a main tune is in the chain, and the plans its Line plan offers: the chorus's, or a refrain verse's.
fn main_tune_node(tune: &ChorusTune) -> (TuneNode, &'static [LinePlan]) {
    match tune.part {
        Part::Verse => (TuneNode::Verse, &REFRAIN_PLANS),
        _ => (TuneNode::Chorus, &LINE_PLANS),
    }
}

/// The writer's field, shared by the chain.
fn writer_field(view: &CompositionView<'_>) -> Field {
    let choices = view.state.borrow().choices().clone();
    let choice = CompositionChoice {
        label: labels::MSG_WIZARD_WRITER_LABEL,
        node: None,
        given: writer_name(choices.subgenre().chorus_writer),
        chosen: choices.composition().chorus_writer.map(writer_name),
        names: WRITERS.iter().map(|writer| writer_name(*writer)).collect(),
    };
    let values = WRITERS
        .iter()
        .map(|writer| (*writer, writer_name(*writer)))
        .collect();
    choice.field(view.state, values, set_writer)
}

/// How a line plan a person chose, or gave back, is kept in the composition.
type PlanSetter = fn(&mut Composition, Option<LinePlan>);

/// A line plan's field: the plans offered, the plan the subgenre draws, the plan a person chose, and how a choice is
/// stored.
struct PlanField<'a> {
    node: TuneNode,
    plans: &'a [LinePlan],
    drawn: Option<LinePlan>,
    chosen: Option<LinePlan>,
    set: PlanSetter,
}

impl PlanField<'_> {
    fn field(self, state: &SharedState) -> Field {
        let choice = CompositionChoice {
            label: labels::MSG_WIZARD_LINE_PLAN_LABEL,
            node: Some(self.node),
            given: self.drawn.map_or("", plan_name),
            chosen: self.chosen.map(plan_name),
            names: self.plans.iter().map(|plan| plan_name(*plan)).collect(),
        };
        let values = self
            .plans
            .iter()
            .map(|plan| (*plan, plan_name(*plan)))
            .collect();
        choice.field(state, values, self.set)
    }
}

/// The main tune: its writer and line plan, each line's summary, who wrote it, and Another Take.
pub(super) fn main_tune_panel(view: &CompositionView<'_>) -> Option<TabColumn> {
    let tune = main_tune(view.chart)?;
    let composition = view.state.borrow().choices().composition().clone();
    let (node, plans) = main_tune_node(tune);
    let (chosen, set): (Option<LinePlan>, PlanSetter) = match node {
        TuneNode::Verse => (composition.verse_plan, set_verse_plan),
        _ => (composition.chorus_plan, set_chorus_plan),
    };
    let plan = PlanField {
        node,
        plans,
        drawn: main_tune(view.drawn).map(|drawn| drawn.plan),
        chosen,
        set,
    };
    let mut fields = vec![writer_field(view), plan.field(view.state)];
    fields.extend(buttons(view, tune.part, Some(node)));
    let mut remarks = line_summaries(tune.plan, &tune.operations);
    remarks.insert(0, written_by(&composition, node));
    let heading = tune_node_heading(tune.part);
    Some(TabColumn::panel(&heading, fields).with_remarks(remarks))
}

fn tune_node_heading(part: Part) -> String {
    let name = match part {
        Part::Verse => labels::MSG_WIZARD_VERSE_NODE,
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
        named(
            labels::MSG_WIZARD_VERSE_HIGHEST,
            &[(fill::COUNT, under.into())],
        ),
        named(
            labels::MSG_WIZARD_VERSE_BUSIER,
            &[
                (fill::NUMBER, verse_a_bar.into()),
                (fill::OTHER, chorus_a_bar.into()),
            ],
        ),
        hand_off.to_string(),
    ]
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

/// The verse written against the chorus: its line plan, how it stands against the chorus, who wrote it, and Another
/// Take.
pub(super) fn verse_panel(view: &CompositionView<'_>) -> Option<TabColumn> {
    let verse = view.chart.verse.as_ref()?;
    let composition = view.state.borrow().choices().composition().clone();
    let plan = PlanField {
        node: TuneNode::Verse,
        plans: &VERSE_PLANS,
        drawn: view.drawn.verse.as_ref().map(|drawn| drawn.plan),
        chosen: composition.verse_plan,
        set: set_verse_plan,
    };
    let mut fields = vec![plan.field(view.state)];
    fields.extend(buttons(view, Part::Verse, Some(TuneNode::Verse)));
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
        steps => named(
            labels::MSG_WIZARD_PRE_CHORUS_HAND_OFF,
            &[(fill::COUNT, steps.into())],
        ),
    };
    Some(summary)
}

/// The pre-chorus: its plan, its hand-off, the plan of the chorus after it, who wrote it, and Another Take.
pub(super) fn pre_chorus_panel(view: &CompositionView<'_>) -> Option<TabColumn> {
    view.chart.pre_chorus.as_ref()?;
    let choices = view.state.borrow().choices().clone();
    let composition = choices.composition();
    let drawn = view
        .drawn
        .pre_chorus
        .as_ref()
        .map(|drawn| drawn.choices.plan);
    let choice = CompositionChoice {
        label: labels::MSG_WIZARD_LINE_PLAN_LABEL,
        node: Some(TuneNode::PreChorus),
        given: drawn.map_or("", pre_chorus_plan_name),
        chosen: composition.pre_chorus_plan.map(pre_chorus_plan_name),
        names: PRE_CHORUS_PLANS
            .iter()
            .map(|plan| pre_chorus_plan_name(*plan))
            .collect(),
    };
    let values = PRE_CHORUS_PLANS
        .iter()
        .map(|plan| (*plan, pre_chorus_plan_name(*plan)))
        .collect();
    let mut fields = vec![choice.field(view.state, values, set_pre_chorus_plan)];
    fields.extend(buttons(view, Part::PreChorus, Some(TuneNode::PreChorus)));
    let mut remarks: Vec<String> = hand_off_summary(view.chart).into_iter().collect();
    if let Some(chorus) = view.chart.chorus.as_ref() {
        remarks.push(named(
            labels::MSG_WIZARD_CHORUS_AFTER,
            &[(fill::WHAT, plan_name(chorus.plan).into())],
        ));
    }
    remarks.insert(0, written_by(composition, TuneNode::PreChorus));
    let heading = labels::MSG_WIZARD_PRE_CHORUS_NODE.to_uppercase();
    Some(TabColumn::panel(&heading, fields).with_remarks(remarks))
}

/// A kind of section's tune outside the chain: how many notes over how many bars, the first section of the kind
/// standing for the rest.
pub(super) fn tune_panel(view: &CompositionView<'_>, part: Part) -> Option<TabColumn> {
    let section = view
        .chart
        .sections
        .iter()
        .find(|section| section.part == part)?;
    let summary = named(
        labels::MSG_WIZARD_TUNE_SUMMARY,
        &[
            (fill::COUNT, section.tune.len().into()),
            (fill::BARS, section.bars().into()),
        ],
    );
    let heading = tune_node_name(part).to_uppercase();
    let fields = buttons(view, part, None);
    Some(TabColumn::panel(&heading, fields).with_remarks(vec![summary]))
}
