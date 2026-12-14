// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a keyboard that shows the notes of a scale or a chord: two octaves for a chord, and one run of a scale, from
//! its root to the root an octave above, for a scale's page.

use llamatron_math::constants::units;
use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::marks;
use llamatron_strings::utils::pairs::lookup;

use crate::drawing::text::{cell_width, Text};
use crate::drawing::theme::{style_of, TextRole};
use crate::drawing::{fit_aligned, Align};
use crate::music::doubled_notes::{doubled_notes, DoubleChoice};
use crate::prelude::*;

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

/// The keys a keyboard draws, its lowest and its highest, counted up from the lowest C.
#[derive(Clone, Copy, Debug, PartialEq)]
struct KeySpan {
    lowest: i64,
    highest: i64,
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
        let mut key = semitones_above_c(name).unwrap_or(0).rem_euclid(HALF_STEPS_PER_OCTAVE);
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
    let Some(&DoubleChoice { first, last, octaves, .. }) = doubled_notes(doubling) else {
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
        all_keys = all_keys.into_iter().map(|key| key + HALF_STEPS_PER_OCTAVE).collect();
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
        semitones_above_c(&self.root).unwrap_or(0).rem_euclid(HALF_STEPS_PER_OCTAVE)
    }

    fn pitch_classes(&self) -> Vec<i64> {
        let root = self.root_pitch_class();
        self.half_steps.iter().map(|step| (root + step).rem_euclid(HALF_STEPS_PER_OCTAVE)).collect()
    }

    fn key_text(&self, pitch_class: i64) -> &'static str {
        if self.pitch_classes().contains(&pitch_class) {
            marks::MSG_KEY_IN_SCALE
        } else {
            marks::MSG_KEY_OUT_OF_SCALE
        }
    }

    /// Every key of both octaves, counted from the lowest C.
    fn both_octaves() -> KeySpan {
        KeySpan { lowest: 0, highest: KEY_COUNT - 1 }
    }

    /// One run of the scale: from its root's key, or the white key under it where the root is black, to the root an
    /// octave above.
    fn scale_run(&self) -> KeySpan {
        let root = self.root_pitch_class();
        let lowest = if WHITE_KEYS.contains(&root) { root } else { root - 1 };
        KeySpan { lowest, highest: root + HALF_STEPS_PER_OCTAVE }
    }

    /// The white keys of a span by their pitch classes, each with its column.
    fn white_keys(span: KeySpan) -> Vec<(i64, usize)> {
        let white = (span.lowest..=span.highest)
            .filter(|key| WHITE_KEYS.contains(&key.rem_euclid(HALF_STEPS_PER_OCTAVE)));
        let columns = (0..).map(|position| WHITE_ROW_INDENT + position * KEY_STRIDE);
        white.map(|key| key.rem_euclid(HALF_STEPS_PER_OCTAVE)).zip(columns).collect()
    }

    fn black_row(&self, span: KeySpan) -> String {
        let mut line = " ".repeat(WHITE_ROW_INDENT + BLACK_KEY_SHIFT);
        let keys = Keyboard::white_keys(span);
        let last = keys.len().saturating_sub(1);
        for (position, (pitch_class, _)) in keys.into_iter().enumerate() {
            // The black key after the span's last white key lies past the span's end, but where the span ends on it.
            let is_past_the_end = position == last
                && black_after(pitch_class) != Some(span.highest.rem_euclid(HALF_STEPS_PER_OCTAVE));
            match black_after(pitch_class).filter(|_| !is_past_the_end) {
                Some(black) => line.push_str(self.key_text(black)),
                None => line.push_str(&" ".repeat(KEY_WIDTH)),
            }
            line.push_str(&" ".repeat(KEY_GAP));
        }
        line.trim_end().to_string()
    }

    fn white_row(&self, span: KeySpan) -> String {
        let mut line = " ".repeat(WHITE_ROW_INDENT);
        for (pitch_class, _) in Keyboard::white_keys(span) {
            line.push_str(self.key_text(pitch_class));
            line.push_str(&" ".repeat(KEY_GAP));
        }
        line.trim_end().to_string()
    }

    fn names_row(&self, span: KeySpan) -> String {
        let root = self.root_pitch_class();
        let keys = Keyboard::white_keys(span);
        let mut characters: Vec<char> =
            " ".repeat(WHITE_ROW_INDENT + keys.len() * KEY_STRIDE).chars().collect();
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
                let name =
                    named(marks::MSG_ROOT_KEY_NAME, &[(fill::NAME, self.root.as_str().into())]);
                let start = (*column as i64
                    + BLACK_KEY_SHIFT as i64
                    + (KEY_WIDTH as i64 - cell_width(&name) as i64).div_euclid(HALVES))
                    as usize;
                write_text(&mut characters, start, &name);
            }
        }
        characters.into_iter().collect::<String>().trim_end().to_string()
    }

    /// The keys of one run of the scale, as a scale's page draws them, without the kinds' styles.
    pub fn plain_rows(&self) -> Vec<KeyRow> {
        let run = self.scale_run();
        [self.black_row(run), self.white_row(run), self.names_row(run)]
            .into_iter()
            .map(|line| vec![(line, None)])
            .collect()
    }

    fn key_kind(&self, key: i64) -> KeyKind {
        if self.chord.contains(&key) {
            KeyKind::Chord
        } else if self.pitch_classes().contains(&key.rem_euclid(HALF_STEPS_PER_OCTAVE)) {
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
        vec![black, white, vec![(self.names_row(Keyboard::both_octaves()), None)]]
    }
}

