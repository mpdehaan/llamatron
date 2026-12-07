// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lead's solo (235 A, WIZ-28.34 to 28.36, after Frieler and others 2016, Farbood 2012, Huron 1996 and 2006,
//! Berliner 1994, Pressing 1988, Johnson-Laird 2002 and Biamonte 2010), written in stages over its chords:
//! - a statement, low and sparse, in the hook's own rhythm on new notes;
//! - a development in eighths, in the middle of the range;
//! - a climb, high and dense, its phrases shortening, a burst of the grid's finer notes in each;
//! - the peak: the highest note held, then the hook's head as the cue back to the song.
//!
//! Each phrase is built from one of the solo's two motifs, short figures taken in turn and changed as drawn (as they
//! stand, upside down, or their first half twice), kept inside its stage's span by a leap that answers a move past
//! it; it holds its highest note and falls a step to its long last note, then breathes. Each note on a
//! bar's first beat is a tone of the chord arriving there. A phrase may say the phrase before it again a step or two
//! higher, within its stage, never more than three times running. Rock, blues and soul walk the pentatonic scale the
//! song's key holds; pop and the ballads walk the whole scale, a ballad's climb staying in quarters. A blues solo
//! answers itself, each phrase followed by as long a rest. The solo's peak rises above every note before it. The solo
//! is written in the hook's register and placed in the lead's own when it is played.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::{degree_of, eighths, TuneNote};
use llamatron_names::units::PAIR;

use crate::grid::Grid;
use crate::main_idea::shape::nearest_tone;
use crate::subgenre::TICKS_IN_A_BAR;

/// How a subgenre's lead solos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoloStyle {
    Rock,
    Blues,
    Pop,
    Ballad,
    Soul,
}

/// What a solo is written from beyond its chords and hook: the style, the grid its bursts play on, and the song's
/// scale, whose pentatonic notes rock, blues and soul walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoloSetting {
    pub style: SoloStyle,
    pub grid: Grid,
    pub scale: KeyScale,
}

/// A solo's stages, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Statement,
    Development,
    Climb,
    Peak,
}

/// The degrees of each scale's pentatonic: the major's without its fourth and seventh, the minor's without its second
/// and sixth.
const MAJOR_PENTATONIC: [i64; 5] = [1, 2, 3, 5, 6];
const MINOR_PENTATONIC: [i64; 5] = [1, 3, 4, 5, 7];
/// The ticks of a beat, of a phrase's breath, and of a phrase of two bars.
const BEAT: usize = eighths(2);
const BREATH: usize = BEAT;
const LONG_PHRASE: usize = 2 * TICKS_IN_A_BAR;
/// The share of a solo its statement and its development each take, a quarter, and its climb, three eighths.
const STATEMENT_SHARE: usize = 4;
const CLIMB_SHARE: (usize, usize) = (3, 8);
/// The motifs a solo's phrases are built from, each a cycle of moves in the walked scale's notes (after Berliner 1994
/// and Norgaard 2014: a solo is built from a vocabulary of short figures, varied): a turn around a note; a leap up
/// answered by steps back (von Hippel and Huron 2000); a note said twice before a step up; a three-note cell that
/// crosses the beat; a rise by step then a skip and a step back.
const MOTIFS: [&[i64]; 5] = [
    &[1, -1, -1, 1],
    &[3, -1, -1],
    &[0, 1, 0, 1],
    &[2, -1, 1],
    &[1, 1, 2, -1],
];
/// The draws' shares of a phrase taking its motif as it stands, or turned upside down, the rest its first half twice.
const AS_IT_STANDS: f64 = 0.5;
const INVERTED: f64 = 0.75;
/// The leap that answers a move past a stage's span, and the fewest notes a phrase falls at its end in.
const ANSWERING_LEAP: i64 = 2;
const FALLING_END_LEAST: usize = 3;
/// The notes before the next that show a back and forth beginning: three.
const ROCKING_NOTES: usize = 3;
/// The motifs a solo takes in turn.
const MOTIFS_A_SOLO: usize = 2;
/// Each stage's lowest and highest step, as steps from the hook's highest note (judgment, after the research's arc:
/// start low, climb, peak near the end).
const STATEMENT_SPAN: (i64, i64) = (-4, -1);
const DEVELOPMENT_SPAN: (i64, i64) = (-2, 1);
const CLIMB_SPAN: (i64, i64) = (0, 4);
const PEAK_ABOVE: i64 = 5;
/// The chance a phrase says the one before it again, a step or two higher, and the most times running it may.
const SEQUENCE_CHANCE: f64 = 0.35;
const MOST_SEQUENCES: usize = 3;
/// How far a sequence moves, in scale steps, and how many hook notes the cue back to the song keeps.
const SEQUENCE_STEPS: (i128, i128) = (1, 2);
const CUE_NOTES: usize = 3;
/// The eighths of a beat of finer notes in a climbing phrase, and where in the phrase it falls.
const BURST_BEATS: usize = 1;

