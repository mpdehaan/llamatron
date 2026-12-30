// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a keyboard of whole octaves from C, every key hollow but the chosen ones, each darker with its name under it:
//! three octaves for a scale, its notes chosen in the middle one, two for a chord, and one for a note; and finds the
//! key under a dot.

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::constants::units::{HALVES, PAIR};
use llamatron_model::objects::choices::note_doubling::NoteDoubling;
use llamatron_model::values::note::semitones_above_c;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;

use crate::drawn::{DotArea, Drawing, Primitive, Role, DOTS_ACROSS, DOTS_DOWN};
use crate::text::Text;
use crate::{Styles, SPACE};

const WHITE_KEYS: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
const BLACK_KEY_AFTER: [(i64, i64); 5] = [(0, 1), (2, 3), (5, 6), (7, 8), (9, 10)];
/// The octaves drawn for a chord, and those for a scale where they fit, the scale's own among them by its place from 0.
const CHORD_OCTAVES: i64 = 2;
const SCALE_OCTAVES: i64 = 3;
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

/// The keys that the notes of a chord are on, counted from the lowest C of two octaves: each note over the one before
/// it, the first raised an octave as many as its inversion says, and the notes its doubling adds.
fn chord_keys(note_names: &[String], inversion: Option<usize>, doubling: Option<&str>) -> Vec<i64> {
    let mut keys: Vec<i64> = Vec::new();
    let mut last = -1;
    for name in note_names {
        let mut key = pitch_class_of(name);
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
    let last_key = CHORD_OCTAVES * HALF_STEPS_PER_OCTAVE;
    let mut keys: Vec<i64> =
        keys.into_iter()
            .map(|key| {
                if key < last_key {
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

/// How many whole octaves fit across a width, the line at the right of the last key counted.
fn octaves_across(width: usize) -> i64 {
    (width.saturating_sub(1) / (WHITE_KEYS.len() * KEY_COLUMNS)) as i64
}

impl Keyboard {
    /// The notes of a scale, by their names from its root, chosen in the middle of three octaves; where three do not fit
    /// across a width, in the first of two, and where two do not, in the one there is.
    pub fn from_scale(note_names: &[String], width: usize) -> Keyboard {
        let fitting = octaves_across(width);
        let octave = if fitting < SCALE_OCTAVES { 0 } else { SCALE_OCTAVE };
        let chosen = note_names.iter().enumerate().map(|(place, name)| ChosenKey {
            key: octave * HALF_STEPS_PER_OCTAVE + pitch_class_of(name),
            name: name.clone(),
            is_root: place == 0,
        });
        Keyboard { octaves: fitting.clamp(1, SCALE_OCTAVES), chosen: chosen.collect() }
    }

    /// The notes of a chord, by their names from its root, chosen on two octaves as its inversion and its doubling place
    /// them.
    pub fn from_chord(
        note_names: &[String],
        inversion: Option<usize>,
        doubling: Option<&str>,
    ) -> Keyboard {
        let name_of = |key: i64| {
            let is_named = |name: &&String| pitch_class_of(name) == key % HALF_STEPS_PER_OCTAVE;
            note_names.iter().find(is_named).cloned().unwrap_or_default()
        };
        let to_chosen = |key: i64| ChosenKey { key, name: name_of(key), is_root: false };
        let keys = chord_keys(note_names, inversion, doubling);
        Keyboard { octaves: CHORD_OCTAVES, chosen: keys.into_iter().map(to_chosen).collect() }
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

    /// The roots the tests draw from: one on a white key and one on a black.
    const G: &str = "G";
    const C_SHARP: &str = "C#";
    /// A width that three octaves fit in, and the first key of the middle one of them.
    const WIDE: usize = 100;
    const MIDDLE_C: i64 = 12;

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

    /// The keyboard is whole in every width: as many octaves from C as fit, the scale's own always among them, whose
    /// notes alone are chosen.
    #[test]
    fn a_scales_keyboard_draws_the_whole_octaves_that_fit_and_chooses_the_scales_notes_in_one() {
        let widths_and_octaves = [(100, 3), (85, 3), (84, 2), (57, 2), (56, 1), (10, 1)];
        for (width, octaves) in widths_and_octaves {
            let drawing = drawn(&major_on(G, width));
            let keys = count(&drawing, Role::PianoKey) + count(&drawing, Role::ChosenPianoKey);
            assert_eq!(keys, octaves * HALF_STEPS_PER_OCTAVE as usize, "{width}");
            assert_eq!(count(&drawing, Role::ChosenPianoKey), WHITE_KEYS.len(), "{width}");
        }
        let chosen = major_on(G, WIDE).chosen;
        let is_in_middle =
            |key: &ChosenKey| (MIDDLE_C..MIDDLE_C + HALF_STEPS_PER_OCTAVE).contains(&key.key);
        assert!(chosen.iter().all(is_in_middle), "{chosen:?}");
    }

    /// The names of the scale's notes are under the keyboard in the order of the keys, the root's alone marked as the
    /// root, a white root and a black one alike.
    #[test]
    fn a_scales_notes_are_named_under_their_keys_and_its_root_once() {
        let names_of = [(G, "CDEF#GAB"), (C_SHARP, "B#C#D#E#F#G#A#")];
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
                let is_black = !WHITE_KEYS.contains(&pitch_class);
                let line = if is_black { 0 } else { foot };
                assert_eq!(keyboard.key_at(line, x), Some(pitch_class), "{line} {x}");
            }
            let past = WHITE_KEYS.len() as u32 * WHITE_KEY_DOTS;
            assert_eq!(keyboard.key_at(0, past + BLACK_KEY_DOTS), None);
        }
    }
}
