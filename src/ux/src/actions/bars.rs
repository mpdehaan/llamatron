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

/// The top bar's set's buttons, after the song's button, on every page: the set's File/Global page, Open, Save, Export
/// and the Song wizard.
pub static TOP_BAR_SET: BarGroups = &[&[
    ActionId::SetSettings,
    ActionId::Open,
    ActionId::Save,
    ActionId::Export,
    ActionId::SongWizard,
]];

/// The two parts of the top bar's song button: its main part, which opens the current song's settings page (the gear
/// in Arrange's corner too), and its ▾, which drops down the set's songs.
pub static TOP_BAR_SONG: BarGroups = &[&[ActionId::SongSettings, ActionId::Songs]];

/// The top bar's buttons filling from its right, before the clock, on every page.
pub static TOP_BAR: BarGroups = &[
    &[
        ActionId::PreviewPattern,
        ActionId::Play,
        ActionId::Listen,
        ActionId::Stop,
        ActionId::Silence,
    ],
    &[ActionId::KeysList],
];

/// The top bar's buttons from its left, after the set's file name: the song's button's two parts right beside the
/// name, the set's buttons, then those filling from its right.
pub const TOP_BAR_ORDER: [BarGroups; 3] = [TOP_BAR_SONG, TOP_BAR_SET, TOP_BAR];

/// The button over a pattern page's glass, at its top right, beside the name of the view shown (1158); a page's other
/// actions are keys alone.
pub static VIEW_SWITCH: BarGroups = &[&[ActionId::StepsOrPianoRoll]];

/// The sidebar's foot's, each shown in the modes it belongs to: Add first, the Patterns mode's Group and Ungroup, and
/// Sort (1159 A).
pub static SIDEBAR_FOOT: BarGroups =
    &[&[ActionId::Add, ActionId::Group, ActionId::Ungroup, ActionId::Sort]];

/// The buttons under a dialog's list that chooses, such as Export's: OK, then Cancel.
pub static DIALOG_BUTTONS: BarGroups = &[&[ActionId::ChooseInDialog, ActionId::Cancel]];

/// The buttons under the song's settings page, as the tracker draws its pages' buttons: Save, Save As and Delete.
pub static SONG_PAGE_BUTTONS: BarGroups =
    &[&[ActionId::SaveSong, ActionId::SaveSongAs, ActionId::DeleteSong]];

/// The answers under a dialog that asks to confirm, in the tracker's words: YES, then NO.
pub static CONFIRM_BUTTONS: BarGroups = &[&[ActionId::Yes, ActionId::No]];

/// Every bar of buttons.
pub const ALL_BARS: [BarGroups; 8] = [
    TOP_BAR_SET,
    TOP_BAR_SONG,
    TOP_BAR,
    VIEW_SWITCH,
    SIDEBAR_FOOT,
    DIALOG_BUTTONS,
    SONG_PAGE_BUTTONS,
    CONFIRM_BUTTONS,
];

/// Every action a bar lists, as many times as it lists it.
pub fn bar_actions() -> impl Iterator<Item = ActionId> {
    ALL_BARS.into_iter().flat_map(|bar| bar.iter().copied().flatten().copied())
}