/// The solo over a section's chords, from the song's hook.
pub fn written_solo(
    chords: &[Numeral],
    hook: &[TuneNote],
    setting: SoloSetting,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let peak = hook.iter().map(|note| note.step).max().unwrap_or(0);
    let motifs = [
        generator.randint(0, MOTIFS.len() as i128 - 1) as usize,
        generator.randint(0, MOTIFS.len() as i128 - 1) as usize,
    ];
    let mut writer = SoloWriter {
        setting,
        chords,
        hook,
        peak,
        highest: peak,
        last: None,
        sequences: 0,
        motifs,
        phrases: 0,
        generator,
    };
    let mut notes = Vec::new();
    for (stage, start, bars) in stages_of(chords.len()) {
        notes.extend(writer.stage(stage, start, bars));
    }
    notes
}

/// Each stage, with the bar it starts on and the bars it lasts: a quarter, a quarter, three eighths, the rest.
fn stages_of(bars: usize) -> Vec<(Stage, usize, usize)> {
    let quarter = (bars / STATEMENT_SHARE).max(1);
    let climb = (bars * CLIMB_SHARE.0 / CLIMB_SHARE.1).max(1);
    let lengths = [quarter, quarter, climb];
    let mut stages = Vec::new();
    let mut start = 0;
    for (stage, length) in [Stage::Statement, Stage::Development, Stage::Climb]
        .into_iter()
        .zip(lengths)
    {
        let length = length.min(bars.saturating_sub(start + 1));
        stages.push((stage, start, length));
        start += length;
    }
    stages.push((Stage::Peak, start, bars - start));
    stages.retain(|(_, _, length)| *length > 0);
    stages
}

/// The solo as it is written: its setting, chords, the hook and its highest note, the phrase before, how many
/// sequences have run, and the draws.
struct SoloWriter<'a> {
    setting: SoloSetting,
    chords: &'a [Numeral],
    hook: &'a [TuneNote],
    peak: i64,
    /// The highest step the solo has reached so far, which its peak rises above.
    highest: i64,
    last: Option<Vec<TuneNote>>,
    sequences: usize,
    /// The solo's two motifs, by their places among the motifs, which its phrases take in turn.
    motifs: [usize; MOTIFS_A_SOLO],
    phrases: usize,
    generator: &'a mut MersenneTwister,
}

