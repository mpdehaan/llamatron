// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose on the Composition tab (WIZ-59.40 to WIZ-59.48): the melody method and the chorus's structure,
//! the verse's structure and its link to the hook, and the pre-chorus's structure, each left to the subgenre until
//! chosen; a take for each node of the chain (the hook, the chorus, the verse, the pre-chorus), counted up by Another
//! Take; and the notes a person wrote by hand for a node, which the wizard never rewrites.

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
use crate::chorus_methods::phrase_structures::{
    PhraseStructure, CHORUS_STRUCTURES, PHRASE_STRUCTURE_NAMES, REFRAIN_STRUCTURES,
    VERSE_STRUCTURES,
};
use crate::chorus_methods::MelodyMethod;
use crate::constants::tabs::COMPOSITION_TAB;
use crate::constants::wizard::ChoiceWord;
use crate::pre_chorus_tune::PreChorusStructure;
use crate::verse_tune::VerseLink;

/// How the chorus's tune is written.
pub static MELODY_METHOD: Setting<ChoiceKind<MelodyMethod>> = Setting::optional(
    ChoiceWord::MELODY_METHOD,
    labels::MSG_WIZARD_MELODY_METHOD_LABEL,
    ChoiceKind::as_written(),
);
/// The structure of the chorus's four lines.
pub static CHORUS_STRUCTURE: Setting<ChoiceKind<PhraseStructure>> = Setting::optional(
    ChoiceWord::CHORUS_STRUCTURE,
    labels::MSG_WIZARD_PHRASE_STRUCTURE_LABEL,
    ChoiceKind::named(PHRASE_STRUCTURE_NAMES),
);
/// The structure of the verse's four lines.
pub static VERSE_STRUCTURE: Setting<ChoiceKind<PhraseStructure>> = Setting::optional(
    ChoiceWord::VERSE_STRUCTURE,
    labels::MSG_WIZARD_PHRASE_STRUCTURE_LABEL,
    ChoiceKind::named(PHRASE_STRUCTURE_NAMES),
);
/// What links the verse to the hook.
pub static VERSE_LINK: Setting<ChoiceKind<VerseLink>> = Setting::optional(
    ChoiceWord::VERSE_LINK,
    labels::MSG_WIZARD_VERSE_LINK_LABEL,
    ChoiceKind::as_written(),
);
/// The structure of the pre-chorus's tune.
pub static PRE_CHORUS_STRUCTURE: Setting<ChoiceKind<PreChorusStructure>> = Setting::optional(
    ChoiceWord::PRE_CHORUS_STRUCTURE,
    labels::MSG_WIZARD_PHRASE_STRUCTURE_LABEL,
    ChoiceKind::as_written(),
);

/// A node of the Composition tab's chain that holds notes, in the order each is written from the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TuneNode {
    Hook,
    Chorus,
    Verse,
    PreChorus,
}

/// The chain's nodes in the order they are written.
pub(crate) const TUNE_NODES: [TuneNode; 4] =
    [TuneNode::Hook, TuneNode::Chorus, TuneNode::Verse, TuneNode::PreChorus];

impl TuneNode {
    /// The node's place in the chain, from 0.
    pub(crate) fn index(self) -> usize {
        TUNE_NODES.iter().position(|node| *node == self).unwrap_or(0)
    }

    /// The node whose notes a change of a setting writes again, so that notes a person wrote by hand for it are given
    /// up; None for the melody method, whose change leaves notes written by hand standing.
    pub fn rewritten_by(setting: SettingId) -> Option<TuneNode> {
        let rewritten = [
            (VERSE_LINK.id(), TuneNode::Verse),
            (CHORUS_STRUCTURE.id(), TuneNode::Chorus),
            (VERSE_STRUCTURE.id(), TuneNode::Verse),
            (PRE_CHORUS_STRUCTURE.id(), TuneNode::PreChorus),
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
                ObjectSetting::of(&VERSE_LINK)
                    .inherited_from(InheritedFrom::Subgenre, subgenre_verse_link)
                    .when_in(has_a_verse_link),
                ObjectSetting::of(&MELODY_METHOD)
                    .inherited_from(InheritedFrom::Subgenre, subgenre_melody_method)
                    .when_in(writes_the_main_tune),
                ObjectSetting::of(&CHORUS_STRUCTURE)
                    .inherited_from(InheritedFrom::Subgenre, drawn_chorus_structure)
                    .offering(|_, _| {
                        CHORUS_STRUCTURES.iter().map(|structure| structure.offered()).collect()
                    })
                    .when_in(|_, at| at.node == Some(TuneNode::Chorus)),
                ObjectSetting::of(&VERSE_STRUCTURE)
                    .inherited_from(InheritedFrom::Subgenre, drawn_verse_structure)
                    .offering(verse_structures)
                    .when_in(|_, at| at.node == Some(TuneNode::Verse)),
                ObjectSetting::of(&PRE_CHORUS_STRUCTURE)
                    .inherited_from(InheritedFrom::Subgenre, drawn_pre_chorus_structure)
                    .when_in(|_, at| at.node == Some(TuneNode::PreChorus)),
            ],
        )
    }
}

fn subgenre_verse_link(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    let chorus = at.chart.subgenre.by_type.chorus.as_ref();
    chorus.map_or(PlainValue::Nothing, |chorus| VERSE_LINK.kind().to_plain(&chorus.verse_link))
}

fn subgenre_melody_method(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    MELODY_METHOD.kind().to_plain(&at.chart.subgenre.melody_method)
}

/// Whether the row is on the hook's panel of a song whose verse is written against its chorus, linked to the
/// hook.
fn has_a_verse_link(_: &Composition, at: &WizardChoicesContext<'_>) -> bool {
    at.node == Some(TuneNode::Hook) && at.chart.verse.is_some()
}

/// Whether the row is on the main tune's panel, which the melody method writes.
fn writes_the_main_tune(_: &Composition, at: &WizardChoicesContext<'_>) -> bool {
    at.node.is_some() && at.node == at.chart.main_tune_node()
}

/// The structures a verse is offered: a refrain's where the verse carries the main tune, else a verse's written against
/// its chorus.
fn verse_structures(_: &Composition, at: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let structures: &[PhraseStructure] = match at.chart.main_tune_node() {
        Some(TuneNode::Verse) => &REFRAIN_STRUCTURES,
        _ => &VERSE_STRUCTURES,
    };
    structures.iter().map(|structure| structure.offered()).collect()
}

fn drawn_chorus_structure(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(at.drawn_composition.main_tune().map(|tune| tune.plan.structure))
}

/// The verse's structure the subgenre draws: the structure of the verse written against the chorus, or of the main tune
/// where the verse carries it.
fn drawn_verse_structure(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    let drawn = at.drawn_composition;
    let refrain = drawn.main_tune().filter(|tune| tune.plan.part == SectionKind::Verse);
    let verse = drawn.verse.as_ref().map(|verse| verse.plan.structure);
    word_or_nothing(verse.or(refrain.map(|tune| tune.plan.structure)))
}

fn drawn_pre_chorus_structure(_: &Composition, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(at.drawn_composition.pre_chorus.as_ref().map(|tune| tune.plan.structure))
}

impl Composition {
    /// The melody method and structures given back to the subgenre, the takes and the notes written by hand kept.
    pub fn leave_choices_to_the_subgenre(&mut self) {
        self.settings = Settings::default();
    }

    /// Whether a person chose the melody method or a structure.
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
