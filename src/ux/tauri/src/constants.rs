// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the program shares with its configuration and its page.

/// The window's label in `tauri.conf.json`.
pub const MAIN_WINDOW: &str = "main";
/// The share of the screen's room the window opens at, each way, as nine tenths (the user, 2026-12-11).
pub const SCREEN_SHARE: (u32, u32) = (9, 10);
/// The event that carries a description the page did not ask for (`src/ux/tauri/web/src/bridge.ts`).
pub const DESCRIPTION_EVENT: &str = "description";
/// The test door's answer from the page to the step that asks whether it listens
/// (`src/ux/tauri/web/src/tests/door.ts`).
pub const READY_ANSWER: &str = "ready";
