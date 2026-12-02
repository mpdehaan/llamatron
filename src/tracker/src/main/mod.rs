// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program around the pages, which uses them: the tracker and its stack of pages, the terminal, and starting up.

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
