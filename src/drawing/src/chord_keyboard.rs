// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the Chord window shows under its settings: the sentences that say the chord, over the notes it sounds on a
//! keyboard.

use llamatron_model::addresses::chord_ref::ChordNote;

use crate::drawn::Drawing;
use crate::fit;
use crate::keyboard::Keyboard;
use crate::text::Text;

/// Fixed, so that the window stays as tall as the chord changes.
const SENTENCE_LINES: usize = 3;

/// Under a blank line the sentences that say a chord, each cut to a width, another blank line, and the chord's notes on a
/// keyboard, which has none chosen where no scale tells what they are.
pub fn chord_drawing(sentences: &[String], notes: &[ChordNote], width: usize) -> Drawing {
    let mut lines = vec![Text::default()];
    let said = sentences.iter().take(SENTENCE_LINES);
    lines.extend(said.map(|sentence| Text::plain(fit(sentence, width).trim_end())));
    let keyboard = Keyboard::from_chord(notes);
    let top = 1 + SENTENCE_LINES + 1;
    lines.resize(top, Text::default());
    lines.extend(keyboard.lines());
    let mut drawing = Drawing::from_lines(&lines);
    keyboard.add_shapes(&mut drawing, (top, 0));
    drawing.widen_to_shapes();
    drawing
}
