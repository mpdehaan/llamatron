// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a scale's page shows under its settings, as every front end draws it: its notes, what uses it, and its notes on
//! a keyboard.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::fundamentals::chord_text::ChordScale;
use llamatron_model::objects::scale::{KIND, ROOT};
use llamatron_model::objects::setlist::uses::uses_counted;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::values::scale::{scale_notes, ScaleType};
use llamatron_strings::text::fill;
use llamatron_strings::{messages, named};

use crate::drawn::Drawing;
use crate::keyboard::Keyboard;
use crate::text::{cell_width, Text};
use crate::{Styles, INDENT};

/// The drawing under a scale's settings: its root, kind and notes, what uses it, a blank line, and its notes on a
/// keyboard across a width.
pub fn scale_drawing(setlist: &Setlist, name: &str, width: usize) -> Drawing {
    let (root, kind) = match setlist.named_scale(name) {
        Some(found) => (found.get(&ROOT), found.get(&KIND)),
        None => (String::new(), String::new()),
    };
    let notes = named(
        messages::MSG_SCALE_NOTES_DETAIL,
        &[
            (fill::ROOT, root.as_str().into()),
            (fill::KIND, ScaleType::shown_name_of(&kind).as_str().into()),
            (fill::NOTES, scale_notes(&root, &kind).as_str().into()),
        ],
    );
    let mut lines = vec![
        Text::styled(&format!("{INDENT}{notes}"), Styles::DIM),
        Text::styled(&uses_line(setlist, name), Styles::DIM),
        Text::default(),
    ];
    let names = ChordScale::new(&root, &kind).map_or_else(Vec::new, |scale| scale.note_names());
    let indent = cell_width(INDENT);
    let keyboard = Keyboard::from_scale(&names, width.saturating_sub(indent));
    let top = lines.len();
    lines.extend(keyboard.lines().into_iter().map(|line| {
        let mut indented = Text::plain(INDENT);
        indented.append_text(&line);
        indented
    }));
    let mut drawing = Drawing::from_lines(&lines);
    keyboard.add_shapes(&mut drawing, (top, indent));
    drawing.widen_to_shapes();
    drawing
}

/// What uses a scale, counted by songs, scenes and clips; a note that nothing does.
fn uses_line(setlist: &Setlist, name: &str) -> String {
    let uses = uses_counted(setlist, SetSectionWords::SCALES, name);
    if uses.is_empty() {
        return messages::MSG_SCALE_UNUSED_NOTE.to_string();
    }
    named(messages::MSG_SCALE_USES_NOTE, &[(fill::USES, uses.as_str().into())])
}
