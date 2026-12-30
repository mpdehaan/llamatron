// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window of a note shows under its chord's settings, as every front end draws it: the chord's name over its
//! notes on a keyboard.

use llamatron_model::fundamentals::chord_text::ChordInWords;

use crate::drawn::Drawing;
use crate::keyboard::Keyboard;
use crate::text::Text;
use crate::Styles;

/// A chord's name, a blank line, and its notes on a keyboard; none where no scale tells what its notes are.
pub fn chord_drawing(chord: &ChordInWords) -> Option<Drawing> {
    let note_names = chord.note_names();
    if note_names.is_empty() {
        return None;
    }
    let keyboard = Keyboard::from_chord(&note_names, chord.inversion, chord.doubling.as_deref());
    let mut lines = vec![Text::styled(&chord.name(), Styles::CHORD_NAME), Text::default()];
    let top = lines.len();
    lines.extend(keyboard.lines());
    let mut drawing = Drawing::from_lines(&lines);
    keyboard.add_shapes(&mut drawing, (top, 0));
    drawing.widen_to_shapes();
    Some(drawing)
}
