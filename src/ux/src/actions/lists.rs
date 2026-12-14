// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists' edits of their rows, with the tracker's keys for them, each offered only where the set's list offers it
//! on the item under the cursor: on the sidebar's list, `N` renames, `C` copies, `Bksp` deletes and `M` picks the row
//! up, which the arrows then carry and ENTER, ESC or `M` drop, nothing else working meanwhile; on the songs' dropdown,
//! `N`, `C` and `Bksp` act on the song under its cursor; and on the name of the group of patterns the sidebar shows,
//! `N` renames the group and `C` copies it, as on the tracker's tab of the group.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::{present_if, UiActionId, UiUserAction};
use crate::keys::chords::UiKeyChord;

pub static ACTIONS: [UiUserAction; 8] = [
    UiUserAction::new(UiActionId::RenameRow, ActionTitle::RENAME, &[UiKeyChord::N])
        .when(|window| present_if(window.offers(ListActionKind::Rename)))
        .doing(|window, _| {
            window.rename_row();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::CopyRow, ActionTitle::COPY_ITEM, &[UiKeyChord::C])
        .when(|window| present_if(window.offers(ListActionKind::Copy)))
        .doing(|window, _| {
            window.copy_row();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::DeleteRow, ActionTitle::DELETE_ITEM, &[UiKeyChord::BACKSPACE])
        .when(|window| present_if(window.offers(ListActionKind::Delete)))
        .doing(|window, _| {
            window.delete_row();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::MoveRow, ActionTitle::MOVE, &[UiKeyChord::M])
        .when(|window| present_if(window.offers(ListActionKind::Move)))
        .doing(|window, _| {
            window.pick_up_row();
            Vec::new()
        }),
    UiUserAction::new(
        UiActionId::CarryRow,
        ActionTitle::CARRY,
        &[UiKeyChord::UP, UiKeyChord::DOWN],
    )
    .when(|window| present_if(window.is_carrying()))
    .doing(|window, key| {
        window.carry_row(key);
        Vec::new()
    }),
    UiUserAction::new(
        UiActionId::DropRow,
        ActionTitle::DROP,
        &[UiKeyChord::DROP_ENTER, UiKeyChord::DROP_ESCAPE, UiKeyChord::DROP_M],
    )
    .when(|window| present_if(window.is_carrying()))
    .doing(|window, _| {
        window.drop_row();
        Vec::new()
    }),
    UiUserAction::new(UiActionId::RenameGroup, ActionTitle::RENAME_GROUP, &[UiKeyChord::N])
        .when(|window| present_if(window.is_on_group_name()))
        .doing(|window, _| {
            window.rename_group();
            Vec::new()
        }),
    UiUserAction::new(UiActionId::CopyGroup, ActionTitle::COPY_GROUP, &[UiKeyChord::C])
        .when(|window| present_if(window.is_on_group_name()))
        .doing(|window, _| {
            window.copy_group();
            Vec::new()
        }),
];
