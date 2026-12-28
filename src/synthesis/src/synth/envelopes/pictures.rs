// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The picture of every envelope: its level over one note, whose key is down until the level has settled and then up
//! until the envelope is silent, each point from the function that the voice calls for each sample.

use llamatron_core::data::Data;

use super::{compiled, text, CompiledEnvelope, EnvelopeMemory, NoteTime, StruckNote, SILENT};
use crate::dsp::smoother::SETTLED;
use crate::pictures::movement::{Follows, NoteLevels};
use crate::pictures::text::MSG_ONLY_CURVE;
use crate::pictures::{
    DrawFunction, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry, PictureInputs,
    PictureRoom, PointsSource, CURVE_POINTS,
};

/// The change of level too small to see, under which an envelope has settled or fallen silent.
const SEEN_CHANGE: f64 = 0.002;
/// The times that a stage's end is looked for at: this many, each a little longer than the last, between these ends in
/// seconds, past the slowest attack, hold and decay together.
const LOOKED_TIMES: usize = 240;
const FIRST_LOOK: f64 = 0.000_5;
const LAST_LOOK: f64 = 60.0;
/// How long an envelope that never settles is drawn with its key down, in seconds.
const UNSETTLED_SECONDS: f64 = 2.0;
/// How long the key stays down once the level has settled, as a share of the time it took, and at least, in seconds.
const SETTLED_SHARE: f64 = 0.25;
const LEAST_SETTLED: f64 = 0.02;
/// How many of the picture's points are close together after the key goes down, and as many after it goes up, where a
/// quick rise or fall would pass between two even points.
const CLOSE_POINTS: usize = 40;

/// The picture of an envelope that an accent does not move: one note, struck as hard as a note can be.
pub(crate) const fn note(moved_by: MovedBy) -> PictureEntry {
    entry(moved_by, |inputs| {
        level_picture(&compiled(inputs.part), &[(MSG_ONLY_CURVE, StruckNote::FULL)])
    })
}

/// The picture of an envelope that an accent moves: a note too soft to be accented by its velocity, and an accented
/// one.
pub(crate) const fn plain_and_accented_notes(moved_by: MovedBy) -> PictureEntry {
    entry(moved_by, |inputs| {
        let plain = StruckNote { velocity: 0.0, ..StruckNote::FULL };
        let notes = [
            (text::MSG_PLAIN_NOTE, plain),
            (text::MSG_ACCENTED_NOTE, StruckNote { accent: true, ..plain }),
        ];
        level_picture(&compiled(inputs.part), &notes)
    })
}

const fn entry(moved_by: MovedBy, draw: fn(&PictureInputs<'_>) -> Picture) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_LEVEL_PICTURE,
        source: PointsSource::Formula,
        moved_by,
        room: PictureRoom::Tile,
        draw: DrawFunction::Curves(draw),
    }
}

impl StruckNote {
    /// A note struck as hard as a note can be, unaccented, as the voice's clock starts.
    const FULL: StruckNote = StruckNote { velocity: 1.0, accent: false, seconds: 0.0 };
}

/// When a drawn note's key goes up and when its envelope has fallen silent, in seconds from its start.
#[derive(Clone, Copy)]
struct DrawnNote {
    released: f64,
    silent: f64,
}

