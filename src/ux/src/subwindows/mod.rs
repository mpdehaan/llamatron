// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subwindows: frames over the page, one at a time, each holding one of the looks.

pub mod chord;
pub mod confirmation;
pub mod help;
pub mod keys_list;
pub mod keyswitch;
pub mod keyswitch_map;
pub mod settings_dialog;
pub mod step_dialog;

use crate::description::details::UiTabLabel;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// A tab of a dialog's row of tabs at its place, by its title, chosen where it is the tab shown.
pub(crate) fn dialog_tab(at: usize, title: &str, is_chosen: bool) -> UiTabLabel {
    let target = UiTargetRange::DialogTabs.first() + u32::try_from(at).unwrap_or_default();
    UiTabLabel {
        target: UiTargetId(target),
        icon: None,
        title: title.to_string(),
        is_chosen,
        is_group_start: false,
        is_on: None,
        name: None,
    }
}

/// The place of the dialog's tab a target stands for, where it stands for one.
pub(crate) fn dialog_tab_at(target: UiTargetId) -> Option<usize> {
    let tabs = UiTargetRange::DialogTabs.first()..UiTargetRange::HelpAbout.first();
    let at = Some(target.0).filter(|target| tabs.contains(target))? - tabs.start;
    usize::try_from(at).ok()
}