pub struct KeyboardView {
    pub rows: Vec<KeyRow>,
}

impl KeyboardView {
    /// The keyboard's lines, a line a row of keys.
    pub fn lines(&self) -> Vec<Text> {
        self.rows.iter().map(Self::line).collect()
    }

    fn line(row: &KeyRow) -> Text {
        let mut line = Text::default();
        for (text, kind) in row {
            line.append(text, style_of(key_role(*kind)));
        }
        line
    }
}

fn key_role(kind: Option<KeyKind>) -> TextRole {
    match kind {
        Some(KeyKind::Chord) => TextRole::ChordKey,
        Some(KeyKind::Scale) => TextRole::ScaleKey,
        Some(KeyKind::Outside) => TextRole::OutsideKey,
        None => TextRole::Plain,
    }
}

#[cfg(test)]
mod tests {
    use llamatron_engine::units::{MAJOR_THIRD, PERFECT_FIFTH};

    use super::*;
    use crate::drawing::style::Style;

    fn c_major_with_triad() -> Keyboard {
        let major_steps = WHITE_KEYS.to_vec();
        let triad = vec![0, MAJOR_THIRD, PERFECT_FIFTH];
        Keyboard { root: SHARP_NAMES[0].to_string(), half_steps: major_steps, chord: triad }
    }

    #[test]
    fn a_keyboard_is_three_lines() {
        let keyboard = c_major_with_triad();
        let lines = 3;
        for rows in [keyboard.plain_rows(), keyboard.rows()] {
            let view = KeyboardView { rows };
            assert_eq!(view.lines().len(), lines);
        }
    }

    #[test]
    fn keys_are_drawn_in_their_kinds_roles() {
        let keyboard = c_major_with_triad();
        let styles = |rows: Vec<KeyRow>| -> Vec<Style> {
            let view = KeyboardView { rows };
            let lines = view.lines();
            lines.iter().flat_map(Text::segments).map(|segment| segment.style).collect()
        };
        let role = |role: TextRole| Style::parse(style_of(role));
        let by_kind = styles(keyboard.rows());
        assert!(by_kind.contains(&role(TextRole::ChordKey)));
        assert!(by_kind.contains(&role(TextRole::ScaleKey)));
        let plain = styles(keyboard.plain_rows());
        assert!(plain.iter().all(|style| *style == role(TextRole::Plain)));
    }

    /// The drawn line of a row of plain keys.
    fn line(rows: &[KeyRow], row: usize) -> String {
        rows[row].iter().map(|(text, _)| text.as_str()).collect()
    }

    /// A scale's page draws one run of its scale: from its root's key, dark, to the root an octave above, and no key
    /// past it; a black root starts from the white key under it.
    #[test]
    fn a_scales_keyboard_runs_from_its_root_to_the_root_an_octave_above() {
        let white_row = 1;
        let major = WHITE_KEYS.iter().map(|key| key - WHITE_KEYS[0]).collect::<Vec<_>>();
        let d = SHARP_NAMES[D];
        let d_major = Keyboard { root: d.to_string(), half_steps: major, chord: Vec::new() };
        let rows = d_major.plain_rows();
        let whites = line(&rows, white_row);
        assert!(whites.trim_start().starts_with(marks::MSG_KEY_IN_SCALE), "{whites}");
        let a_run = WHITE_KEYS.len() + 1;
        assert_eq!(whites.trim().split(KEY_GAP_TEXT).count(), a_run, "{whites}");
        let root_name = named(marks::MSG_ROOT_KEY_NAME, &[(fill::NAME, d.into())]);
        let names = line(&rows, NAMES_ROW);
        assert!(names.trim_start().starts_with(&root_name), "{names}");
        assert!(names.trim_end().ends_with(&root_name), "{names}");
        let black_root = SHARP_NAMES[C_SHARP].to_string();
        let c_sharp = Keyboard { root: black_root, half_steps: vec![0], chord: Vec::new() };
        let whites = line(&c_sharp.plain_rows(), white_row);
        assert!(whites.trim_start().starts_with(marks::MSG_KEY_OUT_OF_SCALE), "{whites}");
    }

    /// The gap between two keys of a row, as drawn.
    const KEY_GAP_TEXT: &str = " ";
    /// The pitch classes of the roots the walk draws from, counted up from C.
    const C_SHARP: usize = 1;
    const D: usize = 2;
}
