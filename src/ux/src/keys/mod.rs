// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys as the display engine names them, decoded into the session's `Key`; which action a key does is the table
//! of actions' (`actions::action_for`).

pub mod key_names;

#[cfg(test)]
mod tests;
