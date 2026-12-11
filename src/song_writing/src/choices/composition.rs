// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose on the Composition tab (WIZ-59.40 to WIZ-59.48): the chorus's writer and plan, the verse's plan
//! and the thread it borrows from the hook, and the pre-chorus's plan, each left to the subgenre until chosen; a take
//! for each node of the chain (the main idea, the chorus, the verse, the pre-chorus), counted up by Another Take; and
//! the notes a person wrote by hand for a node, which the wizard never rewrites.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_music_theory::tune::TuneNote;
use llamatron_strings::labels;

use crate::chorus_methods::plans::{LinePlan, LINE_PLAN_NAMES};
use crate::chorus_methods::ChorusWriter;
use crate::constants::wizard::ChoiceWord;
use crate::pre_chorus_tune::PreChorusPlan;
use crate::verse_tune::HookBorrowing;

/// How the chorus's tune is written.
pub static WRITER: SettingDeclaration<ChoiceKind<ChorusWriter>> = SettingDeclaration::optional(
    ChoiceWord::WRITER,
    labels::MSG_WIZARD_WRITER_LABEL,
    ChoiceKind::as_written(),
);
/// The plan of the chorus's four lines.
pub static CHORUS_PLAN: SettingDeclaration<ChoiceKind<LinePlan>> = SettingDeclaration::optional(
    ChoiceWord::CHORUS_PLAN,
    labels::MSG_WIZARD_LINE_PLAN_LABEL,
    ChoiceKind::named(LINE_PLAN_NAMES),
);
/// The plan of the verse's four lines.
pub static VERSE_PLAN: SettingDeclaration<ChoiceKind<LinePlan>> = SettingDeclaration::optional(
    ChoiceWord::VERSE_PLAN,
    labels::MSG_WIZARD_LINE_PLAN_LABEL,
    ChoiceKind::named(LINE_PLAN_NAMES),
);
/// What the verse borrows from the hook.
pub static THREAD: SettingDeclaration<ChoiceKind<HookBorrowing>> = SettingDeclaration::optional(
    ChoiceWord::THREAD,
    labels::MSG_WIZARD_THREAD_LABEL,
    ChoiceKind::as_written(),
);
/// The plan of the pre-chorus's tune.
pub static PRE_CHORUS_PLAN: SettingDeclaration<ChoiceKind<PreChorusPlan>> =
    SettingDeclaration::optional(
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
pub const TUNE_NODES: [TuneNode; 4] =
    [TuneNode::MainIdea, TuneNode::Chorus, TuneNode::Verse, TuneNode::PreChorus];

impl TuneNode {
    fn index(self) -> usize {
        TUNE_NODES.iter().position(|node| *node == self).unwrap_or(0)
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

impl Composition {
    /// The writer and plans given back to the subgenre, the takes and the notes written by hand kept.
    pub fn leave_choices_to_the_subgenre(&mut self) {
        self.settings = Settings::default();
    }

    /// Which take of a node is written: 0 for the first.
    pub fn take(&self, node: TuneNode) -> u32 {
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
