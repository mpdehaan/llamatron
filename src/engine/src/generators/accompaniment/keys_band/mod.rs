// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator in keys/band mode: every chord of a clip becomes its Style's figure, built from the chord
//! heard under it, from the track Chords from names or else from the clip's own notes; in a clip with no chord of its own,
//! the figure plays wherever nothing is written while a chord of that track is down. A figure is struck from the bar's
//! beats, starts again at each bar line and each change of chord, sounds around the register of the notes it replaces
//! and as loud as the loudest of them. Single notes play as written, and the figure continues after them where the bar
//! is.

mod figures;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::generators::accompaniment::STYLE;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::{
    HALF_STEPS_PER_OCTAVE, MAJOR_SEVENTH, MAJOR_SIXTH, MAJOR_THIRD, MINOR_SEVENTH, MINOR_SIXTH,
    MINOR_THIRD, PERFECT_FIFTH, TRITONE,
};

use self::figures::{figure_of, BarFigure, ChordTone, FigureTone, StyleFigure, EIGHTH};
use crate::chord_source::{nearest, pitch_classes, ChordSource, HeardChord};
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::accompaniment::clip_parts::{clip_parts, ClipPart, PartRole};
use crate::generators::chords::to_followed_chord;
use crate::generators::parts::{lasting, parts_of, ClipEvent};
use crate::generators::GeneratorContext;
use crate::sound::{NoteSound, Playable};

/// The sixteenths of a whole note, the grid a figure's strikes are counted on.
const SIXTEENTHS_A_WHOLE_NOTE: i128 = 16;

/// How many notes a scale has whose third, fifth, sixth and seventh are counted along it, and how many of its notes
/// above a root each of those is.
const SEVEN_NOTE_SCALE: usize = 7;
const THIRD_STEPS: usize = 2;
const FIFTH_STEPS: usize = 4;
const SIXTH_STEPS: usize = 5;
const SEVENTH_STEPS: usize = 6;

/// An Accompaniment in keys/band mode: its style's figure, the song's bar and beat, and the chords the track Chords
/// from names, if it names one.
pub(crate) struct KeysBand {
    figure: &'static StyleFigure,
    bar: Rational,
    beat: Rational,
    chords: Option<ChordSource>,
}

impl KeysBand {
    /// A keys/band Accompaniment from its settings at a place, playing over the chords another track plays, if any.
    pub(crate) fn of(
        settings: &GeneratorSettings,
        place: &GeneratorContext,
        chords: Option<ChordSource>,
    ) -> KeysBand {
        KeysBand {
            figure: figure_of(settings.get(&STYLE)),
            bar: place.bar,
            beat: place.beat,
            chords,
        }
    }

    /// The clip with the style's figure played over its chords, or, where it has none, over those of the track followed
    /// wherever nothing is written.
    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let own_chords;
        let (chords, filled) = match &self.chords {
            Some(chords) => (chords, chords.filling(clip)?),
            None => {
                own_chords = ChordSource::of(clip)?;
                (&own_chords, clip.clone())
            }
        };
        let first_bar = match self.figure {
            StyleFigure::FirstBar => first_bar_of(&filled, self.bar)?,
            StyleFigure::Strikes(_) => Vec::new(),
        };
        let player = FigurePlayer {
            figure: self.figure,
            bar: self.bar,
            beat: self.beat,
            scale: clip.scale.as_ref(),
            chords,
            figured_from: self.figured_from(),
            first_bar,
        };
        let played = player.play(&clip_parts(clip, self.beat, self.chords.as_ref())?);
        Ok(Clip {
            sounds: played.iter().flat_map(ClipEvent::sounds).collect(),
            time_signature: None,
            looping: true,
            ..clip.clone()
        })
    }

    /// The time from which chords are played as the figure: the second bar, where the first bar is the figure and the
    /// clip's own notes are the chords.
    fn figured_from(&self) -> Rational {
        match (self.figure, &self.chords) {
            (StyleFigure::FirstBar, None) => self.bar,
            _ => Rational::ZERO,
        }
    }
}

