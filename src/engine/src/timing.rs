// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes as they play: when each starts and ends,
//! in whole notes from the clip's start, its MIDI number and velocity. This is where a degree finally becomes a note. A note
//! that glides into a different one runs on into it a little, and every note is cut at the clip's end.

use llamatron_math::Rational;
use llamatron_model::schema::tables::defaults::KEYSWITCH_VELOCITY;
use llamatron_model::values::scale::Scale;
use llamatron_names::midi::MAX_VELOCITY;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::errors;

use crate::clip::{FinishedClip, Glides};
use crate::error::{refused, RenderError, Rendered};
use crate::sound::{scale_sound, NoteSound, Sound};
use crate::units::{PERCENT, SECONDS_A_MINUTE};

/// A down-up strum turns every second chord.
const STRUMS_A_TURN: i64 = 2;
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

/// A chord a strum plays: its notes with their MIDI numbers, when it starts, how many chords the run has strummed
/// before it, and its place among the clip's steps, which seeds its loose timing.
#[derive(Clone, Copy)]
struct StrummedChord<'n> {
    notes: &'n [(i64, NoteSound)],
    time: Rational,
    count: i64,
    place: usize,
}

impl StrumPlan {
    /// A chord's notes as the strum plays them: each with how much later it starts than the first and how far through the
    /// strum it is. Down is low to high and up high to low; by the beat is down on a beat and up between, down up alternates
    /// from the run's first chord; an upstroke that catches only the top strings leaves the rest out.
    fn strummed(&self, chord: StrummedChord<'_>) -> Vec<(NoteSound, Rational, Rational)> {
        let StrummedChord {
            notes,
            time,
            count,
            place,
        } = chord;
        let mut pitches: Vec<(i64, NoteSound)> = notes.to_vec();
        pitches.sort_by_key(|(midi, _)| *midi);
        let down = match self.direction.as_str() {
            file_format::StrumDirection::BY_THE_BEAT => {
                ((time + self.offset) / self.beat).is_whole()
            }
            file_format::StrumDirection::DOWN_UP => {
                (count + self.chords_before) % STRUMS_A_TURN == 0
            }
            other => other == generator_names::DOWN,
        };
        if !down {
            pitches.reverse();
            if let Some(upstroke) = self.upstroke_count {
                pitches.truncate(upstroke as usize);
            }
        }
        let mut chooser = match self.seed {
            Some(seed) => llamatron_math::MersenneTwister::new(llamatron_math::Seed::Whole(
                seed + place as i128,
            )),
            None => llamatron_math::MersenneTwister::unseeded(),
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
pub fn timed_events(
    clip: &FinishedClip,
    scale: Option<&Scale>,
) -> Rendered<(Vec<NoteEvent>, Rational)> {
    let positions = clip.resolved_sounds()?;
    let clip_length = match clip.length {
        Some(length) => length,
        None => positions
            .iter()
            .fold(Rational::ZERO, |total, position| total + position.place()),
    };
    let slots = slots_of(&positions, scale)?;
    let mut timed = timed_slots(clip, &slots, clip_length);
    if !clip.timing.handed.is_empty() {
        timed.extend(timed_handed(clip, clip_length));
        timed.sort_by_key(|event| event.start);
    }
    Ok((timed, clip_length))
}

/// The slots a clip's sounds make, each a start and the notes that sound there, in time order; a stable sort keeps
/// positions that start together in the clip's order.
fn slots_of(positions: &[Sound], scale: Option<&Scale>) -> Rendered<Vec<Slot>> {
    let mut slots = Vec::new();
    let mut start = Rational::ZERO;
    for position in positions {
        place(position, start, scale, &mut slots)?;
        start = start + position.place();
    }
    slots.sort_by_key(|(start, _)| *start);
    Ok(slots)
}

/// A clip's own notes as NoteEvents, each moved by the clip's onset, strummed where the clip strums, and held within
/// the clip, a glided note overlapping a different note that follows.
fn timed_slots(clip: &FinishedClip, slots: &[Slot], clip_length: Rational) -> Vec<NoteEvent> {
    let mut timed = Vec::new();
    let mut strummed = 0;
    for (place, (slot_start, notes)) in slots.iter().enumerate() {
        if notes.is_empty() {
            continue;
        }
        let heard = SlotPlace {
            onset: clip.timing.onset_at(*slot_start),
            following: slots
                .get(place + 1)
                .map_or(&[], |(_, notes)| notes.as_slice()),
            clip_length,
            glides: clip.timing.glides,
        };
        if let Some(strum) = clip.timing.strum.as_ref().filter(|_| notes.len() > 1) {
            let chord = StrummedChord {
                notes,
                time: *slot_start,
                count: strummed,
                place,
            };
            timed.extend(strummed_events(strum, chord, &heard));
            strummed += 1;
            continue;
        }
        let start = heard.onset.min(clip_length);
        for (midi_number, note) in notes {
            let end = heard.end_of(note);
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
    timed
}

/// Where one slot's notes are heard: its onset, the notes of the slot after it, the clip's length and whether the
/// clip's glides play.
struct SlotPlace<'n> {
    onset: Rational,
    following: &'n [(i64, NoteSound)],
    clip_length: Rational,
    glides: Glides,
}

impl SlotPlace<'_> {
    /// Where a note ends: its length after the onset, running on into the next note where it glides, held within the
    /// clip.
    fn end_of(&self, note: &NoteSound) -> Rational {
        let mut end = self.onset + note.length.unwrap_or(Rational::ZERO);
        if self.runs_on(note) {
            end = end + glide_overlap();
        }
        end.min(self.clip_length)
    }

    /// Whether a note runs on into the slot after it: it glides, the clip plays glides, and a different note follows.
    fn runs_on(&self, note: &NoteSound) -> bool {
        let into_another = !self.following.is_empty()
            && !self.following.iter().any(|(midi, _)| *midi == note.midi);
        note.glide && self.glides == Glides::Played && into_another
    }
}

/// A strummed chord's notes as they sound, each delayed and faded through the strum, leaving out any held for nothing.
fn strummed_events(
    strum: &StrumPlan,
    chord: StrummedChord<'_>,
    heard: &SlotPlace<'_>,
) -> Vec<NoteEvent> {
    let mut events = Vec::new();
    for (note, delay, fading) in strum.strummed(chord) {
        let event = NoteEvent {
            start: (heard.onset + delay).min(heard.clip_length),
            end: heard.end_of(&note),
            midi_number: note.midi,
            velocity: faded(note.velocity.unwrap_or(MAX_VELOCITY), fading),
        };
        if event.end > event.start {
            events.push(event);
        }
    }
    events
}

/// The notes a Hocket hands the clip, moved by the clip's onset as its own are, keeping their length, held within the
/// clip.
fn timed_handed(clip: &FinishedClip, clip_length: Rational) -> Vec<NoteEvent> {
    let mut timed = Vec::new();
    for note in &clip.timing.handed {
        let onset = clip.timing.onset_at(note.start);
        let start = onset.min(clip_length);
        let end = (onset + (note.end - note.start)).min(clip_length);
        if end > start {
            timed.push(NoteEvent {
                start,
                end,
                ..*note
            });
        }
    }
    timed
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
            slots.push((start, sounding_notes(&resolve_degree(other, scale)?)));
            Ok(())
        }
    }
}

/// The note a degree plays in its scale, keeping the degree's length, and nothing for a sound that is no degree.
/// Refused where the degree has no scale, or its note is outside the MIDI range.
pub fn degree_note(sound: &Sound, scale: Option<&Scale>) -> Rendered<Option<NoteSound>> {
    let Sound::Degree {
        length,
        number,
        octave,
        scale_notes,
        half_steps,
    } = sound
    else {
        return Ok(None);
    };
    let Some(scale) = scale else {
        return Err(refused(
            errors::ERR_DEGREE_NUMBER_NEEDS_SCALE,
            &[(fill::NUMBER, &number)],
        ));
    };
    let moved = octave * HALF_STEPS_PER_OCTAVE + half_steps;
    let velocity = None;
    let glide = false;
    let note = scale_sound(
        scale,
        *number,
        *scale_notes,
        moved,
        *length,
        velocity,
        glide,
    )
    .map_err(|problem| RenderError::Refused(problem.0))?;
    Ok(Some(note))
}

/// A degree as the note its scale plays; anything else as it is.
fn resolve_degree(position: &Sound, scale: Option<&Scale>) -> Rendered<Sound> {
    match degree_note(position, scale)? {
        Some(note) => Ok(Sound::Note(note)),
        None => Ok(position.clone()),
    }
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

/// The keyswitch notes a clip sends as NoteEvents, in time order, for the exports and the playback that reach an instrument plugin.
///
/// Each moves with the note it belongs to, by the clip's groove and its rushes and drags, keeps its length, starts earlier
/// by the clip's keyswitch lead where the instrument has one, never before the clip, and is cut at the clip's end, or where
/// the same keyswitch starts again. Its velocity is always the same. They are kept apart from timed_events, so that nothing
/// that reads a clip's music, a grab, a Hocket, Scene View or a visualizer, ever meets one.
pub fn keyswitch_events(clip: &FinishedClip, clip_length: Rational) -> Vec<NoteEvent> {
    let mut events = Vec::new();
    for note in &clip.keyswitches {
        let onset = clip.timing.onset_at(note.start);
        let end = (onset + (note.end - note.start)).min(clip_length);
        let sent = match clip.timing.keyswitch_lead {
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
