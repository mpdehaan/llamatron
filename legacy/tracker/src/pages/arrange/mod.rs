// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange, and the pages of its tracks, scenes and clips.

pub(crate) mod arrange_page;
pub(crate) mod arrange_tabs;
pub(crate) mod clip_page;
pub(crate) mod details;
pub(crate) mod scene_page;
pub(crate) mod scene_view;
pub(crate) mod track_editor;
pub(crate) mod track_sides;

use llamatron_session::music::lengths::{problem_note, Lengths};

use crate::prelude::*;

/// The line under a scene's or a clip's settings saying why the scene's length cannot be worked out, cut to the width.
fn problem_line(lengths: &Lengths, index: usize, width: usize) -> Option<Text> {
    let mut line = Text::plain(&problem_note(lengths, index)?);
    line.truncate(width);
    Some(line)
}