/// The levels of some notes of an envelope, each under its name, over the times of the first.
fn level_picture(envelope: &CompiledEnvelope, notes: &[(&'static str, StruckNote)]) -> Picture {
    let drawn = DrawnNote::of(envelope, notes[0].1);
    let times = drawn.times();
    let curves: Vec<PictureCurve> = notes
        .iter()
        .map(|(label, note)| PictureCurve::line(label, levels(envelope, *note, drawn, &times)))
        .collect();
    let points = curves.iter().flat_map(|curve| &curve.points);
    let highest = points.map(|(_, level)| *level).fold(1.0, f64::max);
    let own = NoteLevels { key_up: drawn.released, levels: curves[0].points.clone() };
    Picture::new(PictureAxis::time(drawn.silent), PictureAxis::level(0.0, highest), curves)
        .following(Follows::Level(own))
}

/// The levels of an envelope at a number of moments evenly over the note that it is drawn by.
pub(crate) fn drawn_levels(envelope: &Data, count: usize) -> NoteLevels {
    let envelope = compiled(envelope);
    let drawn = DrawnNote::of(&envelope, StruckNote::FULL);
    let times: Vec<f64> = PictureAxis::time(drawn.silent).places(count).collect();
    NoteLevels {
        key_up: drawn.released,
        levels: levels(&envelope, StruckNote::FULL, drawn, &times),
    }
}

/// An envelope's level at each of some times into a note.
fn levels(
    envelope: &CompiledEnvelope,
    note: StruckNote,
    drawn: DrawnNote,
    times: &[f64],
) -> Vec<(f64, f64)> {
    let mut state = envelope.start(&mut EnvelopeMemory::default(), note);
    let level = |age: &f64| {
        let released = (*age >= drawn.released).then_some(drawn.released);
        (*age, envelope.level(&mut state, NoteTime { age: *age, released }, SETTLED))
    };
    times.iter().map(level).collect()
}

impl DrawnNote {
    /// The times of a note of an envelope: its key down until the level has settled and a little longer, then up until
    /// the envelope is silent; the note ends with its key down where the envelope falls silent by itself.
    fn of(envelope: &CompiledEnvelope, note: StruckNote) -> DrawnNote {
        let mut state = envelope.start(&mut EnvelopeMemory::default(), note);
        let mut level_at = |age: f64, released: Option<f64>| {
            let level = envelope.level(&mut state, NoteTime { age, released }, SETTLED);
            (level, state.done)
        };
        let held: Vec<(f64, f64)> =
            looked_times().map(|age| (age, level_at(age, None).0)).collect();
        let settled = settling_time(&held).unwrap_or(UNSETTLED_SECONDS);
        if held.last().is_some_and(|(_, level)| *level < SILENT) {
            return DrawnNote { released: settled, silent: settled };
        }
        let released = settled + (settled * SETTLED_SHARE).max(LEAST_SETTLED);
        // The envelope remembers the level that it was released at from the first level asked for after it.
        level_at(released, Some(released));
        let silent = looked_times()
            .find(|since| {
                let (level, is_done) = level_at(released + since, Some(released));
                is_done || level < SEEN_CHANGE
            })
            .unwrap_or(LAST_LOOK);
        DrawnNote { released, silent: released + silent }
    }

    /// The times that the note's level is drawn at: evenly over the note, and closer together after its key goes down
    /// and after it goes up.
    fn times(&self) -> Vec<f64> {
        let close = |from: f64, to: f64| {
            let length = (to - from).max(FIRST_LOOK);
            let steps = (length / FIRST_LOOK).ln() / CLOSE_POINTS as f64;
            (0..CLOSE_POINTS).map(move |place| from + FIRST_LOOK * (steps * place as f64).exp())
        };
        let even = PictureAxis::time(self.silent);
        let mut times: Vec<f64> = even.places(CURVE_POINTS - 2 * CLOSE_POINTS - 1).collect();
        times.push(self.released);
        times.extend(close(0.0, self.released));
        times.extend(close(self.released, self.silent));
        times.retain(|time| *time <= self.silent);
        times.sort_unstable_by(f64::total_cmp);
        times
    }
}

/// The times into a stage that its end is looked for at, each a little longer than the last.
fn looked_times() -> impl Iterator<Item = f64> {
    let steps = (LAST_LOOK / FIRST_LOOK).ln() / (LOOKED_TIMES - 1) as f64;
    (0..LOOKED_TIMES).map(move |place| FIRST_LOOK * (steps * place as f64).exp())
}

/// The first of some levels' times from which no level differs from the last by a change that can be seen; None where
/// the level still changes at the end.
fn settling_time(levels: &[(f64, f64)]) -> Option<f64> {
    let (_, last) = levels.last()?;
    let unsettled = levels.iter().rposition(|(_, level)| (level - last).abs() > SEEN_CHANGE);
    let place = unsettled.map_or(0, |place| place + 1);
    (place + 1 < levels.len()).then(|| levels[place].0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{around, RATE};
    use crate::registry::Registered;
    use crate::synth::envelopes::REGISTRY;
    use crate::synth::testing::part_of;

    /// Every envelope's drawn levels are the ones that a voice hears when it plays the drawn note a sample at a time.
    #[test]
    fn every_envelope_is_drawn_as_a_voice_plays_it() {
        let nearest = 0.02;
        for entry in REGISTRY.iter().filter(|entry| entry.part.is_some()) {
            let envelope = compiled(&part_of(entry.name(), &[]));
            let drawn = DrawnNote::of(&envelope, StruckNote::FULL);
            let points = levels(&envelope, StruckNote::FULL, drawn, &drawn.times());
            let mut state = envelope.start(&mut EnvelopeMemory::default(), StruckNote::FULL);
            let samples = (drawn.silent * RATE) as usize;
            let played: Vec<f64> = (0..samples)
                .map(|place| {
                    let age = place as f64 / RATE;
                    let released = (age >= drawn.released).then_some(drawn.released);
                    envelope.level(&mut state, NoteTime { age, released }, SETTLED)
                })
                .collect();
            for (time, level) in points {
                let place = ((time * RATE) as usize).min(samples - 1);
                let nearby = around(&played, place, 1).iter().map(|played| (played - level).abs());
                let distance = nearby.fold(f64::INFINITY, f64::min);
                assert!(distance < nearest, "{} at {time}: {distance}", entry.name());
            }
        }
    }

    /// Every envelope's note ends in silence, so that no fall is cut off by the picture's edge.
    #[test]
    fn every_drawn_note_ends_in_silence() {
        let silent = 0.01;
        for entry in REGISTRY.iter().filter(|entry| entry.part.is_some()) {
            let part = part_of(entry.name(), &[]);
            for picture in entry.pictures.entries() {
                let drawn = picture.pictures(&PictureInputs::testing(&part)).remove(0).picture;
                let last = drawn.curves[0].points.last().expect("a last point").1;
                assert!(last < silent, "{} ends at {last}", entry.name());
            }
        }
    }
}
