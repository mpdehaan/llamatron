// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a two-octave keyboard that shows the notes of a scale or a chord.

use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_names::pairs::lookup;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{fill, units};
use llamatron_strings::{marks, named};

use crate::screen::drawing::{fit_aligned, Align};
use crate::screen::text::{cell_width, Text};
use crate::tables::choices::doubled_notes::{doubled_notes, DoubledNotes};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

const WHITE_KEYS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const BLACK_KEY_AFTER: [(i64, i64); 5] = [(0, 1), (2, 3), (5, 6), (7, 8), (9, 10)];
const OCTAVES: usize = 2;
const KEY_WIDTH: usize = 3;
const KEY_GAP: usize = 1;
const KEY_STRIDE: usize = KEY_WIDTH + KEY_GAP;
const WHITE_ROW_INDENT: usize = 4;
const BLACK_KEY_SHIFT: usize = 2;
const PIECES_A_KEY: usize = 2;
const NAMES_ROW: usize = 2;
/// Signed, because the result may be negative when a name is wider than its key.
const HALVES: i64 = units::HALVES as i64;

/// `chord` holds key numbers that count up from the lowest C.
pub struct Keyboard {
    pub root: String,
    pub half_steps: Vec<i64>,
    pub chord: Vec<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyKind {
    Chord,
    Scale,
    Outside,
}

pub type KeyRow = Vec<(String, Option<KeyKind>)>;

const KEY_COUNT: i64 = OCTAVES as i64 * HALF_STEPS_PER_OCTAVE;

pub fn chord_keys(
    note_names: &[String],
    inversion: Option<usize>,
    doubling: Option<&str>,
) -> Vec<i64> {
    let mut keys: Vec<i64> = Vec::new();
    let mut last = -1;
    for name in note_names {
        let mut key = semitones_above_c(name)
            .unwrap_or(0)
            .rem_euclid(HALF_STEPS_PER_OCTAVE);
        while key <= last {
            key += HALF_STEPS_PER_OCTAVE;
        }
        last = key;
        keys.push(key);
    }
    let raised_count = inversion.unwrap_or(0).min(keys.len());
    for key in keys.iter_mut().take(raised_count) {
        *key += HALF_STEPS_PER_OCTAVE;
    }
    if let Some(doubling) = doubling {
        keys = doubled_keys(&keys, doubling);
    }
    let mut keys: Vec<i64> = keys
        .into_iter()
        .map(|key| {
            if key < KEY_COUNT {
                key
            } else {
                key % HALF_STEPS_PER_OCTAVE + HALF_STEPS_PER_OCTAVE
            }
        })
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

fn doubled_keys(keys: &[i64], doubling: &str) -> Vec<i64> {
    let Some(&DoubledNotes {
        first,
        last,
        octaves,
        ..
    }) = doubled_notes(doubling)
    else {
        return keys.to_vec();
    };
    let mut by_pitch = keys.to_vec();
    by_pitch.sort_unstable();
    let count = by_pitch.len() as i64;
    let index = |position: i64| if position < 0 { (count + position).max(0) } else { position.min(count) } as usize;
    let (from, to) = (index(first), last.map_or(by_pitch.len(), index));
    let added: Vec<i64> = by_pitch[from..to.max(from)]
        .iter()
        .map(|key| key + octaves * HALF_STEPS_PER_OCTAVE)
        .collect();
    let mut all_keys: Vec<i64> = keys.iter().chain(&added).copied().collect();
    all_keys.sort_unstable();
    all_keys.dedup();
    if all_keys.first().is_some_and(|lowest| *lowest < 0) {
        all_keys = all_keys
            .into_iter()
            .map(|key| key + HALF_STEPS_PER_OCTAVE)
            .collect();
    }
    all_keys
}

pub fn one_octave_rows(pitch_class: i64) -> Vec<KeyRow> {
    let keyboard = Keyboard {
        root: SHARP_NAMES[pitch_class.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize].to_string(),
        half_steps: Vec::new(),
        chord: vec![pitch_class.rem_euclid(HALF_STEPS_PER_OCTAVE)],
    };
    let rows = keyboard.rows();
    let pieces = 1 + WHITE_KEYS.len() * PIECES_A_KEY;
    let width = WHITE_ROW_INDENT + WHITE_KEYS.len() * KEY_STRIDE;
    let names: String = rows[NAMES_ROW][0].0.chars().take(width).collect();
    vec![
        rows[0][..pieces].to_vec(),
        rows[1][..pieces].to_vec(),
        vec![(names.trim_end().to_string(), None)],
    ]
}

fn black_after(pitch_class: i64) -> Option<i64> {
    lookup(&BLACK_KEY_AFTER, &pitch_class).copied()
}

fn centered(text: &str, width: usize) -> String {
    fit_aligned(text, width, Align::Center)
}

impl Keyboard {
    fn root_pitch_class(&self) -> i64 {
        semitones_above_c(&self.root)
            .unwrap_or(0)
            .rem_euclid(HALF_STEPS_PER_OCTAVE)
    }

    fn pitch_classes(&self) -> Vec<i64> {
        let root = self.root_pitch_class();
        self.half_steps
            .iter()
            .map(|step| (root + step).rem_euclid(HALF_STEPS_PER_OCTAVE))
            .collect()
    }

    fn key_text(&self, pitch_class: i64) -> &'static str {
        if self.pitch_classes().contains(&pitch_class) {
            marks::MSG_KEY_IN_SCALE
        } else {
            marks::MSG_KEY_OUT_OF_SCALE
        }
    }

    fn white_keys(&self) -> Vec<(i64, usize)> {
        let mut keys = Vec::new();
        for octave in 0..OCTAVES {
            for (position, pitch_class) in WHITE_KEYS.iter().enumerate() {
                keys.push((
                    *pitch_class,
                    WHITE_ROW_INDENT + (octave * WHITE_KEYS.len() + position) * KEY_STRIDE,
                ));
            }
        }
        keys
    }

    fn black_row(&self) -> String {
        let mut line = " ".repeat(WHITE_ROW_INDENT + BLACK_KEY_SHIFT);
        for (pitch_class, _) in self.white_keys() {
            match black_after(pitch_class) {
                Some(black) => line.push_str(self.key_text(black)),
                None => line.push_str(&" ".repeat(KEY_WIDTH)),
            }
            line.push_str(&" ".repeat(KEY_GAP));
        }
        line.trim_end().to_string()
    }

    fn white_row(&self) -> String {
        let mut line = " ".repeat(WHITE_ROW_INDENT);
        for (pitch_class, _) in self.white_keys() {
            line.push_str(self.key_text(pitch_class));
            line.push_str(&" ".repeat(KEY_GAP));
        }
        line.trim_end().to_string()
    }

    fn names_row(&self) -> String {
        let root = self.root_pitch_class();
        let keys = self.white_keys();
        let mut characters: Vec<char> = " "
            .repeat(WHITE_ROW_INDENT + keys.len() * KEY_STRIDE)
            .chars()
            .collect();
        let write_text = |characters: &mut Vec<char>, start: usize, text: &str| {
            for (offset, character) in text.chars().enumerate() {
                if start + offset < characters.len() {
                    characters[start + offset] = character;
                } else {
                    characters.push(character);
                }
            }
        };
        for (position, (pitch_class, column)) in keys.iter().enumerate() {
            let note_name = SHARP_NAMES[*pitch_class as usize];
            let mut name = if *pitch_class == root {
                named(marks::MSG_ROOT_KEY_NAME, &[(fill::NAME, note_name.into())])
            } else {
                centered(note_name, KEY_WIDTH)
            };
            if black_after(*pitch_class) == Some(root)
                || (position > 0 && black_after(keys[position - 1].0) == Some(root))
            {
                name = String::new();
            }
            write_text(&mut characters, *column, &name);
        }
        for (pitch_class, column) in &keys {
            if black_after(*pitch_class) == Some(root) {
                let name = named(
                    marks::MSG_ROOT_KEY_NAME,
                    &[(fill::NAME, self.root.as_str().into())],
                );
                let start = (*column as i64
                    + BLACK_KEY_SHIFT as i64
                    + (KEY_WIDTH as i64 - cell_width(&name) as i64).div_euclid(HALVES))
                    as usize;
                write_text(&mut characters, start, &name);
            }
        }
        characters
            .into_iter()
            .collect::<String>()
            .trim_end()
            .to_string()
    }

    pub fn plain_rows(&self) -> Vec<KeyRow> {
        [self.black_row(), self.white_row(), self.names_row()]
            .into_iter()
            .map(|line| vec![(line, None)])
            .collect()
    }

    fn key_kind(&self, key: i64) -> KeyKind {
        if self.chord.contains(&key) {
            KeyKind::Chord
        } else if self
            .pitch_classes()
            .contains(&key.rem_euclid(HALF_STEPS_PER_OCTAVE))
        {
            KeyKind::Scale
        } else {
            KeyKind::Outside
        }
    }

    fn key_piece(&self, key: i64) -> (String, Option<KeyKind>) {
        let kind = self.key_kind(key);
        let text = match kind {
            KeyKind::Chord => marks::MSG_KEY_IN_CHORD,
            KeyKind::Scale => marks::MSG_KEY_OF_SCALE_OUTLINED,
            KeyKind::Outside => marks::MSG_KEY_OUT_OF_SCALE,
        };
        (text.to_string(), Some(kind))
    }

    pub fn rows(&self) -> Vec<KeyRow> {
        let mut black: KeyRow = vec![(" ".repeat(WHITE_ROW_INDENT + BLACK_KEY_SHIFT), None)];
        let mut white: KeyRow = vec![(" ".repeat(WHITE_ROW_INDENT), None)];
        for octave in 0..OCTAVES as i64 {
            for pitch_class in WHITE_KEYS {
                let first = octave * HALF_STEPS_PER_OCTAVE;
                match black_after(pitch_class) {
                    Some(after) => black.push(self.key_piece(first + after)),
                    None => black.push((" ".repeat(KEY_WIDTH), None)),
                }
                black.push((" ".repeat(KEY_GAP), None));
                white.push(self.key_piece(first + pitch_class));
                white.push((" ".repeat(KEY_GAP), None));
            }
        }
        vec![black, white, vec![(self.names_row(), None)]]
    }
}

pub struct KeyboardView {
    pub rows: Vec<KeyRow>,
}

impl KeyboardView {
    fn line(row: &KeyRow) -> Text {
        let mut line = Text::default();
        for (text, kind) in row {
            line.append(text, style_of(key_role(*kind)));
        }
        line
    }
}

fn key_role(kind: Option<KeyKind>) -> Role {
    match kind {
        Some(KeyKind::Chord) => Role::ChordKey,
        Some(KeyKind::Scale) => Role::ScaleKey,
        Some(KeyKind::Outside) => Role::OutsideKey,
        None => Role::Plain,
    }
}

impl Widget for KeyboardView {
    fn measure(&self, _width: usize) -> Size {
        let widest = self.rows.iter().map(|row| Self::line(row).cell_len()).max();
        Size {
            width: widest.unwrap_or(0),
            height: self.rows.len(),
        }
    }

