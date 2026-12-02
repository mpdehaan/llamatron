// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The text UI's frame: the tracker and its page stack, a page, keys and stepping, the terminal, and starting up.

pub mod app;
pub mod everywhere;
#[cfg(test)]
mod history_tests;
pub mod keys;
pub mod launch;
pub(crate) mod move_mode;
pub(crate) mod offers;
pub mod page;
pub mod page_stack;
pub mod startup;
pub mod stepping;
pub mod terminal;
pub(crate) mod typed_digits;