impl SoloWriter<'_> {
    /// A stage's phrases, one after another from its first bar.
    fn stage(&mut self, stage: Stage, start: usize, bars: usize) -> Vec<TuneNote> {
        if stage == Stage::Peak {
            return self.peak_and_cue(start, bars);
        }
        self.last = None;
        let mut notes = Vec::new();
        let end = (start + bars) * TICKS_IN_A_BAR;
        let mut at = start * TICKS_IN_A_BAR;
        while at < end {
            let length = self.phrase_length(stage).min(end - at);
            notes.extend(self.phrase(stage, at, length));
            at += length + self.rest_after(length);
        }
        notes
    }

    /// How long a stage's phrases are, rest included: two bars, a climb's one, a ballad's two throughout.
    fn phrase_length(&self, stage: Stage) -> usize {
        let climbs = stage == Stage::Climb && self.setting.style != SoloStyle::Ballad;
        if climbs {
            TICKS_IN_A_BAR
        } else {
            LONG_PHRASE
        }
    }

    /// The rest after a phrase: none in most styles, the phrase is its own breath; as long again in a blues solo,
    /// which answers itself.
    fn rest_after(&self, length: usize) -> usize {
        if self.setting.style == SoloStyle::Blues {
            length
        } else {
            0
        }
    }

    /// One phrase: the phrase before said again higher where a sequence is drawn, else a new one in the stage's
    /// rhythm, arching through the stage's span.
    fn phrase(&mut self, stage: Stage, at: usize, length: usize) -> Vec<TuneNote> {
        let phrase = match self.sequenced(at, length) {
            Some(sequence) => sequence,
            None => {
                self.sequences = 0;
                let rhythm = self.rhythm(stage, length);
                self.shaped(stage, at, &rhythm)
            }
        };
        let reached = phrase.iter().map(|note| note.step).max();
        self.highest = self.highest.max(reached.unwrap_or(self.highest));
        self.last = Some(phrase.clone());
        phrase
    }

    /// The phrase before said again at a later place, a step or two higher, where one is drawn and fewer than three
    /// have run.
    fn sequenced(&mut self, at: usize, length: usize) -> Option<Vec<TuneNote>> {
        let drawn = self.generator.random() < SEQUENCE_CHANCE;
        let higher = self.generator.randint(SEQUENCE_STEPS.0, SEQUENCE_STEPS.1) as i64;
        let last = self.last.as_ref()?;
        let first = last.first()?.start;
        let fits = last.last().is_some_and(|note| note.end() - first <= length);
        if !fits || !drawn || self.sequences >= MOST_SEQUENCES {
            return None;
        }
        self.sequences += 1;
        let moved: Vec<TuneNote> = last
            .iter()
            .map(|note| TuneNote {
                start: note.start - first + at,
                length: note.length,
                step: self.walked(note.step, higher),
            })
            .collect();
        Some(without_rocking(self.on_the_chords(moved)))
    }

    /// A phrase's notes as places and lengths in ticks from its start, leaving a breath at its end: the hook's own in
    /// the statement, rests and all, eighths in the development, eighths with a beat of the grid's finer notes in the
    /// climb, a ballad's quarters there; each ending on a long note.
    fn rhythm(&self, stage: Stage, length: usize) -> Vec<(usize, usize)> {
        let room = length.saturating_sub(BREATH);
        let lengths = match stage {
            Stage::Statement => return hook_rhythm(self.hook, room),
            Stage::Development => vec![eighths(1); room / eighths(1)],
            _ if self.setting.style == SoloStyle::Ballad => vec![BEAT; room / BEAT],
            _ => self.climbing_lengths(room),
        };
        one_after_another(lengths, room)
    }

    /// A climbing phrase's lengths: eighths, with a beat of the grid's finer notes after its first beat.
    fn climbing_lengths(&self, room: usize) -> Vec<usize> {
        let grid = self.setting.grid;
        let fine = TICKS_IN_A_BAR / grid.steps_in_a_bar();
        let mut lengths = vec![eighths(1); BEAT / eighths(1)];
        if fine < eighths(1) {
            lengths.extend(vec![fine; BURST_BEATS * BEAT / fine]);
        }
        let so_far: usize = lengths.iter().sum();
        lengths.extend(vec![eighths(1); room.saturating_sub(so_far) / eighths(1)]);
        lengths
    }

    /// A phrase's notes on its rhythm, built from one of the solo's motifs, changed as drawn, starting from the stage's
    /// low step and kept inside its span: a move past the top answered by a leap back down, one past the bottom by a
    /// leap up. The phrase holds its highest note and ends falling a step, each bar's first note a tone of its chord.
    fn shaped(&mut self, stage: Stage, at: usize, rhythm: &[(usize, usize)]) -> Vec<TuneNote> {
        let (low, high) = self.span(stage);
        let span = (self.peak + low, self.peak + high);
        let moves = self.drawn_moves();
        let steps = self.path(&moves, span, rhythm.len());
        let mut notes: Vec<TuneNote> = rhythm
            .iter()
            .zip(steps)
            .map(|((offset, length), step)| TuneNote {
                start: at + offset,
                length: *length,
                step,
            })
            .collect();
        self.falling_at_the_end(&mut notes);
        without_rocking(self.on_the_chords(held_at_the_top(notes)))
    }

    /// A phrase's steps, as many as its notes: from the first note of the walked scale inside a span, each the motif's
    /// next move from the one before, kept inside the span and never rocking between two notes.
    fn path(&self, moves: &[i64], span: (i64, i64), count: usize) -> Vec<i64> {
        let mut steps = vec![self.walked(span.0 - 1, 1)];
        for place in 1..count {
            let last = steps[place - 1];
            let moved = self.moved_within(last, moves[(place - 1) % moves.len()], span);
            steps.push(unrocked(&steps, moved));
        }
        steps
    }

    /// The moves of the motif this phrase takes, the solo's two in turn, as it stands, turned upside down, or its
    /// first half said twice, as drawn.
    fn drawn_moves(&mut self) -> Vec<i64> {
        let motif = MOTIFS[self.motifs[self.phrases % self.motifs.len()]];
        self.phrases += 1;
        let change = self.generator.random();
        if change < AS_IT_STANDS {
            return motif.to_vec();
        }
        if change < INVERTED {
            return motif.iter().map(|by| -by).collect();
        }
        let half = &motif[..motif.len().div_ceil(PAIR)];
        half.iter().chain(half).copied().collect()
    }

    /// A step moved by some of the walked scale's notes, kept inside a span: a move past its top answered by a leap
    /// back down, one past its bottom by a leap up.
    fn moved_within(&self, step: i64, by: i64, (floor, ceiling): (i64, i64)) -> i64 {
        let moved = self.walked(step, by);
        if moved > ceiling {
            return self.walked(step, -ANSWERING_LEAP);
        }
        if moved < floor {
            return self.walked(step, ANSWERING_LEAP);
        }
        moved
    }

    /// A phrase of three notes or more ending a step below the note before its last, falling to its close.
    fn falling_at_the_end(&self, notes: &mut [TuneNote]) {
        let count = notes.len();
        if count < FALLING_END_LEAST {
            return;
        }
        notes[count - 1].step = self.walked(notes[count - PAIR].step, -1);
    }

    /// A stage's lowest and highest steps from the hook's highest note.
    fn span(&self, stage: Stage) -> (i64, i64) {
        match stage {
            Stage::Statement => STATEMENT_SPAN,
            Stage::Development => DEVELOPMENT_SPAN,
            Stage::Climb | Stage::Peak => CLIMB_SPAN,
        }
    }

    /// A step moved a number of the walked scale's notes up or down.
    fn walked(&self, step: i64, by: i64) -> i64 {
        let direction = by.signum();
        let mut moved = step;
        for _ in 0..by.abs() {
            moved = self.next_walked(moved, direction);
        }
        moved
    }

    /// The next note of the walked scale from a step, one way.
    fn next_walked(&self, step: i64, direction: i64) -> i64 {
        let mut next = step + direction;
        while !self.walks_on(next) {
            next += direction;
        }
        next
    }

    /// Whether a step is a note of the scale the style walks.
    fn walks_on(&self, step: i64) -> bool {
        let degree = degree_of(step);
        match self.setting.style {
            SoloStyle::Pop | SoloStyle::Ballad => true,
            SoloStyle::Rock | SoloStyle::Blues | SoloStyle::Soul => {
                self.pentatonic().contains(&degree)
            }
        }
    }

    fn pentatonic(&self) -> &'static [i64] {
        match self.setting.scale {
            KeyScale::Major => &MAJOR_PENTATONIC,
            KeyScale::Minor => &MINOR_PENTATONIC,
        }
    }

    /// The solo's peak: the lowest tone of the chord on its bar above every note the solo has reached, and at least
    /// as high as the climb's goal.
    fn top_over(&self, bar: usize) -> i64 {
        let tones = self
            .chords
            .get(bar)
            .map(|chord| chord.tones_in_key())
            .unwrap_or_default();
        let floor = self.highest.max(self.peak + PEAK_ABOVE - 1);
        (floor + 1..)
            .find(|step| tones.is_empty() || tones.contains(&degree_of(*step)))
            .unwrap_or(floor + 1)
    }

    /// Notes with each one on a bar's first beat moved to the nearest tone of the chord arriving there.
    fn on_the_chords(&self, mut notes: Vec<TuneNote>) -> Vec<TuneNote> {
        for note in notes
            .iter_mut()
            .filter(|note| note.start.is_multiple_of(TICKS_IN_A_BAR))
        {
            note.step = self.chord_tone_near(note);
        }
        notes
    }

    /// The tone of the chord on a note's bar nearest the note, or its own step where the bar has no chord.
    fn chord_tone_near(&self, note: &TuneNote) -> i64 {
        self.chords
            .get(note.start / TICKS_IN_A_BAR)
            .map_or(note.step, |chord| {
                nearest_tone(note.step, &chord.tones_in_key())
            })
    }

    /// The peak: the solo's highest note, a tone of its chord, held through the stage's first half, then the hook's
    /// head in its own register as the cue back to the song.
    fn peak_and_cue(&self, start: usize, bars: usize) -> Vec<TuneNote> {
        let at = start * TICKS_IN_A_BAR;
        let length = bars * TICKS_IN_A_BAR;
        let held = (length / 2).max(BEAT);
        let top = vec![TuneNote {
            start: at,
            length: held,
            step: self.top_over(start),
        }];
        let cue_at = at + held;
        let cue = self
            .hook
            .iter()
            .take(CUE_NOTES)
            .map(|note| TuneNote {
                start: cue_at + note.start,
                ..*note
            })
            .filter(|note| note.end() <= at + length);
        top.into_iter().chain(cue).collect()
    }
}

