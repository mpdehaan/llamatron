// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a keyboard of whole octaves from C, every key hollow but the chosen ones, each darker with its name under it:
//! three octaves for a scale, its notes chosen up from the root in the middle one, two for a chord, and one for a note;
//! and finds the key under a dot.

use llamatron_math::constants::units::{HALVES, PAIR};
use llamatron_model::addresses::chord_ref::ChordNote;
use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;

use crate::drawn::{DotArea, Drawing, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::text::Text;
use crate::{Styles, SPACE};

const WHITE_KEYS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const BLACK_KEY_AFTER: [(i64, i64); 5] = [(0, 1), (2, 3), (5, 6), (7, 8), (9, 10)];
/// The octaves drawn for a chord, those for a scale where they fit and the fewest for one, and the place from 0 of the
/// middle octave of a scale's three, where its root is.
const CHORD_OCTAVES: i64 = 2;
const SCALE_OCTAVES: i64 = 3;
const LEAST_SCALE_OCTAVES: i64 = 2;
const SCALE_OCTAVE: i64 = 1;
/// The characters across a white key, the lines down it and those down a black one, and the dots across a black one.
const KEY_COLUMNS: usize = 4;
const KEY_LINES: usize = 5;
const BLACK_KEY_LINES: usize = 3;
const BLACK_KEY_DOTS: u32 = 10;
/// The characters across the name of a key, two names to a white key: its own and that of the black key after it.
const NAME_COLUMNS: usize = KEY_COLUMNS / PAIR;
const WHITE_KEY_DOTS: u32 = KEY_COLUMNS as u32 * DOTS_ACROSS;

/// A key drawn darker than the others: its number from the lowest C drawn, its name, and whether it is the root of the
/// scale drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ChosenKey {
    key: i64,
    name: String,
    is_root: bool,
}

/// A keyboard of a number of octaves, with the keys chosen on it.
pub struct Keyboard {
    octaves: i64,
    chosen: Vec<ChosenKey>,
}

/// A key as it is drawn: its number from the lowest C drawn and its area from the keyboard's top left.
struct DrawnKey {
    key: i64,
    area: DotArea,
}

/// The pitch class of a note by its name.
fn pitch_class_of(name: &str) -> i64 {
    semitones_above_c(name).unwrap_or(0).rem_euclid(HALF_STEPS_PER_OCTAVE)
}

pub(crate) fn is_black_key(pitch: i64) -> bool {
    !WHITE_KEYS.contains(&pitch.rem_euclid(HALF_STEPS_PER_OCTAVE))
}

/// How many whole octaves fit across a width, the line at the right of the last key counted.
fn octaves_across(width: usize) -> i64 {
    (width.saturating_sub(1) / (WHITE_KEYS.len() * KEY_COLUMNS)) as i64
}

