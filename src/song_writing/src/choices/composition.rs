// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose on the Composition tab (WIZ-59.40 to WIZ-59.48): the chorus's writer and plan, the verse's plan
//! and the thread it borrows from the hook, and the pre-chorus's plan, each left to the subgenre until chosen; a take
//! for each node of the chain (the main idea, the chorus, the verse, the pre-chorus), counted up by Another Take; and
//! the notes a person wrote by hand for a node, which the wizard never rewrites.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_music_theory::tune::TuneNote;
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::choices::{word_or_nothing, WizardChoicesContext};
use crate::chorus_methods::plans::{
    LinePlan, LINE_PLANS, LINE_PLAN_NAMES, REFRAIN_PLANS, VERSE_PLANS,
};
use crate::chorus_methods::ChorusWriter;
use crate::constants::tabs::COMPOSITION_TAB;
use crate::constants::wizard::ChoiceWord;
use crate::pre_chorus_tune::PreChorusPlan;
use crate::verse_tune::HookBorrowing;

/// How the chorus's tune is written.
pub static WRITER: Setting<ChoiceKind<ChorusWriter>> = Setting::optional(
    ChoiceWord::WRITER,
    labels::MSG_WIZARD_WRITER_LABEL,
    ChoiceKind::as_written(),
);
/// The plan of the chorus's four lines.
pub static CHORUS_PLAN: Setting<ChoiceKind<LinePlan>> = Setting::optional(
    ChoiceWord::CHORUS_PLAN,
    labels::MSG_WIZARD_LINE_PLAN_LABEL,
    ChoiceKind::named(LINE_PLAN_NAMES),
);
/// The plan of the verse's four lines.
pub static VERSE_PLAN: Setting<ChoiceKind<LinePlan>> = Setting::optional(
    ChoiceWord::VERSE_PLAN,
    labels::MSG_WIZARD_LINE_PLAN_LABEL,
    ChoiceKind::named(LINE_PLAN_NAMES),
);
/// What the verse borrows from the hook.
pub static THREAD: Setting<ChoiceKind<HookBorrowing>> = Setting::optional(
    ChoiceWord::THREAD,
    labels::MSG_WIZARD_THREAD_LABEL,
    ChoiceKind::as_written(),
);
/// The plan of the pre-chorus's tune.
pub static PRE_CHORUS_PLAN: Setting<ChoiceKind<PreChorusPlan>> = Setting::optional(
    ChoiceWord::PRE_CHORUS_PLAN,
    labels::MSG_WIZARD_LINE_PLAN_LABEL,
    ChoiceKind::as_written(),
);

/// A node of the Composition tab's chain that holds notes, in the order each is written from the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TuneNode {
    MainIdea,
    Chorus,
    Verse,
    PreChorus,
}

/// The chain's nodes in the order they are written.
pub(crate) const TUNE_NODES: [TuneNode; 4] =
    [TuneNode::MainIdea, TuneNode::Chorus, TuneNode::Verse, TuneNode::PreChorus];

impl TuneNode {
    /// The node's place in the chain, from 0.
    pub(crate) fn index(self) -> usize {
        TUNE_NODES.iter().position(|node| *node == self).unwrap_or(0)
    }

    /// The node whose notes a change of a setting writes again, so that notes a person wrote by hand for it are given
    /// up; None for the writer, whose change leaves notes written by hand standing.
    pub fn rewritten_by(setting: SettingId) -> Option<TuneNode> {
        let rewritten = [
            (THREAD.id(), TuneNode::Verse),
            (CHORUS_PLAN.id(), TuneNode::Chorus),
            (VERSE_PLAN.id(), TuneNode::Verse),
            (PRE_CHORUS_PLAN.id(), TuneNode::PreChorus),
        ];
        rewritten.into_iter().find(|(id, _)| *id == setting).map(|(_, node)| node)
    }
}

/// The Composition tab's choices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Composition {
    settings: Settings,
    takes: [u32; TUNE_NODES.len()],
    by_hand: [Option<Vec<TuneNote>>; TUNE_NODES.len()],
}

impl HasSettings for Composition {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for Composition {
    fn of(settings: Settings) -> Composition {
        Composition { settings, ..Composition::default() }
    }