/// The notes and chords of a clip's first bar, as written.
fn first_bar_of(clip: &Clip, bar: Rational) -> Rendered<Vec<ClipEvent>> {
    let mut parts = parts_of(&clip.resolved_sounds()?);
    parts.retain(|part| part.is_note() && part.start < bar);
    Ok(parts)
}

/// The tones of the chord a stretch of a part sounds: its root's MIDI number, and its third, fifth, sixth and seventh
/// in half steps above the root.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChordTones {
    root: i64,
    third: i64,
    fifth: i64,
    sixth: i64,
    seventh: i64,
}

impl ChordTones {
    /// The tones of a chord with a root and its notes' pitch classes: the third and fifth the chord holds, else the
    /// scale's own, else a major triad's; the sixth and seventh the scale's own, else the chord's seventh, else a
    /// major sixth and a minor seventh.
    fn of(root: i64, held: &[i64], scale: Option<&Scale>) -> ChordTones {
        let thirds = [MINOR_THIRD, MAJOR_THIRD];
        let fifths = [TRITONE, PERFECT_FIFTH, MINOR_SIXTH];
        let sevenths = [MINOR_SEVENTH, MAJOR_SEVENTH];
        ChordTones {
            root,
            third: held_interval(root, held, &thirds)
                .or(scale_interval(root, scale, THIRD_STEPS))
                .unwrap_or(MAJOR_THIRD),
            fifth: held_interval(root, held, &fifths)
                .or(scale_interval(root, scale, FIFTH_STEPS))
                .unwrap_or(PERFECT_FIFTH),
            sixth: scale_interval(root, scale, SIXTH_STEPS).unwrap_or(MAJOR_SIXTH),
            seventh: scale_interval(root, scale, SEVENTH_STEPS)
                .or(held_interval(root, held, &sevenths))
                .unwrap_or(MINOR_SEVENTH),
        }
    }

    /// The MIDI number a voice of the chord sounds at.
    fn pitch(&self, voice: FigureTone) -> i64 {
        let above = match voice.tone {
            ChordTone::Root => 0,
            ChordTone::Third => self.third,
            ChordTone::Fifth => self.fifth,
            ChordTone::Sixth => self.sixth,
            ChordTone::Seventh => self.seventh,
        };
        self.root + voice.octaves * HALF_STEPS_PER_OCTAVE + above
    }
}

/// The one interval of a kind a chord holds above its root, or None where it holds none or more than one.
fn held_interval(root: i64, held: &[i64], kind: &[i64]) -> Option<i64> {
    let found: Vec<i64> = kind
        .iter()
        .copied()
        .filter(|interval| held.contains(&(root + interval).rem_euclid(HALF_STEPS_PER_OCTAVE)))
        .collect();
    match found.as_slice() {
        [interval] => Some(*interval),
        _ => None,
    }
}

/// How many half steps the note some steps along a seven-note scale lies above a root on the scale, or None with no
/// scale, for a root off the scale or for a scale of another size.
fn scale_interval(root: i64, scale: Option<&Scale>, steps: usize) -> Option<i64> {
    let scale = scale?;
    let shape = scale.scale_type().shape();
    if shape.len() != SEVEN_NOTE_SCALE {
        return None;
    }
    let above_key = scale.half_steps_above_root(root);
    let place = shape.iter().position(|offset| *offset == above_key)?;
    let other = shape[(place + steps) % SEVEN_NOTE_SCALE];
    Some((other - shape[place]).rem_euclid(HALF_STEPS_PER_OCTAVE))
}

/// A stretch of a part under one chord: the part's index in the list, when the stretch starts and ends, when its
/// chord began sounding without a break, the chord heard over it and its tones, and the note the stretch's notes are
/// made from.
#[derive(Clone, Debug)]
struct ChordSpan {
    part: usize,
    start: Rational,
    end: Rational,
    chord_start: Rational,
    chord: HeardChord,
    tones: ChordTones,
    model: NoteSound,
}

/// Notes struck together at a time, heard for a length.
#[derive(Clone, Debug)]
struct HitNotes {
    start: Rational,
    length: Rational,
    notes: Vec<NoteSound>,
}