impl Keyboard {
    /// The notes of a scale, by their names from its root, chosen from the root up: the root is in the middle of three
    /// octaves, or in the first of two where three do not fit across a width.
    pub fn from_scale(note_names: &[String], width: usize) -> Keyboard {
        // Never one octave: the notes above a root other than C reach into the next.
        let octaves = octaves_across(width).clamp(LEAST_SCALE_OCTAVES, SCALE_OCTAVES);
        let root_octave = if octaves == SCALE_OCTAVES { SCALE_OCTAVE } else { 0 };
        let root = note_names.first().map_or(0, |name| pitch_class_of(name));
        let chosen = note_names.iter().enumerate().map(|(place, name)| {
            let above_root = (pitch_class_of(name) - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
            ChosenKey {
                key: root_octave * HALF_STEPS_PER_OCTAVE + root + above_root,
                name: name.clone(),
                is_root: place == 0,
            }
        });
        Keyboard { octaves, chosen: chosen.collect() }
    }

    /// The notes that a chord sounds, chosen on two octaves from the C under the lowest of them, those over the second
    /// octave in it.
    pub fn from_chord(notes: &[ChordNote]) -> Keyboard {
        let lowest = notes.iter().map(|note| note.key).min().unwrap_or(0);
        let first_c = lowest - lowest.rem_euclid(HALF_STEPS_PER_OCTAVE);
        let last_octave = (CHORD_OCTAVES - 1) * HALF_STEPS_PER_OCTAVE;
        let to_chosen = |note: &ChordNote| {
            let key = note.key - first_c;
            let in_octave = key.rem_euclid(HALF_STEPS_PER_OCTAVE);
            let key = key.min(last_octave + in_octave);
            ChosenKey { key, name: note.name.clone(), is_root: false }
        };
        Keyboard { octaves: CHORD_OCTAVES, chosen: notes.iter().map(to_chosen).collect() }
    }

    /// A note, by its pitch class, chosen on one octave.
    pub fn from_note(pitch_class: i64) -> Keyboard {
        let key = pitch_class.rem_euclid(HALF_STEPS_PER_OCTAVE);
        let name = SHARP_NAMES[key as usize].to_string();
        Keyboard { octaves: 1, chosen: vec![ChosenKey { key, name, is_root: false }] }
    }

    /// The white keys drawn, from the left.
    fn white_keys(&self) -> Vec<i64> {
        let octaves = (0..self.octaves).map(|octave| octave * HALF_STEPS_PER_OCTAVE);
        octaves.flat_map(|first| WHITE_KEYS.iter().map(move |key| first + key)).collect()
    }

    /// The black key after a white key; none where none is.
    fn black_key_after(white: i64) -> Option<i64> {
        let pitch_class = white.rem_euclid(HALF_STEPS_PER_OCTAVE);
        lookup(&BLACK_KEY_AFTER, &pitch_class).map(|black| white - pitch_class + black)
    }

    /// Every key with its area, the white ones first, so that the black ones are over them.
    fn drawn_keys(&self) -> Vec<DrawnKey> {
        let left = |place: usize| place as u32 * WHITE_KEY_DOTS;
        let area = |left: u32, width: u32, lines: usize| DotArea {
            left,
            top: 0,
            width,
            height: lines as u32 * DOTS_DOWN,
        };
        let whites = self.white_keys();
        let white = whites.iter().enumerate().map(|(place, key)| DrawnKey {
            key: *key,
            area: area(left(place), WHITE_KEY_DOTS, KEY_LINES),
        });
        let black = whites.iter().enumerate().filter_map(|(place, white)| {
            let middle = left(place + 1) - BLACK_KEY_DOTS / HALVES as u32;
            Some(DrawnKey {
                key: Keyboard::black_key_after(*white)?,
                area: area(middle, BLACK_KEY_DOTS, BLACK_KEY_LINES),
            })
        });
        white.chain(black).collect()
    }

    /// The key as it is chosen; none where it is not.
    fn chosen(&self, key: i64) -> Option<&ChosenKey> {
        self.chosen.iter().find(|chosen| chosen.key == key)
    }

    /// Append the name of a key to the line of the names, blank where the key is not chosen, a root's in its own style.
    fn append_name(&self, line: &mut Text, key: Option<i64>) {
        let Some(ChosenKey { name, is_root, .. }) = key.and_then(|key| self.chosen(key)) else {
            line.append(&SPACE.repeat(NAME_COLUMNS), Styles::PLAIN);
            return;
        };
        let style = if *is_root { Styles::ROOT_NAME } else { Styles::PLAIN };
        line.append_cell(name, NAME_COLUMNS, style);
    }

    /// The keyboard's lines of text: those its keys are drawn over, blank, and that of the names of the chosen keys, each
    /// under the middle of its key.
    pub fn lines(&self) -> Vec<Text> {
        let mut names = Text::plain(SPACE);
        for white in self.white_keys() {
            self.append_name(&mut names, Some(white));
            self.append_name(&mut names, Keyboard::black_key_after(white));
        }
        let mut lines = vec![Text::default(); KEY_LINES];
        lines.push(names);
        lines
    }

    /// The keys drawn as boxes over the keyboard's lines, which a drawing contains from a line and a column.
    pub fn add_shapes(&self, drawing: &mut Drawing, (line, column): (usize, usize)) {
        let (top, left) = (line as u32 * DOTS_DOWN, column as u32 * DOTS_ACROSS);
        let boxes = self.drawn_keys().into_iter().map(|DrawnKey { key, area }| Primitive::Box {
            area: DotArea { left: area.left + left, top: area.top + top, ..area },
            role: if self.chosen(key).is_some() { Role::ChosenPianoKey } else { Role::PianoKey },
        });
        drawing.primitives.extend(boxes);
    }

    /// The key drawn at a line of the keyboard and a dot across it, counted from the lowest C; none beside the keys.
    pub fn key_at(&self, line: usize, x: u32) -> Option<i64> {
        let y = line as u32 * DOTS_DOWN;
        let is_under = |DrawnKey { area, .. }: &DrawnKey| {
            (area.left..area.left + area.width).contains(&x)
                && (area.top..area.top + area.height).contains(&y)
        };
        self.drawn_keys().into_iter().rev().find(is_under).map(|found| found.key)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::fundamentals::chord_text::ChordScale;
    use llamatron_music_theory::constants::scales::ScaleTypeWords;

    use super::*;

    /// The roots the tests draw from.
    const C: &str = "C";
    const G: &str = "G";
    const B: &str = "B";
    const C_SHARP: &str = "C#";
    /// A width that three octaves fit in.
    const WIDE: usize = 100;

    fn major_on(root: &str, width: usize) -> Keyboard {
        let scale = ChordScale::new(root, ScaleTypeWords::MAJOR).expect("the scale is known");
        Keyboard::from_scale(&scale.note_names(), width)
    }

    fn drawn(keyboard: &Keyboard) -> Drawing {
        let mut drawing = Drawing::from_lines(&keyboard.lines());
        keyboard.add_shapes(&mut drawing, (0, 0));
        drawing
    }

    /// How many boxes of a role a drawing has.
    fn count(drawing: &Drawing, role: Role) -> usize {
        drawing.boxes_of(role).len()
    }

    /// The keyboard shows three whole octaves, or two in a narrower width. The scale's notes go up from its root, which is
    /// in the middle octave of three and in the first of two, into the next octave where the root is not C.
    #[test]
    fn a_scales_keyboard_chooses_its_notes_up_from_the_root() {
        let rows = [
            (C, 100, 3, [12, 14, 16, 17, 19, 21, 23]),
            (G, 85, 3, [19, 21, 23, 24, 26, 28, 30]),
            (B, 85, 3, [23, 25, 27, 28, 30, 32, 34]),
            (G, 84, 2, [7, 9, 11, 12, 14, 16, 18]),
            (B, 57, 2, [11, 13, 15, 16, 18, 20, 22]),
            (B, 10, 2, [11, 13, 15, 16, 18, 20, 22]),
        ];
        for (root, width, octaves, chosen) in rows {
            let keyboard = major_on(root, width);
            let keys: Vec<i64> = keyboard.chosen.iter().map(|chosen| chosen.key).collect();
            assert_eq!(keys, chosen, "{root} {width}");
            let drawing = drawn(&keyboard);
            let shown = count(&drawing, Role::PianoKey) + count(&drawing, Role::ChosenPianoKey);
            assert_eq!(shown, octaves * HALF_STEPS_PER_OCTAVE as usize, "{root} {width}");
            assert_eq!(count(&drawing, Role::ChosenPianoKey), chosen.len(), "{root} {width}");
        }
    }

    /// The names of the scale's notes are under the keyboard from the root up, the root's alone marked as the root, a
    /// white root and a black one alike.
    #[test]
    fn a_scales_notes_are_named_under_their_keys_and_its_root_once() {
        let names_of = [(G, "GABCDEF#"), (C_SHARP, "C#D#E#F#G#A#B#")];
        for (root, names) in names_of {
            let drawing = drawn(&major_on(root, WIDE));
            let line = &drawing.lines[KEY_LINES];
            assert_eq!(line.split_whitespace().collect::<String>(), names);
            let roots: Vec<_> = drawing.runs_of(Role::RootName).collect();
            assert_eq!(roots.len(), 1, "{line}");
            let at = roots[0].column as usize;
            let name: String = line.chars().skip(at).take(NAME_COLUMNS).collect();
            assert_eq!(name.trim(), root);
        }
    }

    /// The key under each dot is the key drawn there, for every pitch class: the black ones over the white ones, and
    /// none past the last.
    #[test]
    fn the_key_under_a_dot_is_the_key_drawn_there() {
        for pitch_class in 0..HALF_STEPS_PER_OCTAVE {
            let keyboard = Keyboard::from_note(pitch_class);
            let drawing = drawn(&keyboard);
            let area = drawing.boxes_of(Role::ChosenPianoKey)[0];
            let foot = ((area.top + area.height) / DOTS_DOWN - 1) as usize;
            for x in [area.left, area.left + area.width - 1] {
                let line = if is_black_key(pitch_class) { 0 } else { foot };
                assert_eq!(keyboard.key_at(line, x), Some(pitch_class), "{line} {x}");
            }
            let past = WHITE_KEYS.len() as u32 * WHITE_KEY_DOTS;
            assert_eq!(keyboard.key_at(0, past + BLACK_KEY_DOTS), None);
        }
    }
}
