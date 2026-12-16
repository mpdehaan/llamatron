// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subwindows: frames over the page, one at a time, each holding one of the looks.

pub mod chord;
pub mod confirmation;
pub mod help;
pub mod keys_list;
pub mod keyswitch;
pub mod step_dialog;

use llamatron_session::input::key::Key;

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
    let at = target.0.checked_sub(UiTargetRange::DialogTabs.first())?;
    usize::try_from(at).ok()
}

/// The tab a key shows in a subwindow's row of tabs, from the tab at a place among so many: Left and PgUp the tab
/// before, Right and PgDn the tab after, stopping at either end, and Tab the tab after, after the last the first, as on
/// a pattern's page; none for any other key.
pub(crate) fn stepped_tab(key: Key, at: usize, count: usize) -> Option<usize> {
    let stepped = match key {
        Key::Left | Key::PageUp => at.checked_sub(1),
        Key::Right | Key::PageDown => Some(at + 1).filter(|after| *after < count),
        Key::Tab => (at + 1).checked_rem(count),
        _ => return None,
    };
    Some(stepped.unwrap_or(at))
}
