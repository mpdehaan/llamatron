// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages that list and edit patterns.

pub(crate) mod pattern_editor;
pub(crate) mod patterns_page;
pub(crate) mod rows_view;
pub(crate) mod statements;
pub(crate) mod whole_pattern;

pub(crate) fn open_pattern(
    app: &crate::page_core::app::App,
    name: &str,
) -> Box<dyn crate::page_core::page::Page> {
    Box::new(pattern_editor::PatternEditor::new(app, name))
}

pub(crate) fn open_clip_pattern(
    app: &crate::page_core::app::App,
    name: &str,
    opener_crumbs: Vec<String>,
    track: &str,
) -> Box<dyn crate::page_core::page::Page> {
    Box::new(pattern_editor::PatternEditor::opened_from(app, name, opener_crumbs, track))
}

pub(crate) fn open_preview_pattern(
    app: &crate::page_core::app::App,
    key: &str,
    opener_crumbs: Vec<String>,
) -> Box<dyn crate::page_core::page::Page> {
    Box::new(pattern_editor::PatternEditor::opened_for_preview(app, key, opener_crumbs))
}
