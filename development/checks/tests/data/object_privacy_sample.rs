// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the object privacy check's test, outside the model: each line the check must report carries the mark
//! `flagged`.

fn copied(clip: &Clip, other: &mut Clip) {
    let name = clip.stored_value(NAME); // flagged
    other.set_written(NAME, name.cloned()); // flagged
}

fn typed(clip: &Clip, target: &Target, document: &Document) -> Option<String> {
    let _ = target.stored_value(document, KEY);
    clip.name()
}
