// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the page draws, region by region: plain data, every value already as its text, serialized as it crosses to the
//! page. The page's types are generated from these by `ts-rs`, so a description is declared once, here.

pub mod arrange;
pub mod boot;
pub mod button_bar;
pub mod context_bar;
pub mod details;
pub mod drag;
pub mod drawing;
pub mod legend;
pub mod list;
pub mod menu_bar;
pub mod page;
pub mod pattern_row;
pub mod patterns;
pub mod sidebar;
pub mod subwindow;
pub mod top_bar;
pub mod window;

#[cfg(test)]
mod tests;
