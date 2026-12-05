// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading a score written in the Humdrum **kern format into its notes, its key signatures and its meter: each staff a
//! column of the file, the lowest staff leftmost, its notes' times in whole notes from the start, as written, with no
//! repeat played.

use llamatron_math::Rational;

/// The marks the format begins its lines and tokens with.
const COMMENT: char = '!';
const INTERPRETATION: char = '*';
const BAR: char = '=';
const NULL_TOKEN: &str = ".";
const COLUMN_BREAK: char = '\t';
const CHORD_BREAK: char = ' ';
/// The start of the line that names each column's kind.
const COLUMN_KINDS: &str = "**";
/// A column of notes, and the interpretations that split a column in two, join columns, and end one.
const KERN_COLUMN: &str = "**kern";
const SPLIT: &str = "*^";
const JOIN: &str = "*v";
const KEY_SIGNATURE_START: &str = "*k[";
const METER_START: &str = "*M";
const METER_BREAK: char = '/';
/// What a note token holds besides its pitch: a rest, a grace note with no time of its own, the start, the middle and
/// the end of a tie, a dot that lengthens the note by half again, and a sharp, a flat and a natural.
const REST: char = 'r';
const GRACE: char = 'q';
const TIE_START: char = '[';
const TIE_MIDDLE: char = '_';
const TIE_END: char = ']';
const DOT: char = '.';
/// Each dot adds half of what the note or the dot before it adds.
const DOT_HALVES: i128 = 2;
const SHARP: char = '#';
const FLAT: char = '-';
/// The MIDI number of the format's lone lowercase c, middle C, and of its lone capital C, an octave under it.
const MIDDLE_C: i64 = 60;
const CAPITAL_C: i64 = 48;
const HALF_STEPS_AN_OCTAVE: i64 = 12;
/// Each letter's half steps above C, in the order of the letters from a.
const LETTER_STEPS: [(char, i64); 7] = [
    ('c', 0),
    ('d', 2),
    ('e', 4),
    ('f', 5),
    ('g', 7),
    ('a', 9),
    ('b', 11),
];
/// The format writes a breve, two whole notes, as a duration of 0.
const BREVE_WHOLES: i128 = 2;
/// A score with no meter, or one written without its parts such as `*MX`, reads as quarter-note beats in bars of 4/4.
const QUARTER: i128 = 4;

/// A note of the score: when it starts and ends, in whole notes, its MIDI number, and its staff, 0 the lowest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScoreNote {
    pub(crate) start: Rational,
    pub(crate) end: Rational,
    pub(crate) pitch: i64,
    pub(crate) staff: usize,
}

/// A key signature from a time on: its sharps, a flat counting as minus one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeySignature {
    pub(crate) at: Rational,
    pub(crate) sharps: i64,
}

/// A score read: its notes, its key signatures in order, the beat its first meter counts and the length of its bar, the
/// time of its first bar line, after any pickup, from which its beats are counted, its length, and how many staves it
/// has.
#[derive(Clone, Debug, Default)]
pub(crate) struct Score {
    pub(crate) notes: Vec<ScoreNote>,
    pub(crate) signatures: Vec<KeySignature>,
    pub(crate) beat: Rational,
    pub(crate) bar: Rational,
    pub(crate) downbeat: Rational,
    pub(crate) length: Rational,
    pub(crate) staves: usize,
}

impl Score {
    /// The time of the beat at or before a time, counting beats from the first bar line.
    pub(crate) fn beat_at_or_before(&self, time: Rational) -> Rational {
        let beats = ((time - self.downbeat) / self.beat).floor();
        self.downbeat + self.beat * Rational::whole(beats)
    }
}

impl Score {
    /// The notes of the highest staff, where a piano score's melody is.
    pub(crate) fn top_staff_notes(&self) -> Vec<&ScoreNote> {
        let top = self.staves.saturating_sub(1);
        self.notes.iter().filter(|note| note.staff == top).collect()
    }
}

/// One column of the file as it is read: whether it holds notes, its staff, when its next note starts, and the notes
/// it has tied that a later token may lengthen.
#[derive(Clone, Debug)]
struct Column {
    holds_notes: bool,
    staff: usize,
    next: Rational,
    open_ties: Vec<usize>,
}

/// The reading of a score as it goes, line by line.
#[derive(Default)]
struct Reader {
    score: Score,
    columns: Vec<Column>,
    now: Rational,
    passed_a_bar: bool,
}

/// Read a score from the text of a **kern file.
pub(crate) fn read_score(text: &str) -> Score {
    let mut reader = Reader::default();
    for line in text.lines() {
        reader.read_line(line);
    }
    reader.score.length = reader.now;
    if reader.score.beat == Rational::ZERO {
        reader.score.beat = Rational::new(1, QUARTER);
        reader.score.bar = Rational::ONE;
    }
    reader.score
}

