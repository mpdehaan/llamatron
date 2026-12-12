// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every bar of buttons, as the user's decisions name them (`FRONT_END.md`, 1118 A, 1123, 1120 A, 1158): each its
//! buttons in order, group by group, a gap before each group after the first. A button shows where its action is not
//! absent; an action no bar and no menu lists is a key alone, as every page's own action is but a pattern's view
//! switch.

use crate::actions::ActionId;

/// A bar's buttons in order, group by group.
pub type BarGroups = &'static [&'static [ActionId]];

/// The top bar's, on every page.
pub static TOP_BAR: BarGroups = &[&[
    ActionId::PreviewPattern,
    ActionId::Play,
    ActionId::Listen,
    ActionId::Stop,
    ActionId::Silence,
]];

/// The button over a pattern page's glass, at its top right, beside the name of the view shown (1158); a page's other
/// actions are keys alone.
pub static VIEW_SWITCH: BarGroups = &[&[ActionId::StepsOrPianoRoll]];

/// The sidebar's foot's, beside the Patterns mode's group, each shown in the modes it belongs to: the Set mode's; then
/// Add first, a song's Load, the Patterns mode's Group and Ungroup, and Sort.
pub static SIDEBAR_FOOT: BarGroups = &[&[
    ActionId::NewSet,
    ActionId::SaveAs,
    ActionId::LoadMidi,
    ActionId::SongWizard,
    ActionId::Add,
    ActionId::Load,
    ActionId::Group,
    ActionId::Ungroup,
    ActionId::Sort,
]];
