// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a keyboard that shows the notes of a scale or a chord: two octaves for a chord, and three octaves from C for a
//! scale's page, only the middle octave's notes of the scale lit and its root named once.

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::constants::units;
use llamatron_model::objects::choices::note_doubling::NoteDoubling;
use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{marks, named};

use crate::drawn::Role;
use crate::text::{cell_width, Text};
use crate::theme::style_of;
use crate::{fit_aligned, Align};

const WHITE_KEYS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const BLACK_KEY_AFTER: [(i64, i64); 5] = [(0, 1), (2, 3), (5, 6), (7, 8), (9, 10)];
const OCTAVES: usize = 2;
/// The octaves a scale's page draws where they fit, and the scale's own among them by its place from 0.
const SCALE_OCTAVES: i64 = 3;
const SCALE_OCTAVE: i64 = 1;
const KEY_WIDTH: usize = 3;
const KEY_GAP: usize = 1;
const KEY_STRIDE: usize = KEY_WIDTH + KEY_GAP;
const WHITE_ROW_INDENT: usize = 4;
const BLACK_KEY_SHIFT: usize = 2;
/// The rows one octave's keys are drawn in: the black keys (the first), the white keys and their names.
const ONE_OCTAVE_ROWS: usize = 3;
const BLACK_ROW: usize = 0;
/// The pieces a key takes in a row of keys: the key and the gap after it.
const PIECES_A_KEY: usize = 2;
/// Signed, because the result may be negative when a name is wider than its key.
const HALVES: i64 = units::HALVES as i64;

/// `chord` holds key numbers that count up from the lowest C.
pub struct Keyboard {
    pub root: String,
    pub half_steps: Vec<i64>,
    pub chord: Vec<i64>,
}

/// The keys a keyboard draws, or lights, its lowest and its highest, counted up from the lowest C.
#[derive(Clone, Copy, Debug, PartialEq)]
struct KeySpan {
    lowest: i64,
    highest: i64,
}

impl KeySpan {
    fn contains(self, key: i64) -> bool {
        (self.lowest..=self.highest).contains(&key)
    }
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
    let Some(doubling) = NoteDoubling::from_word(doubling) else {
        return keys.to_vec();
    };
    let mut by_pitch = keys.to_vec();
    by_pitch.sort_unstable();
    let moved = doubling.octaves() * HALF_STEPS_PER_OCTAVE;
    let added: Vec<i64> = doubling.doubled(&by_pitch).iter().map(|key| key + moved).collect();
    let mut all_keys: Vec<i64> = keys.iter().chain(&added).copied().collect();
    all_keys.sort_unstable();
    all_keys.dedup();
    if all_keys.first().is_some_and(|lowest| *lowest < 0) {
        all_keys = all_keys.into_iter().map(|key| key + HALF_STEPS_PER_OCTAVE).collect();
    }
    all_keys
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