/// A style's figure as it plays a clip: the figure, the bar and beat, the clip's scale, the chords heard, the time from
/// which chords are played as the figure, and the clip's first bar, which only a figure that repeats the first bar reads.
struct FigurePlayer<'c> {
    figure: &'static StyleFigure,
    bar: Rational,
    beat: Rational,
    scale: Option<&'c Scale>,
    chords: &'c ChordSource,
    figured_from: Rational,
    first_bar: Vec<ClipEvent>,
}

impl FigurePlayer<'_> {
    /// The parts of a clip as they are played: the figure in place of each chord and each filled stretch, every other
    /// part as it is.
    fn play(&self, parts: &[ClipPart]) -> Vec<ClipEvent> {
        let mut stretches = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            if self.is_figured(part) {
                stretches.extend(self.stretches_of(index, &part.event));
            }
        }
        carry_chords_on(&mut stretches, parts);
        let mut played = Vec::new();
        let mut next = 0;
        for (index, part) in parts.iter().enumerate() {
            if !self.is_figured(part) {
                played.push(part.event.clone());
            }
            while next < stretches.len() && stretches[next].part == index {
                let next_root = next_root(&stretches, next, parts);
                played.extend(self.figure_over(&stretches[next], next_root));
                next += 1;
            }
        }
        played
    }

    /// Whether a part is played as the figure: a chord or a filled stretch, once the figure has begun.
    fn is_figured(&self, part: &ClipPart) -> bool {
        matches!(part.role, PartRole::Chord | PartRole::Filled)
            && part.event.start >= self.figured_from
    }

    /// A part cut where the chord heard changes under it.
    fn stretches_of(&self, index: usize, part: &ClipEvent) -> Vec<ChordSpan> {
        let end = part.start + part.place;
        let mut stretches = Vec::new();
        let mut start = part.start;
        while start < end {
            let change = self.chords.chord_after(start).map_or(end, |(time, _)| time.min(end));
            stretches.extend(self.stretch(index, part, (start, change)));
            start = change;
        }
        stretches
    }

    /// A stretch of a part: its chord the one heard at its start, its root placed nearest the part's lowest note, or
    /// the part's own notes before any chord is heard. None for a part with no note.
    fn stretch(
        &self,
        index: usize,
        part: &ClipEvent,
        (start, end): (Rational, Rational),
    ) -> Option<ChordSpan> {
        let notes = part.notes();
        let lowest = notes.iter().min_by_key(|note| note.midi).copied()?;
        let own: HeardChord = (lowest.midi, pitch_classes(&notes));
        let chord = self
            .chords
            .chord_at(start)
            .map_or(own, |(root, held)| (nearest(*root, lowest.midi), held.clone()));
        let tones = ChordTones::of(chord.0, &chord.1, self.scale);
        Some(ChordSpan {
            part: index,
            start,
            end,
            chord_start: start,
            chord,
            tones,
            model: louder_as(lowest, part),
        })
    }

    /// The parts a stretch is played as: the figure's hits, with rests between them.
    fn figure_over(&self, stretch: &ChordSpan, next_root: Option<i64>) -> Vec<ClipEvent> {
        let hits = match self.figure {
            StyleFigure::Strikes(figure) => self.struck_hits(figure, stretch, next_root),
            StyleFigure::FirstBar => self.first_bar_hits(stretch),
        };
        parts_of_hits(&hits, (stretch.start, stretch.end))
    }

    /// Where the figure starts again inside a stretch, and where each of those runs ends: from the beat at or before
    /// the stretch's chord began in the stretch's bar, then at every bar line, each run ending at the next bar line or
    /// the stretch's end. A chord struck again partway through a bar carries its figure on rather than starting it.
    fn runs(&self, stretch: &ChordSpan) -> Vec<(Rational, Rational)> {
        let end = stretch.end;
        let bar_start = Rational::whole((stretch.start / self.bar).floor()) * self.bar;
        let counted_from = stretch.chord_start.max(bar_start);
        let mut from = bar_start
            + Rational::whole(((counted_from - bar_start) / self.beat).floor()) * self.beat;
        let mut next_bar = bar_start + self.bar;
        let mut runs = Vec::new();
        while from < end {
            runs.push((from, next_bar.min(end)));
            from = next_bar;
            next_bar = next_bar + self.bar;
        }
        runs
    }

    /// The figure's strikes over a stretch, run from each place it starts again, then the approach to the next
    /// chord's root at the stretch's end where the figure has one and the root changes.
    fn struck_hits(
        &self,
        figure: &BarFigure,
        stretch: &ChordSpan,
        next_root: Option<i64>,
    ) -> Vec<HitNotes> {
        let sixteenth = Rational::new(1, SIXTEENTHS_A_WHOLE_NOTE);
        let mut hits = Vec::new();
        for (from, until) in self.runs(stretch) {
            for strike in figure.strikes {
                let hit = HitNotes {
                    start: from + sixteenth * Rational::whole(i128::from(strike.at * EIGHTH)),
                    length: sixteenth * Rational::whole(i128::from(strike.lasts)),
                    notes: notes_at(stretch, strike.voices),
                };
                push_hit(&mut hits, hit, (stretch.start, until));
            }
        }
        let (Some(sixteenths), Some(next_root)) = (figure.approach, next_root) else {
            return hits;
        };
        let changes = next_root.rem_euclid(HALF_STEPS_PER_OCTAVE)
            != stretch.tones.root.rem_euclid(HALF_STEPS_PER_OCTAVE);
        let length = sixteenth * Rational::whole(i128::from(sixteenths));
        if changes && stretch.end - length >= stretch.start {
            approach_at_end(&mut hits, stretch, next_root, length);
        }
        hits
    }

    /// The clip's first bar laid over each bar of a stretch, its notes moved onto the stretch's chord.
    fn first_bar_hits(&self, stretch: &ChordSpan) -> Vec<HitNotes> {
        let mut hits = Vec::new();
        let first_root = self.first_bar.iter().filter_map(ClipEvent::lowest).min();
        let mut bar = Rational::whole((stretch.start / self.bar).floor()) * self.bar;
        while bar < stretch.end {
            for part in &self.first_bar {
                let hit = HitNotes {
                    start: bar + part.start,
                    length: part.heard.min(part.place),
                    notes: self.moved_onto(&part.notes(), &stretch.chord, first_root),
                };
                push_hit(&mut hits, hit, (stretch.start, stretch.end));
            }
            bar = bar + self.bar;
        }
        hits
    }

    /// Notes written over the key's first chord moved onto another chord as Chords from moves them, or, in a clip
    /// with no scale, moved by the half steps from the first bar's lowest note to the chord's root.
    fn moved_onto(
        &self,
        notes: &[NoteSound],
        chord: &HeardChord,
        first_root: Option<i64>,
    ) -> Vec<NoteSound> {
        let Some(scale) = self.scale else {
            let shift = first_root.map_or(0, |root| nearest(chord.0, root) - root);
            return notes.iter().filter_map(|note| note.half_step(shift)).collect();
        };
        notes.iter().map(|note| to_followed_chord(*note, chord, scale)).collect()
    }
}

