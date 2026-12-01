// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's form as plain nodes: its fields, with nothing of how they look, which drawing.rs here draws. The
//! tab box a form may hold is a widget of its own, `widgets::panels::tab_box`.

pub mod drawing;
pub mod gauges;
pub(crate) mod handlers;
pub mod nodes;
