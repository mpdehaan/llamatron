// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Why talking with a plugin's process failed.

/// Why a command, an answer or the memory shared with a plugin's process could not be used.
#[derive(Debug, thiserror::Error)]
pub enum PluginHostError {
    #[error("the plugin's process could not be reached: {0}")]
    Pipe(#[from] std::io::Error),
    #[error("a message from the plugin's process cannot be read: {0}")]
    Unreadable(&'static str),
    #[error("the memory shared with the plugin's process could not be made: {0}")]
    SharedMemory(String),
    #[error("the plugin's process did not finish a span in time")]
    Late,
}
