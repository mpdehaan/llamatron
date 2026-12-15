// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Starts the tracker and runs it in a terminal.

pub mod command_line;
pub(crate) mod launch;
pub(crate) mod page_stack;
mod replacing_set;
#[cfg(test)]
mod screen_parts_tests;
pub mod startup;
pub mod take_routes;
pub(crate) mod terminal;
pub mod tracker;
