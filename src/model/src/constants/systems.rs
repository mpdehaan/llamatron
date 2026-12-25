// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the program does on the system it runs on.

/// Whether this system hosts plugins: macOS alone for now, so that elsewhere the Engine field does not offer Plugin.
pub const HOSTS_PLUGINS: bool = cfg!(target_os = "macos");
