// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's session, shared by every front end: the open set with its playback, where the person is in it, and
//! what a page shows worked out from the set.

pub mod about;
pub mod arrange;
pub mod chord_dialog;
pub mod commands;
pub mod input;
pub mod keyswitch_dialog;
pub mod navigation;
pub mod pattern_page;
pub(crate) mod prelude;
pub mod program_start;
pub mod prompts;
pub mod saving;
pub mod set_session;