impl Reader {
    fn read_line(&mut self, line: &str) {
        if line.starts_with(BAR) && !self.passed_a_bar {
            self.score.downbeat = self.now;
            self.passed_a_bar = true;
        }
        if line.is_empty() || line.starts_with(COMMENT) || line.starts_with(BAR) {
            return;
        }
        let tokens: Vec<&str> = line.split(COLUMN_BREAK).collect();
        if line.starts_with(COLUMN_KINDS) {
            self.start_columns(&tokens);
        } else if line.starts_with(INTERPRETATION) {
            self.read_interpretations(&tokens);
        } else {
            self.read_notes(&tokens);
        }
    }

    /// The first line, which names each column's kind; each column of notes a staff, from the lowest.
    fn start_columns(&mut self, tokens: &[&str]) {
        let mut staff = 0;
        for token in tokens {
            let holds_notes = *token == KERN_COLUMN;
            self.columns.push(Column {
                holds_notes,
                staff,
                next: Rational::ZERO,
                open_ties: Vec::new(),
            });
            if holds_notes {
                staff += 1;
            }
        }
        self.score.staves = staff;
    }

    fn read_interpretations(&mut self, tokens: &[&str]) {
        if let Some(sharps) = tokens.iter().find_map(|token| signature_sharps(token)) {
            self.note_signature(sharps);
        }
        let meter = tokens.iter().find_map(|token| meter_of(token));
        if let Some(meter) = meter.filter(|_| self.score.beat == Rational::ZERO) {
            self.score.beat = meter.beat;
            self.score.bar = meter.bar;
        }
        self.split_and_join(tokens);
    }

    fn note_signature(&mut self, sharps: i64) {
        let same = self
            .score
            .signatures
            .last()
            .is_some_and(|last| last.sharps == sharps);
        if !same {
            self.score.signatures.push(KeySignature {
                at: self.now,
                sharps,
            });
        }
    }

    /// The columns as the line leaves them: one split into two where it says so, and those side by side that say so
    /// joined into one.
    fn split_and_join(&mut self, tokens: &[&str]) {
        let mut columns = Vec::new();
        let mut joining = false;
        for (column, token) in self.columns.iter().zip(tokens) {
            if *token == JOIN && joining {
                continue;
            }
            joining = *token == JOIN;
            columns.push(column.clone());
            if *token == SPLIT {
                columns.push(column.clone());
            }
        }
        self.columns = columns;
    }

    /// A line of notes: each column's token starts its notes now, and the time moves on to the next note anywhere.
    fn read_notes(&mut self, tokens: &[&str]) {
        for (place, token) in tokens.iter().enumerate() {
            if *token == NULL_TOKEN
                || !self
                    .columns
                    .get(place)
                    .is_some_and(|column| column.holds_notes)
            {
                continue;
            }
            self.read_token(place, token);
        }
        let next = self
            .columns
            .iter()
            .filter(|column| column.next > self.now)
            .map(|column| column.next)
            .min();
        if let Some(next) = next {
            self.now = next;
        }
    }

    /// One column's token: a note, a rest or a chord of notes, each part with its own length or the first part's.
    fn read_token(&mut self, place: usize, token: &str) {
        let mut length = None;
        for part in token.split(CHORD_BREAK) {
            let Some(part_length) = duration_of(part).or(length) else {
                continue;
            };
            length = Some(part_length);
            self.columns[place].next = self.now + part_length;
            self.read_part(place, part, part_length);
        }
    }

    fn read_part(&mut self, place: usize, part: &str, length: Rational) {
        if part.contains(REST) || part.contains(GRACE) {
            return;
        }
        let Some(pitch) = pitch_of(part) else {
            return;
        };
        let sounded = ScoreNote {
            start: self.now,
            end: self.now + length,
            pitch,
            staff: self.columns[place].staff,
        };
        if part.contains(TIE_MIDDLE) || part.contains(TIE_END) {
            let tie = if part.contains(TIE_END) {
                Tie::Ends
            } else {
                Tie::GoesOn
            };
            self.lengthen_tie(place, &sounded, tie);
            return;
        }
        self.score.notes.push(sounded);
        if part.contains(TIE_START) {
            let index = self.score.notes.len() - 1;
            self.columns[place].open_ties.push(index);
        }
    }

    /// Lengthen the note this column tied at a tied part's pitch to the part's end, and let it go where the tie ends.
    fn lengthen_tie(&mut self, place: usize, part: &ScoreNote, tie: Tie) {
        let notes = &mut self.score.notes;
        let open = &mut self.columns[place].open_ties;
        let Some(slot) = open
            .iter()
            .position(|index| notes[*index].pitch == part.pitch)
        else {
            return;
        };
        notes[open[slot]].end = part.end;
        if tie == Tie::Ends {
            open.remove(slot);
        }
    }
}

/// Whether a tied note's tie goes on past this part or ends with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tie {
    GoesOn,
    Ends,
}

