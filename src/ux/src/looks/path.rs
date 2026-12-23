// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The path over the page described from the pages open: a part for each, named by its caption, its target standing for
//! its place among them.

use llamatron_model::addresses::scope::ReadScope;
use llamatron_session::navigation::trail::{PageTrail, PageVisit};
use llamatron_strings::text::window::{MSG_WINDOW_PATH_SEPARATOR, MSG_WINDOW_STATUS_SEPARATOR};

use crate::description::path::{UiPathDescription, UiPathPart};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The path of the pages open, Arrange first, a part for each page that has a caption.
pub fn describe_path(trail: &PageTrail, scope: ReadScope<'_>) -> UiPathDescription {
    let part = |(at, visit): (usize, &PageVisit)| {
        let target = UiTargetRange::Path.first() + u32::try_from(at).ok()?;
        Some(UiPathPart { caption: visit.caption(scope)?, target: UiTargetId(target) })
    };
    let parts: Vec<UiPathPart> = trail.visits().enumerate().filter_map(part).collect();
    let texts: Vec<String> = parts.iter().map(|part| part.caption.text()).collect();
    UiPathDescription {
        text: texts.join(&format!(" {MSG_WINDOW_PATH_SEPARATOR} ")),
        parts,
        separator: MSG_WINDOW_PATH_SEPARATOR.to_string(),
        status_separator: MSG_WINDOW_STATUS_SEPARATOR.to_string(),
    }
}

/// The place among the pages open of the page a part of the path stands for; none for another target.
pub fn path_place(target: UiTargetId) -> Option<usize> {
    UiTargetRange::Path.place_of(target)
}
