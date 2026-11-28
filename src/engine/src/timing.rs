// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes as they play (the Python engine/timing/timing.py, clip_ticks.py and sounding.py): when each starts and ends,
//! in whole notes from the clip's start, its MIDI number and velocity. This is where a degree finally becomes a note. A note
//! that glides into a different one runs on into it a little, and every note is cut at the clip's end.

use llamatron_math::Rational;
use llamatron_model::schema::generated::defaults::KEYSWITCH_VELOCITY;
use llamatron_model::schema::generated::midi::MAX_VELOCITY;
use llamatron_model::values::scale::Scale;
use llamatron_names::fill;
use llamatron_names::{file_format, words};
use llamatron_strings::errors;
use llamatron_strings::named;

use crate::clip::Clip;
use crate::error::{RenderError, Rendered};
use crate::sound::{scale_sound, NoteSound, Sound};
use crate::units::{HALF_STEPS_PER_OCTAVE, PERCENT};

/// A down-up strum turns every second chord.
const STRUMS_A_TURN: i64 = 2;
/// A minute's seconds, a second's microseconds and the quarter note's unit, by which a tempo in quarter notes a minute
/// becomes a MIDI file's microseconds a quarter note.
const SECONDS_A_MINUTE: f64 = 60.0;
const QUARTER_UNIT: f64 = 4.0;
/// How far a gliding note runs on into the next, a part of a whole note.
const GLIDE_OVERLAP_PARTS: i128 = 128;

/// A tempo in quarter notes a minute as a MIDI file sets it, microseconds a quarter note, worked out as mido's bpm2tempo
/// works it out, in its order, so that every export and import rounds alike.
pub fn microseconds_a_quarter(tempo: f64) -> i64 {
    (SECONDS_A_MINUTE * llamatron_names::midi::MICROSECONDS_A_SECOND / tempo * QUARTER_UNIT
        / QUARTER_UNIT)
        .round_ties_even() as i64
}

/// How far a gliding note runs on into the next.
fn glide_overlap() -> Rational {
    Rational::new(1, GLIDE_OVERLAP_PARTS)
}

/// How a finished clip strums its chords: its direction, the gap between two strings in whole notes at its scene's tempo, its
/// fade and loose timing as percentages, how many top notes an upstroke catches, the beat, the seed its loose timing draws
/// from, how far into its run the clip starts, and how many chords its track strummed earlier in the run.
#[derive(Clone, Debug, PartialEq)]
pub struct StrumPlan {
    pub direction: String,
    pub gap: Rational,
    pub fade: i64,
    pub loose_timing: i64,
    pub upstroke_count: Option<i64>,
    pub beat: Rational,
    pub seed: Option<i128>,
    pub offset: Rational,
    pub chords_before: i64,
}

impl StrumPlan {
    /// A chord's notes as the strum plays them: each with how much later it starts than the first and how far through the
    /// strum it is. Down is low to high and up high to low; by the beat is down on a beat and up between, down up alternates
    /// from the run's first chord; an upstroke that catches only the top strings leaves the rest out.
    fn strummed(
        &self,
        notes: &[(i64, NoteSound)],
        time: Rational,
        count: i64,
        place: usize,
    ) -> Vec<(NoteSound, Rational, Rational)> {
        let mut pitches: Vec<(i64, NoteSound)> = notes.to_vec();
        pitches.sort_by_key(|(midi, _)| *midi);
        let down = match self.direction.as_str() {
            file_format::StrumDirection::BY_THE_BEAT => {
                ((time + self.offset) / self.beat).is_whole()
            }
            file_format::StrumDirection::DOWN_UP => {
                (count + self.chords_before) % STRUMS_A_TURN == 0
            }
            other => other == words::DOWN,
        };
        if !down {
            pitches.reverse();
            if let Some(upstroke) = self.upstroke_count {
                pitches.truncate(upstroke as usize);
            }
        }
        let mut chooser = match self.seed {
            Some(seed) => {
                llamatron_math::PythonRandom::new(llamatron_math::Seed::Whole(seed + place as i128))
            }
            None => llamatron_math::PythonRandom::unseeded(),
        };
        let mut delay = Rational::ZERO;
        let last = (pitches.len() as i128 - 1).max(1);
        let mut result = Vec::new();
        for (string, (_, note)) in pitches.iter().enumerate() {
            if string > 0 {
                let mut loose = Rational::ZERO;
                if self.loose_timing != 0 {
                    let spread = self.loose_timing as f64;
                    loose = Rational::new(
                        chooser.uniform(-spread, spread).round_ties_even() as i128,
                        PERCENT,
                    );
                }
                delay = delay + self.gap * (Rational::whole(1) + loose);
            }
            result.push((
                *note,
                delay,
                Rational::new(string as i128 * self.fade as i128, last * PERCENT),
            ));
        }
        result
    }
}

