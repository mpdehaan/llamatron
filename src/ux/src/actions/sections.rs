// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The action of a page with sections that open and close (the Draws page's, a pattern's steps'), with the tracker's
//! keys (Space and ENTER): the section the cursor is on opens, or closes. It takes Space over the window's Play on a
//! section's row, as the tracker's pages do.

use llamatron_model::commands::command::Command;

use crate::actions::UiUserAction;

pub static ACTIONS: [UiUserAction; 1] =
    [UiUserAction::new(Command::OpenOrCloseSection).doing(|window, _| {
        window.open_or_close_section();
    })];
