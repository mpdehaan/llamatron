// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Shapes";
pub const MSG_KIND_WORD: &str = generator_names::SHAPES;
pub const MSG_CAPTION_WORD: &str = generator_names::SHAPES;
pub const MSG_CHANGED_WORD: &str = "Shapes";
pub const MSG_SWELL_ACCENT_LABEL: &str = "Swell accent";
pub const HELP_PAGE: &str = "\nShapes a section over time: Density, how many notes play; Swell, how loud; Articulate, how long each sounds.\nEach runs from its Start to its End, in percent, over its Over, then holds, repeats or bounces back by Then.\nA shape whose Start and End are both blank does nothing. Swell accent makes the strong beats louder.\n";
