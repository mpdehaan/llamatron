// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every bar of buttons, as the user's decisions name them (`FRONT_END.md`, 1118 A, 1123, 1120 A, 1158): each its
//! buttons in order, group by group, a gap before each group after the first. A button shows where its action is not
//! absent; an action no bar and no menu lists is a key alone, as every page's own action is but a pattern's view
//! switch.

use crate::actions::UiActionId;

/// A bar's buttons in order, group by group.
pub type UiBarGroups = &'static [&'static [UiActionId]];

/// The top bar's first button, before the set's file name, on every page: Back to Arrange, greyed on Arrange.
pub static TOP_BAR_ARRANGE: UiBarGroups = &[&[UiActionId::BackToArrange]];

/// The top bar's set's buttons, right after the set's file name, on every page: Open, Save, the set's File/Global
/// page and Export.
pub static TOP_BAR_SET: UiBarGroups =
    &[&[UiActionId::Open, UiActionId::Save, UiActionId::SetSettings, UiActionId::Export]];

/// The two parts of the top bar's song button: its main part, which opens the current song's settings page (the gear
/// in Arrange's corner too), and its ▾, which drops down the set's songs.
pub static TOP_BAR_SONG: UiBarGroups = &[&[UiActionId::SongSettings, UiActionId::Songs]];

/// The Song wizard's button, after the song's button, on every page.
pub static TOP_BAR_WIZARD: UiBarGroups = &[&[UiActionId::SongWizard]];

/// The top bar's buttons filling from its right, before the clock, on every page: those that play, then the glass's
/// paint roller, the keys list and the box's power key, the bar's last.
pub static TOP_BAR: UiBarGroups = &[
    &[
        UiActionId::PreviewPattern,
        UiActionId::Play,
        UiActionId::Listen,
        UiActionId::Stop,
        UiActionId::Silence,
    ],
    &[UiActionId::GlassColor, UiActionId::KeysList, UiActionId::Power],
];

/// The top bar's buttons from its left, after the sidebar's mode keys: Back to Arrange, then after the set's file name
/// the set's buttons, the song's button's two parts, the Song wizard, then those filling from its right.
pub const TOP_BAR_ORDER: [UiBarGroups; 5] =
    [TOP_BAR_ARRANGE, TOP_BAR_SET, TOP_BAR_SONG, TOP_BAR_WIZARD, TOP_BAR];

/// The sidebar's foot's, each shown in the modes it belongs to: Add first, the Patterns mode's Group, and Delete,
/// acting on what the keys are on, where it can be deleted; and in every mode, at the foot's right end, the button that
/// shows and hides the legend.
pub static SIDEBAR_FOOT: UiBarGroups =
    &[&[UiActionId::Add, UiActionId::Group, UiActionId::Delete, UiActionId::ShowOrHideLegend]];

/// The buttons under a dialog's list that chooses, such as Export's: OK, then Cancel.
pub static DIALOG_BUTTONS: UiBarGroups = &[&[UiActionId::ChooseInDialog, UiActionId::Cancel]];

/// The buttons under the set's page's Set tab, as the text UI's File page has them: New, Open and Save, as the top bar's,
/// and Save As (the user, 2026-12-14).
pub static SET_PAGE_BUTTONS: UiBarGroups =
    &[&[UiActionId::NewSet, UiActionId::Open, UiActionId::Save, UiActionId::SaveAs]];

/// The answers under a dialog that asks to confirm, in the tracker's words: YES, then NO.
pub static CONFIRM_BUTTONS: UiBarGroups = &[&[UiActionId::Yes, UiActionId::No]];

/// Every bar of buttons.
pub const ALL_BARS: [UiBarGroups; 10] = [
    TOP_BAR_ARRANGE,
    TOP_BAR_SET,
    TOP_BAR_SONG,
    TOP_BAR_WIZARD,
    TOP_BAR,
    SIDEBAR_FOOT,
    DIALOG_BUTTONS,
    SET_PAGE_BUTTONS,
    CONFIRM_BUTTONS,
    LISTEN_BUTTONS,
];

/// The buttons under a page that has something of its own to listen to, a clip's, a pattern's, a scale's or an
/// instrument's: Listen
/// and Stop, the top bar's own, repeated on the glass so that a person finds them there (the user, 2026-12-13).
pub static LISTEN_BUTTONS: UiBarGroups = &[&[UiActionId::Listen, UiActionId::Stop]];

/// Every action a bar lists, as many times as it lists it.
pub fn bar_actions() -> impl Iterator<Item = UiActionId> {
    ALL_BARS.into_iter().flat_map(|bar| bar.iter().copied().flatten().copied())
}
