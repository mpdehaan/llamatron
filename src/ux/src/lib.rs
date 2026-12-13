// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's behavior and the descriptions of what it draws, with no display engine. A display engine asks
//! `UiWindow` for a description of each region, draws it, and sends back what the person did; every state lives here.
//! Until the model's pages are described, the window draws captured pages read from the files of `fixtures/`.

pub mod actions;
pub mod captured_pages;
pub mod description;
pub mod keys;
pub mod lights;
pub mod looks;
pub mod subwindows;
pub mod testing;
pub mod window;