/// Each stretch under the same chord as the one before it, with no rest between them, marked as carrying on that chord
/// from where the chord began. The clip's own notes between them are no rest.
fn carry_chords_on(stretches: &mut [ChordSpan], parts: &[ClipPart]) {
    for index in 1..stretches.len() {
        let (before, after) = stretches.split_at_mut(index);
        let previous = &before[index - 1];
        let stretch = &mut after[0];
        let mut between = parts[previous.part..stretch.part].iter().skip(1);
        if previous.chord == stretch.chord && between.all(|part| part.role != PartRole::Rest) {
            stretch.chord_start = previous.chord_start;
        }
    }
}

/// The root of the chord that a stretch leads into, the first chord after the last since the clip repeats; or None where
/// notes of the clip's own or a rest are between the two.
fn next_root(stretches: &[ChordSpan], index: usize, parts: &[ClipPart]) -> Option<i64> {
    let is_rest_of_beat = |part: &ClipPart| part.role == PartRole::RestOfBeat;
    let part = stretches[index].part;
    let (next, is_joined) = match stretches.get(index + 1) {
        Some(next) => (next, parts[part..next.part].iter().skip(1).all(is_rest_of_beat)),
        None => {
            let first = stretches.first()?;
            let mut between = parts[part + 1..].iter().chain(&parts[..first.part]);
            (first, between.all(is_rest_of_beat))
        }
    };
    is_joined.then_some(next.tones.root)
}

