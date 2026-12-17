// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scale a melodic pattern plays in, as the Scale field over its drawing says it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{fill, labels, marks, messages, named, names, shown};

use crate::addresses::scope::ReadScope;
use crate::objects::instrument::previews::preview_scale_instrument;
use crate::objects::naming::same_name;
use crate::objects::pattern::notes::{self, scale_root, scales_of_pattern};
use crate::objects::scale::KIND;

/// The scale a pattern of a name plays in on the song of a scope: its name, with its root and kind beside it where the
/// name does not say them; else that it plays in none, or that its scale varies from scene to scene.
pub fn shown_pattern_scale(scope: ReadScope<'_>, name: &str) -> String {
    let scales = scales_of_pattern(scope.setlist(), scope.song(), name);
    match scales.as_slice() {
        [] => messages::MSG_NO_SCALE.to_string(),
        [scale] => one_scale(scope, scale),
        _ => labels::MSG_SEVERAL_SCALES.to_string(),
    }
}

/// A scale's name, with its root and kind beside it where the name does not say them.
fn one_scale(scope: ReadScope<'_>, scale: &str) -> String {
    let setlist = scope.setlist();
    let root = scale_root(setlist, scale);
    let kind = setlist.named_scale(scale).map_or(String::new(), |found| found.get(&KIND));
    let default = named(
        names::MSG_DEFAULT_SCALE_NAME,
        &[(fill::ROOT, root.as_str().into()), (fill::KIND, kind.as_str().into())],
    );
    let legacy = named(
        names::MSG_LEGACY_SCALE_NAME,
        &[
            (fill::ROOT, root.as_str().into()),
            (fill::KIND, as_title(&as_words(&kind)).as_str().into()),
        ],
    );
    if same_name(scale, &default) || same_name(scale, &legacy) {
        return scale.to_string();
    }
    let notes = shown::scale_root_and_kind(&root, &kind);
    if preview_scale_instrument(scale).is_some() {
        return notes;
    }
    let name = notes::shown_scale_name(scale);
    named(
        marks::MSG_SCALE_SHOWN,
        &[(fill::NAME, name.as_str().into()), (fill::NOTES, notes.as_str().into())],
    )
}