/// A velocity made quieter by a share of itself, never below 1.
fn faded(velocity: i64, fading: Rational) -> i64 {
    if fading == Rational::ZERO {
        return velocity;
    }
    (Rational::whole(velocity as i128) * (Rational::whole(1) - fading))
        .round()
        .max(1) as i64
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteEvent {
    pub start: Rational,
    pub end: Rational,
    pub midi_number: i64,
    pub velocity: i64,
}

/// A clip's notes as NoteEvents, and the clip's total length.
pub fn timed_events(clip: &Clip, scale: Option<&Scale>) -> Rendered<(Vec<NoteEvent>, Rational)> {
    let positions = clip.resolved_sounds()?;
    let clip_length = match clip.length {
        Some(length) => length,
        None => positions
            .iter()
            .fold(Rational::ZERO, |total, position| total + position.place()),
    };
    let mut slots = Vec::new();
    let mut start = Rational::ZERO;
    for position in &positions {
        place(position, start, scale, &mut slots)?;
        start = start + position.place();
    }
    // A stable sort keeps positions that start together in the clip's order.
    slots.sort_by_key(|(start, _)| *start);
    let mut timed = Vec::new();
    let mut strummed = 0;
    for (place, (slot_start, notes)) in slots.iter().enumerate() {
        if notes.is_empty() {
            continue;
        }
        let following = slots
            .get(place + 1)
            .map(|(_, notes)| notes.as_slice())
            .unwrap_or(&[]);
        // The clip's groove moves each note's start and keeps its gate, so that a delayed note ends later too.
        let mut onset = match &clip.groove {
            Some(groove) => groove.moved(*slot_start),
            None => *slot_start,
        };
        // A clip's rushes and drags move its notes on top of the groove, never before the clip's start.
        if let Some(nudge) = &clip.nudge {
            onset = (onset + nudge.moved(*slot_start)).max(Rational::ZERO);
        }
        let ending = |note: &NoteSound| {
            let mut end = onset + note.length.unwrap_or(Rational::ZERO);
            if note.glide
                && !following.is_empty()
                && !following.iter().any(|(midi, _)| *midi == note.midi)
            {
                end = end + glide_overlap();
            }
            end.min(clip_length)
        };
        if let Some(strum) = clip.strum.as_ref().filter(|_| notes.len() > 1) {
            for (note, delay, fading) in strum.strummed(notes, *slot_start, strummed, place) {
                let (start, end) = ((onset + delay).min(clip_length), ending(&note));
                if end > start {
                    timed.push(NoteEvent {
                        start,
                        end,
                        midi_number: note.midi,
                        velocity: faded(note.velocity.unwrap_or(MAX_VELOCITY), fading),
                    });
                }
            }
            strummed += 1;
            continue;
        }
        let start = onset.min(clip_length);
        for (midi_number, note) in notes {
            let end = ending(note);
            if end > start {
                timed.push(NoteEvent {
                    start,
                    end,
                    midi_number: *midi_number,
                    velocity: note.velocity.unwrap_or(MAX_VELOCITY),
                });
            }
        }
    }
    // The notes a Hocket hands the clip move by its groove and its rushes and drags as its own do, keeping their length.
    if !clip.handed.is_empty() {
        for note in &clip.handed {
            let mut onset = match &clip.groove {
                Some(groove) => groove.moved(note.start),
                None => note.start,
            };
            if let Some(nudge) = &clip.nudge {
                onset = (onset + nudge.moved(note.start)).max(Rational::ZERO);
            }
            let (start, end) = (
                onset.min(clip_length),
                (onset + (note.end - note.start)).min(clip_length),
            );
            if end > start {
                timed.push(NoteEvent {
                    start,
                    end,
                    ..*note
                });
            }
        }
        timed.sort_by_key(|event| event.start);
    }
    Ok((timed, clip_length))
}

type Slot = (Rational, Vec<(i64, NoteSound)>);

/// Add the slots a position sounds from a start, everything a held sound holds included.
fn place(
    position: &Sound,
    start: Rational,
    scale: Option<&Scale>,
    slots: &mut Vec<Slot>,
) -> Rendered<()> {
    match position {
        Sound::Held { sound, .. } => place(sound, start, scale, slots),
        Sound::Phrase { parts, .. } => {
            let mut start = start;
            for part in parts {
                place(part, start, scale, slots)?;
                start = start + part.place();
            }
            Ok(())
        }
        other => {
            slots.push((start, sounding_notes(&settled(other, scale)?)));
            Ok(())
        }
    }
}

/// A degree as the note its scale plays; anything else as it is.
fn settled(position: &Sound, scale: Option<&Scale>) -> Rendered<Sound> {
    let Sound::Degree {
        length,
        number,
        octave,
        scale_notes,
        half_steps,
    } = position
    else {
        return Ok(position.clone());
    };
    let scale = scale.ok_or_else(|| {
        llamatron_strings::out_of_line(|| {
            RenderError::Refused(named(
                errors::ERR_DEGREE_NUMBER_NEEDS_SCALE,
                &[(fill::NUMBER, (number).to_string().into())],
            ))
        })
    })?;
    let note = scale_sound(
        scale,
        *number,
        *scale_notes,
        octave * HALF_STEPS_PER_OCTAVE + half_steps,
        *length,
        None,
        false,
    )
    .map_err(|problem| RenderError::Refused(problem.0))?;
    Ok(Sound::Note(note))
}

/// The notes one position sounds by MIDI number, in the order it holds them, keeping the longest of any pitch in the place of
/// its first.
fn sounding_notes(position: &Sound) -> Vec<(i64, NoteSound)> {
    match position {
        Sound::Note(note) => vec![(note.midi, *note)],
        Sound::Chord { notes, .. } => {
            let mut found: Vec<(i64, NoteSound)> = Vec::new();
            for note in notes {
                match found.iter_mut().find(|(midi, _)| *midi == note.midi) {
                    Some(kept) if kept.1.length < note.length => kept.1 = *note,
                    Some(_) => {}
                    None => found.push((note.midi, *note)),
                }
            }
            found
        }
        _ => Vec::new(),
    }
}

/// The keyswitch notes a clip sends as NoteEvents, in time order, for the exports and the playback that reach a plugin.
///
/// Each moves with the note it belongs to, by the clip's groove and its rushes and drags, keeps its length, starts earlier
/// by the clip's keyswitch lead where the instrument has one, never before the clip, and is cut at the clip's end, or where
/// the same keyswitch starts again. Its velocity is always the same. They are kept apart from timed_events, so that nothing
/// that reads a clip's music, a grab, a Hocket, Scene View or a visualizer, ever meets one.
pub fn keyswitch_events(clip: &Clip, clip_length: Rational) -> Vec<NoteEvent> {
    let mut events = Vec::new();
    for note in &clip.keyswitches {
        let mut onset = match &clip.groove {
            Some(groove) => groove.moved(note.start),
            None => note.start,
        };
        if let Some(nudge) = &clip.nudge {
            onset = (onset + nudge.moved(note.start)).max(Rational::ZERO);
        }
        let end = (onset + (note.end - note.start)).min(clip_length);
        let sent = match clip.keyswitch_lead {
            Some(lead) => (onset - lead).max(Rational::ZERO),
            None => onset,
        };
        let start = sent.min(clip_length);
        if end > start {
            events.push(NoteEvent {
                start,
                end,
                midi_number: note.midi_number,
                velocity: KEYSWITCH_VELOCITY,
            });
        }
    }
    // A stable sort keeps keyswitches that start together in the clip's order.
    events.sort_by_key(|event| event.start);
    without_overlaps(events)
}

/// Keyswitch notes in time order with each cut where the same note starts again, as a lead can make it, so that the
/// earlier one's end never silences the later.
fn without_overlaps(mut events: Vec<NoteEvent>) -> Vec<NoteEvent> {
    let mut last: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
    for place in 0..events.len() {
        let event = events[place];
        if let Some(before) = last.get(&event.midi_number).copied() {
            if events[before].end > event.start {
                events[before].end = event.start;
            }
        }
        last.insert(event.midi_number, place);
    }
    events.retain(|event| event.end > event.start);
    events
}