    /// A key drawn lit where it is lit and of the scale, dark otherwise.
    fn key_text(&self, key: i64, lit: KeySpan) -> &'static str {
        let is_of_scale = self.pitch_classes().contains(&key.rem_euclid(HALF_STEPS_PER_OCTAVE));
        if lit.contains(key) && is_of_scale {
            marks::MSG_KEY_IN_SCALE
        } else {
            marks::MSG_KEY_OUT_OF_SCALE
        }
    }

    /// Every key of both octaves, counted from the lowest C.
    fn both_octaves() -> KeySpan {
        KeySpan { lowest: 0, highest: KEY_COUNT - 1 }
    }

    /// The scale's page's octaves, each from C, whole across a width: an octave before and one after the scale's own;
    /// where three do not fit the scale's own and the one after it, and where two do not its own alone.
    fn scale_octaves(width: usize) -> KeySpan {
        let octave_width = WHITE_KEYS.len() * KEY_STRIDE;
        let fitting = ((width + KEY_GAP).saturating_sub(WHITE_ROW_INDENT) / octave_width) as i64;
        let first = if fitting < SCALE_OCTAVES { SCALE_OCTAVE } else { 0 };
        let count = fitting.clamp(1, SCALE_OCTAVES);
        let lowest = first * HALF_STEPS_PER_OCTAVE;
        KeySpan { lowest, highest: lowest + count * HALF_STEPS_PER_OCTAVE - 1 }
    }

    /// The scale's own octave, the middle of the three, whose keys alone are lit and whose root alone is named so.
    fn scale_octave() -> KeySpan {
        let lowest = SCALE_OCTAVE * HALF_STEPS_PER_OCTAVE;
        KeySpan { lowest, highest: lowest + HALF_STEPS_PER_OCTAVE - 1 }
    }

    /// The white keys of a span, each with its column.
    fn white_keys(span: KeySpan) -> Vec<(i64, usize)> {
        let white = (span.lowest..=span.highest)
            .filter(|key| WHITE_KEYS.contains(&key.rem_euclid(HALF_STEPS_PER_OCTAVE)));
        let columns = (0..).map(|position| WHITE_ROW_INDENT + position * KEY_STRIDE);
        white.zip(columns).collect()
    }

    /// The black key after a white key, where one stands there.
    fn black_key_after(white: i64) -> Option<i64> {
        let pitch_class = white.rem_euclid(HALF_STEPS_PER_OCTAVE);
        black_after(pitch_class).map(|black| white - pitch_class + black)
    }

    fn black_row(&self, span: KeySpan, lit: KeySpan) -> String {
        let mut line = " ".repeat(WHITE_ROW_INDENT + BLACK_KEY_SHIFT);
        for (white, _) in Keyboard::white_keys(span) {
            match Keyboard::black_key_after(white).filter(|black| span.contains(*black)) {
                Some(black) => line.push_str(self.key_text(black, lit)),
                None => line.push_str(&" ".repeat(KEY_WIDTH)),
            }
            line.push_str(&" ".repeat(KEY_GAP));
        }
        line.trim_end().to_string()
    }

    fn white_row(&self, span: KeySpan, lit: KeySpan) -> String {
        let mut line = " ".repeat(WHITE_ROW_INDENT);
        for (white, _) in Keyboard::white_keys(span) {
            line.push_str(self.key_text(white, lit));
            line.push_str(&" ".repeat(KEY_GAP));
        }
        line.trim_end().to_string()
    }

    /// Whether a key is the root where the root is named so: of the root's pitch class, within the keys lit.
    fn is_named_root(&self, key: i64, lit: KeySpan) -> bool {
        lit.contains(key) && key.rem_euclid(HALF_STEPS_PER_OCTAVE) == self.root_pitch_class()
    }

    /// Each white key's name under it, the root's marked within the keys lit; a black root's name between the two white
    /// keys beside it, which then show none.
    fn names_row(&self, span: KeySpan, lit: KeySpan) -> String {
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
        let is_black_root = |white: i64| {
            Keyboard::black_key_after(white).is_some_and(|black| self.is_named_root(black, lit))
        };
        for (position, (white, column)) in keys.iter().enumerate() {
            let note_name = SHARP_NAMES[white.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize];
            let mut name = if self.is_named_root(*white, lit) {
                named(marks::MSG_ROOT_KEY_NAME, &[(fill::NAME, note_name.into())])
            } else {
                centered(note_name, KEY_WIDTH)
            };
            if is_black_root(*white) || (position > 0 && is_black_root(keys[position - 1].0)) {
                name = String::new();
            }
            write_text(&mut characters, *column, &name);
        }
        for (white, column) in &keys {
            if is_black_root(*white) {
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

    /// The scale's octaves across a width, as a scale's page draws them, without the kinds' styles: only the scale's own
    /// octave's keys of the scale lit, and its root alone named as the root.
    pub fn plain_rows(&self, width: usize) -> Vec<KeyRow> {
        let (span, lit) = (Keyboard::scale_octaves(width), Keyboard::scale_octave());
        [self.black_row(span, lit), self.white_row(span, lit), self.names_row(span, lit)]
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
        let both = Keyboard::both_octaves();
        vec![black, white, vec![(self.names_row(both, both), None)]]
    }
}

/// One octave of keys from C, as the Keyswitch Map's note picker draws it: only the key of a pitch class lit, and named
/// under it.
pub fn one_octave_rows(pitch_class: i64) -> Vec<KeyRow> {
    let pitch_class = pitch_class.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let keyboard = Keyboard {
        root: SHARP_NAMES[pitch_class as usize].to_string(),
        half_steps: Vec::new(),
        chord: vec![pitch_class],
    };
    // The rows from the last: the keys' names, the white keys, the black keys.
    let mut rows = keyboard.rows();
    let names = rows.pop().unwrap_or_default();
    let white = rows.pop().unwrap_or_default();
    let black = rows.pop().unwrap_or_default();
    let pieces = 1 + WHITE_KEYS.len() * PIECES_A_KEY;
    let width = WHITE_ROW_INDENT + WHITE_KEYS.len() * KEY_STRIDE;
    let names: String = names.into_iter().map(|(text, _)| text).collect();
    let names: String = names.chars().take(width).collect();
    vec![
        black.into_iter().take(pieces).collect(),
        white.into_iter().take(pieces).collect(),
        vec![(names.trim_end().to_string(), None)],
    ]
}

/// The pitch class of the key under a character of one octave's rows (`one_octave_rows`), by its row from 0 and its
/// column: a black key on the first row, a white key on the white keys' row or on its name under it; none elsewhere.
pub fn one_octave_key_at(row: usize, column: usize) -> Option<i64> {
    let indent =
        if row == BLACK_ROW { WHITE_ROW_INDENT + BLACK_KEY_SHIFT } else { WHITE_ROW_INDENT };
    let along = column.checked_sub(indent)?;
    if along % KEY_STRIDE >= KEY_WIDTH || row >= ONE_OCTAVE_ROWS {
        return None;
    }
    let white = *WHITE_KEYS.get(along / KEY_STRIDE)?;
    if row == BLACK_ROW {
        black_after(white)
    } else {
        Some(white)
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

fn key_role(kind: Option<KeyKind>) -> Role {
    match kind {
        Some(KeyKind::Chord) => Role::ChordKey,
        Some(KeyKind::Scale) => Role::ScaleKey,
        Some(KeyKind::Outside) => Role::OutsideKey,
        None => Role::Plain,
    }
}

#[cfg(test)]
mod tests {
    use llamatron_music_theory::constants::units::{MAJOR_THIRD, PERFECT_FIFTH};

    use super::*;
    use crate::style::Style;

    /// The row of the keyboard's drawing that names the keys.
    const NAMES_ROW: usize = 2;

    fn c_major_with_triad() -> Keyboard {
        let major_steps = WHITE_KEYS.to_vec();
        let triad = vec![0, MAJOR_THIRD, PERFECT_FIFTH];
        Keyboard { root: SHARP_NAMES[0].to_string(), half_steps: major_steps, chord: triad }
    }

    #[test]
    fn a_keyboard_is_three_lines() {
        let keyboard = c_major_with_triad();
        let lines = 3;
        for rows in [keyboard.plain_rows(WIDE), keyboard.rows()] {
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
        let role = |role: Role| Style::parse(style_of(role));
        let by_kind = styles(keyboard.rows());
        assert!(by_kind.contains(&role(Role::ChordKey)));
        assert!(by_kind.contains(&role(Role::ScaleKey)));
        let plain = styles(keyboard.plain_rows(WIDE));
        assert!(plain.iter().all(|style| *style == role(Role::Plain)));
    }

    /// The drawn line of a row of plain keys.
    fn line(rows: &[KeyRow], row: usize) -> String {
        rows[row].iter().map(|(text, _)| text.as_str()).collect()
    }

    /// A major scale's keyboard on a root, by its place among the sharp names.
    fn major_on(root: usize) -> Keyboard {
        let major = WHITE_KEYS.to_vec();
        Keyboard { root: SHARP_NAMES[root].to_string(), half_steps: major, chord: Vec::new() }
    }

    /// The keys of a row of plain keys, left to right, black rows' gaps where no black key stands left out.
    fn keys(rows: &[KeyRow], row: usize) -> Vec<String> {
        line(rows, row).split_whitespace().map(str::to_string).collect()
    }

    /// A scale's page draws three octaves, each from C: an octave before and one after the scale's own.
    #[test]
    fn a_scales_keyboard_is_three_octaves_each_from_c() {
        let rows = major_on(G).plain_rows(WIDE);
        let whites = keys(&rows, WHITE_ROW);
        assert_eq!(whites.len(), WHITE_KEYS.len() * SCALE_OCTAVES as usize, "{whites:?}");
        let names = keys(&rows, NAMES_ROW);
        let c = SHARP_NAMES[C];
        let octave_starts: Vec<&String> = names.iter().step_by(WHITE_KEYS.len()).collect();
        assert!(octave_starts.iter().all(|name| name.as_str() == c), "{names:?}");
    }

    /// Only the middle octave's keys of the scale are lit: G major's seven, its F sharp among them, and none in the
    /// octaves around it.
    #[test]
    fn only_the_scales_own_octave_is_lit() {
        let octave = WHITE_KEYS.len();
        for root in [C, G] {
            let rows = major_on(root).plain_rows(WIDE);
            let whites = keys(&rows, WHITE_ROW);
            let lit =
                |keys: &[String]| keys.iter().filter(|key| *key == marks::MSG_KEY_IN_SCALE).count();
            assert_eq!(lit(&whites[..octave]), 0, "{whites:?}");
            assert_eq!(lit(&whites[octave * 2..]), 0, "{whites:?}");
            let blacks = keys(&rows, BLACK_ROW);
            let shown = lit(&whites) + lit(&blacks);
            assert_eq!(shown, WHITE_KEYS.len(), "{root}: {whites:?} {blacks:?}");
        }
        let blacks_of_g = keys(&major_on(G).plain_rows(WIDE), BLACK_ROW);
        let black_lit = blacks_of_g.iter().position(|key| key == marks::MSG_KEY_IN_SCALE);
        let f_sharp_of_the_middle_octave = BLACK_KEYS + F_SHARP_AMONG_BLACK_KEYS;
        assert_eq!(black_lit, Some(f_sharp_of_the_middle_octave), "{blacks_of_g:?}");
    }

    /// The root is named as the root once, in the middle octave, a white root and a black one alike.
    #[test]
    fn the_root_is_named_once() {
        for root in [G, C_SHARP] {
            let rows = major_on(root).plain_rows(WIDE);
            let names = line(&rows, NAMES_ROW);
            let root_name =
                named(marks::MSG_ROOT_KEY_NAME, &[(fill::NAME, SHARP_NAMES[root].into())]);
            assert_eq!(names.matches(&root_name).count(), 1, "{names}");
        }
    }

    /// A width three octaves fit in.
    const WIDE: usize = 100;

    /// The keyboard is whole in every width: as many octaves as fit, the scale's own, with its root, always among them.
    #[test]
    fn a_scales_keyboard_draws_the_whole_octaves_that_fit() {
        let octave = WHITE_KEYS.len();
        let widths_and_octaves = [(100, 3), (87, 3), (86, 2), (65, 2), (59, 2), (58, 1)];
        for (width, octaves) in widths_and_octaves {
            let rows = major_on(G).plain_rows(width);
            assert_eq!(keys(&rows, WHITE_ROW).len(), octave * octaves, "{width}");
            let widest = (0..rows.len()).map(|row| line(&rows, row).chars().count()).max();
            assert!(widest <= Some(width), "{widest:?} in {width}");
            let lit = keys(&rows, WHITE_ROW).iter().any(|key| key == marks::MSG_KEY_IN_SCALE);
            assert!(lit, "the scale's own octave in {width}");
        }
    }

    /// The row of a keyboard's white keys, under its black keys' (`BLACK_ROW`).
    const WHITE_ROW: usize = 1;

    /// The row, first column and width of the lit key among one row's pieces, if that row holds it.
    fn lit_key_place(
        row: usize,
        pieces: &[(String, Option<KeyKind>)],
    ) -> Option<(usize, usize, usize)> {
        let mut column = 0;
        for (text, kind) in pieces {
            if *kind == Some(KeyKind::Chord) {
                return Some((row, column, cell_width(text)));
            }
            column += cell_width(text);
        }
        None
    }

    /// A click on any character of the lit key of one octave's keys finds that key, for every pitch class, black or
    /// white; a click on a gap between keys finds none.
    #[test]
    fn the_key_under_a_character_of_one_octave_is_the_key_drawn_there() {
        for pitch_class in 0..HALF_STEPS_PER_OCTAVE {
            let rows = one_octave_rows(pitch_class);
            let lit = rows.iter().enumerate().find_map(|(row, pieces)| lit_key_place(row, pieces));
            let (row, first, width) = lit.expect("the pitch class's key is lit");
            for column in first..first + width {
                assert_eq!(one_octave_key_at(row, column), Some(pitch_class), "{row} {column}");
            }
            let gap = first + width;
            assert_eq!(one_octave_key_at(row, gap), None);
        }
    }
    /// The black keys of an octave, and F sharp's place among them from 0.
    const BLACK_KEYS: usize = 5;
    const F_SHARP_AMONG_BLACK_KEYS: usize = 2;
    /// The pitch classes of the roots the tests draw from, counted up from C.
    const C: usize = 0;
    const C_SHARP: usize = 1;
    const G: usize = 7;
}
