// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the screen is made of, which every other part of the tracker draws with and none of which knows a page: a
//! line of text and its styles, the helpers that fit text to a width, the theme colors, and a screen as an SVG picture.

pub mod drawing;
pub mod style;
pub mod svg;
pub mod text;
pub mod themes;
