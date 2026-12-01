// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Timing";
pub const MSG_KIND_WORD: &str = generator_names::TIMING;
pub const MSG_CAPTION_WORD: &str = generator_names::TIMING;
pub const MSG_CHANGED_WORD: &str = "Timing";
pub const MSG_RUSH: &str = "Rush";
pub const MSG_DRAG: &str = "Drag";
pub const MSG_SHORTEN: &str = "Shorten";
pub const MSG_GLIDE: &str = "Glide";
pub const MSG_RUSH_NOTE: &str = "a note starting on a step that is on plays early";
pub const MSG_DRAG_NOTE: &str = "a note starting on a step that is on plays late";
pub const MSG_SHORTEN_NOTE: &str = "a note starting on a step that is on plays short";
pub const MSG_GLIDE_NOTE: &str = "a note starting on a step that is on glides into the next note";
pub const MSG_STEP_LABEL: &str = "{part} step";
pub const MSG_AMOUNT_LABEL: &str = "{part} amount";
pub const MSG_STEPS_LABEL: &str = "{part} steps";
pub const HELP_PAGE: &str = "\nRush plays notes early and Drag plays them late, by a share of a step; Shorten plays them short; Glide runs them into the next.\nEach is a row of steps from each clip's start, at its own Step, the pattern's step size unless set; a note starting on a\nstep that is on is changed. ENTER on Steps opens the row. A part with no step on does nothing.\n";
pub const MSG_TAB_LABEL: &str = "Timing";
