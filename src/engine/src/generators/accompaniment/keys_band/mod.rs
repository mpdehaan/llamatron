// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator in keys/band mode: every note or chord of a clip becomes its Style's figure, built from
//! the chord heard under it, from the track Chords from names or else from the clip's own notes. A figure is struck
//! from the bar's beats, starts again at each bar line and each change of chord, sounds around the register of the
//! notes it replaces and as loud as the loudest of them; rests stay rests.

mod figures;

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::values::scale::Scale;
use llamatron_names::file_format::{AccompanimentSetting, AccompanimentStyle};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use self::figures::{figure_of, BarFigure, Figure, Tone, Voice, EIGHTH};
use crate::chord_source::{ChordSource, HeardChord};
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::chords::to_followed_chord;
use crate::generators::parts::{lasting, parts_of, Part};
use crate::generators::GeneratorPlace;
use crate::sound::{NoteSound, Sound};
use crate::timing::degree_note;
use crate::units::{
    MAJOR_SEVENTH, MAJOR_SIXTH, MAJOR_THIRD, MINOR_SEVENTH, MINOR_SIXTH, MINOR_THIRD,
    PERFECT_FIFTH, TRITONE,
};

/// The style a keys/band Accompaniment plays when its Style is left out.
pub const DEFAULT_STYLE: AccompanimentStyle = AccompanimentStyle::ShortBeatChords;

/// The sixteenths of a whole note, the grid a figure's strikes are counted on.
const SIXTEENTHS_A_WHOLE_NOTE: i128 = 16;

/// How many notes a scale has whose third, fifth, sixth and seventh are counted along it, and how many of its notes
/// above a root each of those is.
const SEVEN_NOTE_SCALE: usize = 7;
const THIRD_STEPS: usize = 2;
const FIFTH_STEPS: usize = 4;
const SIXTH_STEPS: usize = 5;
const SEVENTH_STEPS: usize = 6;

/// Half the half steps of an octave: a root is placed within this many half steps below or above another note.
const HALF_AN_OCTAVE: i64 = 6;

/// Where the chords a figure is built from come from: the track Chords from names, or the clip's own notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChordsHeard {
    FromTrack,
    FromClip,
}

/// An Accompaniment in keys/band mode: its style's figure, the song's bar and beat, and the chords the track Chords
/// from names, if it names one.
pub struct KeysBand {
    figure: &'static Figure,
    bar: Rational,
    beat: Rational,
    chords: Option<ChordSource>,
}

impl KeysBand {
    /// A keys/band Accompaniment from its settings at a place, playing over the chords another track plays, if any.
    pub fn of(settings: &Data, place: &GeneratorPlace, chords: Option<ChordSource>) -> KeysBand {
        let style = settings
            .get(AccompanimentSetting::STYLE)
            .filter(|word| !word.is_null())
            .and_then(|word| AccompanimentStyle::named(&word.as_written()))
            .unwrap_or(DEFAULT_STYLE);
        KeysBand {
            figure: figure_of(style),
            bar: place.bar,
            beat: place.beat,
            chords,
        }
    }

    /// The clip with each note or chord played as the style's figure.
    pub fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let parts = parts_of(&settled_sounds(clip)?);
        let own_chords;
        let (chords, heard) = match &self.chords {
            Some(chords) => (chords, ChordsHeard::FromTrack),
            None => {
                own_chords = ChordSource::of(clip)?;
                (&own_chords, ChordsHeard::FromClip)
            }
        };
        let first_bar = match self.figure {
            Figure::FirstBar => first_bar_of(&parts, self.bar),
            Figure::Strikes(_) => Vec::new(),
        };
        let player = FigurePlayer {
            figure: self.figure,
            bar: self.bar,
            beat: self.beat,
            scale: clip.scale.as_ref(),
            chords,
            heard,
            first_bar,
        };
        let played = player.play(parts);
        Ok(Clip {
            sounds: played.iter().flat_map(Part::sounds).collect(),
            time_signature: None,
            looping: true,
            ..clip.clone()
        })
    }
}

/// A clip's sounds with each degree settled into the note it plays in the clip's scale.
fn settled_sounds(clip: &Clip) -> Rendered<Vec<Sound>> {
    let mut settled = Vec::new();
    for sound in clip.resolved_sounds()? {
        let note = match clip.scale.as_ref() {
            Some(scale) => degree_note(&sound, Some(scale))?,
            None => None,
        };
        settled.push(note.map_or(sound, Sound::Note));
    }
    Ok(settled)
}

