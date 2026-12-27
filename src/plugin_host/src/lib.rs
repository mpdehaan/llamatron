// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of hosting a VST3 plugin that the backend shares with the program `llamatron-plugin-host`, which runs one
//! plugin in a process of its own: the commands and answers they send each other, the memory a span crosses through,
//! the finding of the plugins installed, and which build of the program runs a plugin.

pub mod commands;
pub mod constants;
pub mod error;
pub mod found;
pub mod processors;
#[cfg(unix)]
pub mod shared_block;
