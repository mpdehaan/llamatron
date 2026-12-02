// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keyboard widget: a two-octave keyboard drawn in text, showing which keys a scale or a chord uses, the black keys
//! on a row above the white keys and the names beneath bracketing the root. The Scale page draws it plain, the scale's
//! keys filled and the rest hatched; the Chord dialog and the keyswitch note picker draw its keys by kind.

use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::SHARP_NAMES;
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
/// The pieces a white key's row is drawn in, its key and the gap after it; and the row the keys' names stand on.
const PIECES_A_KEY: usize = 2;
const NAMES_ROW: usize = 2;
/// The halves either side of a centered name, in the whole numbers that may fall below zero where a name is wider than
/// its key.
const HALVES: i64 = units::HALVES as i64;

pub struct Keyboard {
    pub root: String,
    pub half_steps: Vec<i64>,
    /// The keys a chord's notes are, numbered from the lowest C, which rows() draws apart.
    pub chord: Vec<i64>,
}

/// What a key of the keyboard is when a chord is drawn on it: a key of the chord, of the scale, or outside the scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyKind {
    Chord,
    Scale,
    Outside,
}

/// A line of a keyboard as pieces, each a text and the kind of key it is, or None for what is no key.
pub type KeyRow = Vec<(String, Option<KeyKind>)>;

/// How many keys the keyboard has, numbered from its lowest C.
const KEY_COUNT: i64 = OCTAVES as i64 * HALF_STEPS_PER_OCTAVE;

/// The keys of the keyboard a chord's notes are, as numbers from the lowest C: the root in the first octave and each note
/// after it the next key up of its name, an inversion's lowest notes an octave higher, and a note past the last key an
/// octave lower, so that every note of the chord has a key.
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
    let raised = inversion.unwrap_or(0).min(keys.len());
    for key in keys.iter_mut().take(raised) {
        *key += HALF_STEPS_PER_OCTAVE;
    }
    if let Some(doubling) = doubling {
        keys = doubled_keys(&keys, doubling);
    }
    let mut shown: Vec<i64> = keys
        .into_iter()
        .map(|key| {
            if key < KEY_COUNT {
                key
            } else {
                key % HALF_STEPS_PER_OCTAVE + HALF_STEPS_PER_OCTAVE
            }
        })
        .collect();
    shown.sort_unstable();
    shown.dedup();
    shown
}

/// A chord's keys with those its Double row plays again an octave away, as the Realizer plays them, the whole moved up an
/// octave where a note doubled down would fall below the keyboard's lowest C.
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
    // The places are a slice's, a negative one counted from the end.
    let at = |place: i64| if place < 0 { (count + place).max(0) } else { place.min(count) } as usize;
    let (from, to) = (at(first), last.map_or(by_pitch.len(), at));
    let added: Vec<i64> = by_pitch[from..to.max(from)]
        .iter()
        .map(|key| key + octaves * HALF_STEPS_PER_OCTAVE)
        .collect();
    let mut every: Vec<i64> = keys.iter().chain(&added).copied().collect();
    every.sort_unstable();
    every.dedup();
    if every.first().is_some_and(|lowest| *lowest < 0) {
        every = every
            .into_iter()
            .map(|key| key + HALF_STEPS_PER_OCTAVE)
            .collect();
    }
    every
}

/// The three lines of one octave of keys, one key filled and its name bracketed: the keyswitch note picker's keys.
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
    BLACK_KEY_AFTER
        .iter()
        .find(|(white, _)| *white == pitch_class)
        .map(|(_, black)| *black)
}

/// Text centered as Python's str.center centers it.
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
            for (place, pitch_class) in WHITE_KEYS.iter().enumerate() {
                keys.push((
                    *pitch_class,
                    WHITE_ROW_INDENT + (octave * WHITE_KEYS.len() + place) * KEY_STRIDE,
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
        let put = |characters: &mut Vec<char>, start: usize, text: &str| {
            for (offset, character) in text.chars().enumerate() {
                if start + offset < characters.len() {
                    characters[start + offset] = character;
                } else {
                    characters.push(character);
                }
            }
        };
        for (place, (pitch_class, column)) in keys.iter().enumerate() {
            let note_name = SHARP_NAMES[*pitch_class as usize];
            let mut name = if *pitch_class == root {
                named(marks::MSG_ROOT_KEY_NAME, &[(fill::NAME, note_name.into())])
            } else {
                centered(note_name, KEY_WIDTH)
            };
            if black_after(*pitch_class) == Some(root)
                || (place > 0 && black_after(keys[place - 1].0) == Some(root))
            {
                name = String::new();
            }
            put(&mut characters, *column, &name);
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
                put(&mut characters, start, &name);
            }
        }
        characters
            .into_iter()
            .collect::<String>()
            .trim_end()
            .to_string()
    }

    /// The keyboard's three lines as the Scale page shows it, plain, a scale's keys filled and the rest empty, each line
    /// one piece of no kind.
    pub fn plain_rows(&self) -> Vec<KeyRow> {
        [self.black_row(), self.white_row(), self.names_row()]
            .into_iter()
            .map(|line| vec![(line, None)])
            .collect()
    }

    /// What a key is, by its number from the lowest C.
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

    /// A key as a piece: a chord's key filled, a scale's outlined and one outside the scale hatched.
    fn key_piece(&self, key: i64) -> (String, Option<KeyKind>) {
        let kind = self.key_kind(key);
        let text = match kind {
            KeyKind::Chord => marks::MSG_KEY_IN_CHORD,
            KeyKind::Scale => marks::MSG_KEY_OF_SCALE_OUTLINED,
            KeyKind::Outside => marks::MSG_KEY_OUT_OF_SCALE,
        };
        (text.to_string(), Some(kind))
    }

    /// The keyboard's three lines as pieces: the black keys, the white keys, and the names, with the chord's keys told apart
    /// from the scale's.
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

/// A keyboard drawn: its rows of pieces, each piece in its kind of key's role, the chord's keys bold and colored, the
/// scale's colored and those outside it dim, and what is no key plain.
pub struct KeyboardView {
    pub rows: Vec<KeyRow>,
}

impl KeyboardView {
    /// One row drawn, piece by piece.
    fn line(row: &KeyRow) -> Text {
        let mut line = Text::default();
        for (text, kind) in row {
            line.append(text, style_of(role_of(*kind)));
        }
        line
    }
}

/// The role a piece of a keyboard is drawn in, by its kind of key.
fn role_of(kind: Option<KeyKind>) -> Role {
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

    /// A keyboard of C major, whose notes are the white keys, with a C major triad on it.
    fn c_major_with_triad() -> Keyboard {
        let major_steps = WHITE_KEYS.to_vec();
        let triad = vec![0, MAJOR_THIRD, PERFECT_FIFTH];
        Keyboard {
            root: SHARP_NAMES[0].to_string(),
            half_steps: major_steps,
            chord: triad,
        }
    }

    /// The widest line drawn.
    fn widest(view: &KeyboardView) -> usize {
        let any_width = 0;
        let lines = view.draw(any_width, &mut Map::default());
        lines.iter().map(Text::cell_len).max().unwrap_or(0)
    }

    /// Plain or by kind, the keyboard is its three lines, black keys, white keys and names, as wide as it measures.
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

    /// Drawn by kind, the chord's keys take the chord's role and the scale's keys the scale's; drawn plain, nothing is
    /// styled.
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