/// The notes and chords of a clip's first bar, as written.
fn first_bar_of(parts: &[Part], bar: Rational) -> Vec<Part> {
    parts
        .iter()
        .filter(|part| part.is_note() && part.start < bar)
        .cloned()
        .collect()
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
    fn pitch(&self, voice: Voice) -> i64 {
        let above = match voice.tone {
            Tone::Root => 0,
            Tone::Third => self.third,
            Tone::Fifth => self.fifth,
            Tone::Sixth => self.sixth,
            Tone::Seventh => self.seventh,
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
    let above_key = (root - scale.root().midi_number()).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let place = shape.iter().position(|offset| *offset == above_key)?;
    let other = shape[(place + steps) % SEVEN_NOTE_SCALE];
    Some((other - shape[place]).rem_euclid(HALF_STEPS_PER_OCTAVE))
}

/// The note of a pitch class nearest another note, within half an octave below or above it.
fn nearest(pitch_class: i64, near: i64) -> i64 {
    let up = (pitch_class - near).rem_euclid(HALF_STEPS_PER_OCTAVE);
    if up >= HALF_AN_OCTAVE {
        near + up - HALF_STEPS_PER_OCTAVE
    } else {
        near + up
    }
}

/// A stretch of a part under one chord: the part's index in the list, when the stretch starts and ends, when its
/// chord began sounding without a break, the chord heard over it and its tones, and the note the stretch's notes are
/// made from.
#[derive(Clone, Debug)]
struct Stretch {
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
struct Hit {
    start: Rational,
    length: Rational,
    notes: Vec<NoteSound>,
}

/// A style's figure as it plays a clip: the figure, the bar and beat, the clip's scale, the chords heard and where
/// they come from, and the clip's first bar, which only a figure that repeats the first bar reads.
struct FigurePlayer<'c> {
    figure: &'static Figure,
    bar: Rational,
    beat: Rational,
    scale: Option<&'c Scale>,
    chords: &'c ChordSource,
    heard: ChordsHeard,
    first_bar: Vec<Part>,
}

impl FigurePlayer<'_> {
    /// Each part that is a note replaced by the figure over its place; rests and phrases as they were.
    fn play(&self, parts: Vec<Part>) -> Vec<Part> {
        let mut stretches = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            if self.is_figured(part) {
                stretches.extend(self.stretches_of(index, part));
            }
        }
        carry_chords_on(&mut stretches);
        let mut played = Vec::new();
        let mut next = 0;
        for (index, part) in parts.into_iter().enumerate() {
            let before = played.len();
            while next < stretches.len() && stretches[next].part == index {
                let following = &stretches[(next + 1) % stretches.len()];
                played.extend(self.figure_over(&stretches[next], following.tones.root));
                next += 1;
            }
            if played.len() == before {
                played.push(part);
            }
        }
        played
    }

    /// Whether a part is played as the figure: a note with a place, other than a note of the first bar where the
    /// first bar is the figure and the clip's own notes are the chords.
    fn is_figured(&self, part: &Part) -> bool {
        let is_the_first_bar = matches!(self.figure, Figure::FirstBar)
            && self.heard == ChordsHeard::FromClip
            && part.start < self.bar;
        part.is_note() && part.place > Rational::ZERO && !is_the_first_bar
    }

    /// A part cut where the chord heard changes under it.
    fn stretches_of(&self, index: usize, part: &Part) -> Vec<Stretch> {
        let end = part.start + part.place;
        let mut stretches = Vec::new();
        let mut start = part.start;
        while start < end {
            let change = self
                .chords
                .chord_after(start)
                .map_or(end, |(time, _)| time.min(end));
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
        part: &Part,
        (start, end): (Rational, Rational),
    ) -> Option<Stretch> {
        let notes = part.notes();
        let lowest = notes.iter().min_by_key(|note| note.midi).copied()?;
        let own: HeardChord = (lowest.midi, pitch_classes(&notes));
        let chord = self.chords.chord_at(start).map_or(own, |(root, held)| {
            (nearest(*root, lowest.midi), held.clone())
        });
        let tones = ChordTones::of(chord.0, &chord.1, self.scale);
        Some(Stretch {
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
    fn figure_over(&self, stretch: &Stretch, next_root: i64) -> Vec<Part> {
        let hits = match self.figure {
            Figure::Strikes(figure) => self.struck_hits(figure, stretch, next_root),
            Figure::FirstBar => self.first_bar_hits(stretch),
        };
        parts_of_hits(&hits, (stretch.start, stretch.end))
    }

    /// Where the figure starts again inside a stretch, and where each of those runs ends: from the beat at or before
    /// the stretch's chord began in the stretch's bar, then at every bar line, each run ending at the next bar line or
    /// the stretch's end. A chord struck again partway through a bar carries its figure on rather than starting it.
    fn runs(&self, stretch: &Stretch) -> Vec<(Rational, Rational)> {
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
    fn struck_hits(&self, figure: &BarFigure, stretch: &Stretch, next_root: i64) -> Vec<Hit> {
        let sixteenth = Rational::new(1, SIXTEENTHS_A_WHOLE_NOTE);
        let mut hits = Vec::new();
        for (from, until) in self.runs(stretch) {
            for strike in figure.strikes {
                let hit = Hit {
                    start: from + sixteenth * Rational::whole(i128::from(strike.at * EIGHTH)),
                    length: sixteenth * Rational::whole(i128::from(strike.lasts)),
                    notes: notes_at(stretch, strike.voices),
                };
                push_hit(&mut hits, hit, (stretch.start, until));
            }
        }
        let Some(sixteenths) = figure.approach else {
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
    fn first_bar_hits(&self, stretch: &Stretch) -> Vec<Hit> {
        let mut hits = Vec::new();
        let first_root = self.first_bar.iter().filter_map(Part::lowest).min();
        let mut bar = Rational::whole((stretch.start / self.bar).floor()) * self.bar;
        while bar < stretch.end {
            for part in &self.first_bar {
                let hit = Hit {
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
            return notes
                .iter()
                .filter_map(|note| note.half_step(shift))
                .collect();
        };
        notes
            .iter()
            .map(|note| to_followed_chord(*note, chord, scale))
            .collect()
    }
}

/// Each stretch that follows the one before it with no gap, under the same chord, marked as carrying on that chord
/// from where the chord began.
fn carry_chords_on(stretches: &mut [Stretch]) {
    for index in 1..stretches.len() {
        let (before, after) = stretches.split_at_mut(index);
        let previous = &before[index - 1];
        let stretch = &mut after[0];
        if previous.end == stretch.start && previous.chord == stretch.chord {
            stretch.chord_start = previous.chord_start;
        }
    }
}

/// The pitch classes of notes, sorted, each once.
fn pitch_classes(notes: &[NoteSound]) -> Vec<i64> {
    let mut classes: Vec<i64> = notes
        .iter()
        .map(|note| note.midi.rem_euclid(HALF_STEPS_PER_OCTAVE))
        .collect();
    classes.sort();
    classes.dedup();
    classes
}

/// A note as loud as the loudest note of its part.
fn louder_as(note: NoteSound, part: &Part) -> NoteSound {
    NoteSound {
        velocity: part.loudness().or(note.velocity),
        ..note
    }
}

/// The notes of a stretch's chord that some voices sound, made from the stretch's note, each once, lowest first;
/// a voice outside the MIDI range is left out.
fn notes_at(stretch: &Stretch, voices: &[Voice]) -> Vec<NoteSound> {
    let mut pitches: Vec<i64> = voices
        .iter()
        .map(|voice| stretch.tones.pitch(*voice))
        .collect();
    pitches.sort();
    pitches.dedup();
    pitches
        .iter()
        .filter_map(|pitch| stretch.model.half_step(pitch - stretch.model.midi))
        .collect()
}

/// Add a hit inside a span: cut at the span's end, left out where it starts at or after it; a hit that starts
/// before the span is struck at the span's start for what is left of it.
fn push_hit(hits: &mut Vec<Hit>, hit: Hit, (start, end): (Rational, Rational)) {
    let hit_end = (hit.start + hit.length).min(end);
    let begins = hit.start.max(start);
    if begins >= hit_end || hit.notes.is_empty() {
        return;
    }
    hits.push(Hit {
        start: begins,
        length: hit_end - begins,
        notes: hit.notes,
    });
}

/// The end of a stretch given to a note a half step from the next chord's root, below it when the line comes up to
/// it and above it when the line comes down; the hits under it cut or left out.
fn approach_at_end(hits: &mut Vec<Hit>, stretch: &Stretch, next_root: i64, length: Rational) {
    let from = stretch.end - length;
    hits.retain(|hit| hit.start < from);
    for hit in hits.iter_mut() {
        hit.length = hit.length.min(from - hit.start);
    }
    let before = hits
        .last()
        .and_then(|hit| hit.notes.first())
        .map_or(stretch.tones.root, |note| note.midi);
    let leading = if before <= next_root {
        next_root - 1
    } else {
        next_root + 1
    };
    let note = stretch.model.half_step(leading - stretch.model.midi);
    let hit = Hit {
        start: from,
        length,
        notes: note.into_iter().collect(),
    };
    push_hit(hits, hit, (stretch.start, stretch.end));
}

/// The parts that fill a span with hits: a rest before the first, each hit heard until the next starts, and a rest
/// for the whole span where there is none.
fn parts_of_hits(hits: &[Hit], (start, end): (Rational, Rational)) -> Vec<Part> {
    let mut ordered: Vec<&Hit> = hits.iter().collect();
    ordered.sort_by_key(|hit| hit.start);
    let mut parts = Vec::new();
    let mut now = start;
    for (index, hit) in ordered.iter().enumerate() {
        let next = ordered.get(index + 1).map_or(end, |after| after.start);
        if next <= hit.start {
            continue;
        }
        if hit.start > now {
            parts.push(Part::rest(now, hit.start - now));
        }
        let heard = hit.length.min(next - hit.start);
        parts.push(Part::struck(
            hit.start,
            next - hit.start,
            sound_of(&hit.notes, heard),
        ));
        now = next;
    }
    if now < end {
        parts.push(Part::rest(now, end - now));
    }
    parts
}

/// One note, or several struck together, heard for a length.
fn sound_of(notes: &[NoteSound], heard: Rational) -> Sound {
    let sound = match notes {
        [note] => Sound::Note(*note),
        _ => Sound::chord(notes.to_vec()),
    };
    lasting(&sound, heard)
}

#[cfg(test)]
mod tests;