    /// The Composition tab's choices, each on the panel of the node of the chain it writes, the subgenre's where left
    /// out.
    fn layout() -> ObjectLayout<Composition, WizardChoicesContext<'a>> {
        ObjectLayout::column(
            COMPOSITION_TAB,
            vec![
                ObjectSetting::of(&THREAD)
                    .inherited_from(InheritedFrom::Subgenre, subgenre_thread)
                    .when_in(borrows_from_the_hook),
                ObjectSetting::of(&WRITER)
                    .inherited_from(InheritedFrom::Subgenre, subgenre_writer)
                    .when_in(writes_the_main_tune),
                ObjectSetting::of(&CHORUS_PLAN)
                    .inherited_from(InheritedFrom::Subgenre, drawn_chorus_plan)
                    .offering(|_, _| LINE_PLANS.iter().map(|plan| plan.offered()).collect())
                    .when_in(|_, at| at.node == Some(TuneNode::Chorus)),
                ObjectSetting::of(&VERSE_PLAN)
                    .inherited_from(InheritedFrom::Subgenre, drawn_verse_plan)
                    .offering(verse_plans)
                    .when_in(|_, at| at.node == Some(TuneNode::Verse)),
                ObjectSetting::of(&PRE_CHORUS_PLAN)
                    .inherited_from(InheritedFrom::Subgenre, drawn_pre_chorus_plan)
                    .when_in(|_, at| at.node == Some(TuneNode::PreChorus)),
            ],
        )
    }
}

fn subgenre_thread(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    THREAD.kind().to_plain(&at.chart.subgenre.thread)
}

fn subgenre_writer(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    WRITER.kind().to_plain(&at.chart.subgenre.chorus_writer)
}

/// Whether the row is on the main idea's panel of a song whose verse is written against its chorus, borrowing a
/// thread from the hook.
fn borrows_from_the_hook(_: &Composition, at: &WizardChoicesContext<'_>) -> bool {
    at.node == Some(TuneNode::MainIdea) && at.chart.verse.is_some()
}

/// Whether the row is on the main tune's panel, which the writer writes.
fn writes_the_main_tune(_: &Composition, at: &WizardChoicesContext<'_>) -> bool {
    at.node.is_some() && at.node == at.chart.main_tune_node()
}

/// The plans a verse is offered: a refrain's where the verse carries the main tune, else a verse's written against its
/// chorus.
fn verse_plans(_: &Composition, at: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let plans: &[LinePlan] = match at.chart.main_tune_node() {
        Some(TuneNode::Verse) => &REFRAIN_PLANS,
        _ => &VERSE_PLANS,
    };
    plans.iter().map(|plan| plan.offered()).collect()
}

fn drawn_chorus_plan(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(at.drawn_composition.main_tune().map(|tune| tune.plan))
}

/// The verse's plan the subgenre draws: the plan of the verse written against the chorus, or of the main tune where
/// the verse carries it.
fn drawn_verse_plan(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    let drawn = at.drawn_composition;
    let refrain = drawn.main_tune().filter(|tune| tune.part == SectionKind::Verse);
    let verse = drawn.verse.as_ref().map(|verse| verse.plan);
    word_or_nothing(verse.or(refrain.map(|tune| tune.plan)))
}

fn drawn_pre_chorus_plan(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(at.drawn_composition.pre_chorus.as_ref().map(|tune| tune.choices.plan))
}

impl Composition {
    /// The writer and plans given back to the subgenre, the takes and the notes written by hand kept.
    pub fn leave_choices_to_the_subgenre(&mut self) {
        self.settings = Settings::default();
    }

    /// Whether a person chose the writer or a plan.
    pub(crate) fn has_choices(&self) -> bool {
        self.settings != Settings::default()
    }

    /// Which take of a node is written: 0 for the first.
    pub(crate) fn take(&self, node: TuneNode) -> u32 {
        self.takes[node.index()]
    }

    /// Another take of a node: its notes drawn again, and with them every node after it that a person has not
    /// written by hand, since each is written from the ones before it.
    pub fn draw_another_take(&mut self, node: TuneNode) {
        self.takes[node.index()] += 1;
    }

    /// The notes a person wrote by hand for a node, in the scale's steps before the key places them.
    pub fn by_hand(&self, node: TuneNode) -> Option<&[TuneNote]> {
        self.by_hand[node.index()].as_deref()
    }

    pub fn set_by_hand(&mut self, node: TuneNode, notes: Option<Vec<TuneNote>>) {
        self.by_hand[node.index()] = notes;
    }
}
