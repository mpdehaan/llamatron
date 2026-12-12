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

/// The button over Arrange's glass, at its top right, as a pattern's view switch stands over its page (1162).
pub static ARRANGE_CORNER: BarGroups = &[&[ActionId::SongSettings]];

/// The sidebar's foot's, each shown in the modes it belongs to: Add first, a song's Load, the Patterns mode's Group
/// and Ungroup, and Sort; then the Song mode's New set, Save As and Load MIDI (1159 A).
pub static SIDEBAR_FOOT: BarGroups = &[&[
    ActionId::Add,
    ActionId::Load,
    ActionId::Group,
    ActionId::Ungroup,
    ActionId::Sort,
    ActionId::NewSet,
    ActionId::SaveAs,
    ActionId::LoadMidi,
]];

/// The buttons among the sidebar's mode icons, after them, drawn as they are: the Song wizard, which opens its page
/// and is no mode of a list (the user, 2026-12-11).
pub static SIDEBAR_MODES: BarGroups = &[&[ActionId::SongWizard]];

/// Every bar of buttons.
pub static ALL_BARS: [BarGroups; 5] =
    [TOP_BAR, VIEW_SWITCH, ARRANGE_CORNER, SIDEBAR_FOOT, SIDEBAR_MODES];

/// Every action a bar lists, as many times as it lists it.
pub fn bar_actions() -> impl Iterator<Item = ActionId> {
    ALL_BARS.into_iter().flat_map(|bar| bar.iter().copied().flatten().copied())
}