/// The sharps a key signature token holds, a flat counting as minus one, or None for any other token.
fn signature_sharps(token: &str) -> Option<i64> {
    let inside = token.strip_prefix(KEY_SIGNATURE_START)?;
    let sharps = inside.matches(SHARP).count() as i64;
    let flats = inside.matches(FLAT).count() as i64;
    Some(sharps - flats)
}

/// The beat a meter token counts, its lower number's note, such as a quarter for 2/4, or None for any other token.
fn meter_of(token: &str) -> Option<Meter> {
    let meter = token.strip_prefix(METER_START)?;
    let (upper, lower) = meter.split_once(METER_BREAK)?;
    let upper: i128 = upper.parse().ok()?;
    let lower: i128 = lower.parse().ok()?;
    (lower > 0).then(|| {
        let beat = Rational::new(1, lower);
        Meter {
            beat,
            bar: beat * Rational::whole(upper),
        }
    })
}

/// A meter: the note its beat is, and the length of its bar, both in whole notes.
struct Meter {
    beat: Rational,
    bar: Rational,
}

/// A note token's length in whole notes, its number's note lengthened by each dot, or None for a token with no number.
fn duration_of(part: &str) -> Option<Rational> {
    let digits: String = part
        .chars()
        .skip_while(|mark| !mark.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    let number: i128 = digits.parse().ok()?;
    let plain = if number == 0 {
        Rational::whole(BREVE_WHOLES)
    } else {
        Rational::new(1, number)
    };
    let after = part.split(digits.as_str()).nth(1).unwrap_or_default();
    let dots = after.chars().take_while(|mark| *mark == DOT).count();
    let mut length = plain;
    let mut added = plain;
    for _ in 0..dots {
        added = added / Rational::whole(DOT_HALVES);
        length = length + added;
    }
    Some(length)
}

/// A note token's MIDI number: its letter, an octave up for each lowercase letter past the first and down for each
/// capital past the first, moved by its sharps and flats; or None for a token with no letter.
fn pitch_of(part: &str) -> Option<i64> {
    let letters: String = part
        .chars()
        .filter(|mark| mark.is_ascii_alphabetic())
        .filter(|mark| is_pitch_letter(*mark))
        .collect();
    let first = letters.chars().next()?;
    let repeats = letters.chars().take_while(|mark| *mark == first).count() as i64 - 1;
    let lower = first.to_ascii_lowercase();
    let steps = LETTER_STEPS
        .iter()
        .find(|(letter, _)| *letter == lower)
        .map(|(_, steps)| *steps)?;
    let octave = if first.is_ascii_lowercase() {
        MIDDLE_C + repeats * HALF_STEPS_AN_OCTAVE
    } else {
        CAPITAL_C - repeats * HALF_STEPS_AN_OCTAVE
    };
    let sharps = part.matches(SHARP).count() as i64;
    let flats = part.matches(FLAT).count() as i64;
    Some(octave + steps + sharps - flats)
}

fn is_pitch_letter(mark: char) -> bool {
    LETTER_STEPS
        .iter()
        .any(|(letter, _)| *letter == mark.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_STAVES: &str = include_str!("../tests/data/two_staves.krn");

    /// A score with a pickup, a chord, a tie and a staff split in two reads into its notes at their times, the first
    /// bar starting after the pickup, with the meter's beat and bar and the score's length.
    #[test]
    fn a_score_reads_into_its_notes_meter_and_first_bar() {
        let score = read_score(TWO_STAVES);
        let eighths_a_whole = 8;
        let quarters_a_whole = 4;
        let halves_a_whole = 2;
        let eighth = Rational::new(1, eighths_a_whole);
        let quarter = Rational::new(1, quarters_a_whole);
        let half = Rational::new(1, halves_a_whole);
        let bar_two = eighth + half;
        let (bass, melody) = (0, 1);
        let staves = 2;
        let chord_notes = 3;
        let note_count = 15;
        let c4 = 60;
        let e4 = 64;
        let g4 = 67;
        let melody_note = |start: Rational, end: Rational, pitch: i64| ScoreNote {
            start,
            end,
            pitch,
            staff: melody,
        };
        assert_eq!(score.staves, staves);
        assert_eq!(score.beat, quarter);
        assert_eq!(score.bar, half);
        assert_eq!(score.downbeat, eighth);
        assert_eq!(score.length, bar_two + half);
        assert!(
            score.notes.contains(&melody_note(eighth, half, e4)),
            "the tie lengthens the note"
        );
        let chord_starts = score
            .notes
            .iter()
            .filter(|note| note.staff == bass && note.start == quarter)
            .count();
        assert_eq!(chord_starts, chord_notes);
        for split in [
            melody_note(bar_two, bar_two + half, c4),
            melody_note(bar_two, bar_two + quarter, g4),
            melody_note(bar_two + quarter, bar_two + half, e4),
        ] {
            assert!(
                score.notes.contains(&split),
                "the split staff keeps {split:?}"
            );
        }
        assert_eq!(score.notes.len(), note_count);
    }
}
