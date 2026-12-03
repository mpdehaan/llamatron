// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Starts the tracker and runs it in a terminal.

#[cfg(test)]
mod history_tests;
pub mod launch;
pub mod page_stack;
mod replacing_set;
#[cfg(test)]
mod screen_parts_tests;
pub mod startup;
pub mod terminal;
pub mod tracker;