    fn draw(&self, _width: usize, _map: &mut Map) -> Vec<Text> {
        self.rows.iter().map(Self::line).collect()
    }
}

#[cfg(test)]
mod tests {
    use llamatron_engine::units::{MAJOR_THIRD, PERFECT_FIFTH};

    use super::*;
    use crate::screen::style::Style;

    fn c_major_with_triad() -> Keyboard {
        let major_steps = WHITE_KEYS.to_vec();
        let triad = vec![0, MAJOR_THIRD, PERFECT_FIFTH];
        Keyboard {
            root: SHARP_NAMES[0].to_string(),
            half_steps: major_steps,
            chord: triad,
        }
    }

    fn widest(view: &KeyboardView) -> usize {
        let any_width = 0;
        let lines = view.draw(any_width, &mut Map::default());
        lines.iter().map(Text::cell_len).max().unwrap_or(0)
    }

    #[test]
    fn a_keyboard_is_three_lines_as_wide_as_it_measures() {
        let keyboard = c_major_with_triad();
        let any_width = 0;
        let lines = 3;
        for rows in [keyboard.plain_rows(), keyboard.rows()] {
            let view = KeyboardView { rows };
            let size = view.measure(any_width);
            assert_eq!(size.height, lines);
            assert_eq!(size.width, widest(&view));
        }
    }

    #[test]
    fn keys_are_drawn_in_their_kinds_roles() {
        let keyboard = c_major_with_triad();
        let any_width = 0;
        let styles = |rows: Vec<KeyRow>| -> Vec<Style> {
            let view = KeyboardView { rows };
            let lines = view.draw(any_width, &mut Map::default());
            lines
                .iter()
                .flat_map(Text::segments)
                .map(|segment| segment.style)
                .collect()
        };
        let role = |role: Role| Style::parse(style_of(role));
        let by_kind = styles(keyboard.rows());
        assert!(by_kind.contains(&role(Role::ChordKey)));
        assert!(by_kind.contains(&role(Role::ScaleKey)));
        let plain = styles(keyboard.plain_rows());
        assert!(plain.iter().all(|style| *style == role(Role::Plain)));
    }
}