/// A note as loud as the loudest note of its part.
fn louder_as(note: NoteSound, part: &ClipEvent) -> NoteSound {
    NoteSound { velocity: part.loudness().unwrap_or(note.velocity), ..note }
}

/// The notes of a stretch's chord that some voices sound, made from the stretch's note, each once, lowest first;
/// a voice outside the MIDI range is left out.
fn notes_at(stretch: &ChordSpan, voices: &[FigureTone]) -> Vec<NoteSound> {
    let mut pitches: Vec<i64> = voices.iter().map(|voice| stretch.tones.pitch(*voice)).collect();
    pitches.sort();
    pitches.dedup();
    pitches.iter().filter_map(|pitch| stretch.model.half_step(pitch - stretch.model.midi)).collect()
}

/// Add a hit inside a span: cut at the span's end, left out where it starts at or after it; a hit that starts
/// before the span is struck at the span's start for what is left of it.
fn push_hit(hits: &mut Vec<HitNotes>, hit: HitNotes, (start, end): (Rational, Rational)) {
    let hit_end = (hit.start + hit.length).min(end);
    let begins = hit.start.max(start);
    if begins >= hit_end || hit.notes.is_empty() {
        return;
    }
    hits.push(HitNotes { start: begins, length: hit_end - begins, notes: hit.notes });
}

/// The end of a stretch given to a note a half step from the next chord's root, below it when the line comes up to
/// it and above it when the line comes down; the hits under it cut or left out.
fn approach_at_end(
    hits: &mut Vec<HitNotes>,
    stretch: &ChordSpan,
    next_root: i64,
    length: Rational,
) {
    let from = stretch.end - length;
    hits.retain(|hit| hit.start < from);
    for hit in hits.iter_mut() {
        hit.length = hit.length.min(from - hit.start);
    }
    let before =
        hits.last().and_then(|hit| hit.notes.first()).map_or(stretch.tones.root, |note| note.midi);
    let leading = if before <= next_root { next_root - 1 } else { next_root + 1 };
    let note = stretch.model.half_step(leading - stretch.model.midi);
    let hit = HitNotes { start: from, length, notes: note.into_iter().collect() };
    push_hit(hits, hit, (stretch.start, stretch.end));
}

/// The parts that fill a span with hits: a rest before the first, each hit heard until the next starts, and a rest
/// for the whole span where there is none.
fn parts_of_hits(hits: &[HitNotes], (start, end): (Rational, Rational)) -> Vec<ClipEvent> {
    let mut ordered: Vec<&HitNotes> = hits.iter().collect();
    ordered.sort_by_key(|hit| hit.start);
    let mut parts = Vec::new();
    let mut now = start;
    for (index, hit) in ordered.iter().enumerate() {
        let next = ordered.get(index + 1).map_or(end, |after| after.start);
        if next <= hit.start {
            continue;
        }
        if hit.start > now {
            parts.push(ClipEvent::rest(now, hit.start - now));
        }
        let heard = hit.length.min(next - hit.start);
        parts.push(ClipEvent::struck(hit.start, next - hit.start, sound_of(&hit.notes, heard)));
        now = next;
    }
    if now < end {
        parts.push(ClipEvent::rest(now, end - now));
    }
    parts
}

/// One note, or several struck together, heard for a length.
fn sound_of(notes: &[NoteSound], heard: Rational) -> Playable {
    let sound = match notes {
        [note] => Playable::Note(*note),
        _ => Playable::chord(notes.to_vec()),
    };
    lasting(&sound, heard)
}

#[cfg(test)]
mod lick_tests;
#[cfg(test)]
mod tests;