/// A phrase's next step, said again in place of the last where it would make the fourth note of a back and forth
/// between two notes: a see-saw is heard as scale runs, not a figure.
fn unrocked(steps: &[i64], next: i64) -> i64 {
    let count = steps.len();
    if count < ROCKING_NOTES {
        return next;
    }
    let third_last = steps[count - ROCKING_NOTES];
    let second_last = steps[count - PAIR];
    let last = steps[count - 1];
    let rocks = third_last == last && second_last == next && last != next;
    if rocks {
        last
    } else {
        next
    }
}

/// A finished phrase with any back and forth between two notes broken: the fourth note of one says the note before it
/// again, or, where it falls on a bar's first beat and holds a chord tone, the note before it says the one before
/// that.
fn without_rocking(mut notes: Vec<TuneNote>) -> Vec<TuneNote> {
    for place in ROCKING_NOTES..notes.len() {
        let rocks = notes[place - ROCKING_NOTES].step == notes[place - 1].step
            && notes[place - PAIR].step == notes[place].step
            && notes[place - 1].step != notes[place].step;
        if !rocks {
            continue;
        }
        let on_a_bar = notes[place].start.is_multiple_of(TICKS_IN_A_BAR);
        let changed = if on_a_bar { place - 1 } else { place };
        notes[changed].step = notes[changed - 1].step;
    }
    notes
}

/// A phrase with its highest note held: the first note to reach it takes the length of the note after it, which is
/// left out, so that the phrase lands on its top note instead of wobbling around it; a phrase's last note is never
/// taken.
fn held_at_the_top(mut notes: Vec<TuneNote>) -> Vec<TuneNote> {
    let Some(top) = notes.iter().map(|note| note.step).max() else {
        return notes;
    };
    let Some(place) = notes.iter().position(|note| note.step == top) else {
        return notes;
    };
    if place + PAIR >= notes.len() {
        return notes;
    }
    let after = notes.remove(place + 1);
    notes[place].length = after.end() - notes[place].start;
    notes
}

/// The hook's notes as places and lengths from its start, those that end within some room.
fn hook_rhythm(hook: &[TuneNote], room: usize) -> Vec<(usize, usize)> {
    let first = hook.first().map_or(0, |note| note.start);
    hook.iter()
        .map(|note| (note.start - first, note.length))
        .filter(|(offset, length)| offset + length <= room)
        .collect()
}

/// Lengths played one after another from a phrase's start, as many as fit some room, the last held to the room's end.
fn one_after_another(lengths: Vec<usize>, room: usize) -> Vec<(usize, usize)> {
    let mut rhythm = Vec::new();
    let mut at = 0;
    for length in lengths {
        if at + length > room {
            break;
        }
        rhythm.push((at, length));
        at += length;
    }
    if let Some(last) = rhythm.last_mut() {
        last.1 = room - last.0;
    }
    rhythm
}
