// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's notes as they play: when each starts and ends,
//! in whole notes from the clip's start, its MIDI number and velocity, and the line of Words it says. A note that glides into a different one runs on into it a little, and every note is cut where its pitch starts again and at the clip's end. On an instrument that plays in lanes each note then has its place in one.

use llamatron_math::Rational;
use llamatron_midi::midi_file;
use llamatron_model::objects::choices::guitar::StrumDirection;
use llamatron_model::objects::pattern::note_ends::{end_at_next_starts, EndedNote};
use llamatron_synthesis::synth::note_details::{NoteDetails, NoteToPlace};
use llamatron_synthesis::synth::oscillators::NotePlacer;

use crate::clip::{Clip, FinishedClip, Glides};
use crate::error::Rendered;
use crate::positions::total_length;
use crate::sound::{visit_played, NoteGlide, NoteSound, Playable};
use crate::units::{PERCENT, SECONDS_A_MINUTE};

/// The velocity a keyswitch's note is sent at.
const KEYSWITCH_VELOCITY: i64 = 100;

/// A down-up strum turns every second chord.
const STRUMS_A_TURN: i64 = 2;
const QUARTER_UNIT: f64 = 4.0;
/// How far a gliding note runs on into the next, a part of a whole note.
const GLIDE_OVERLAP_PARTS: i128 = 128;

/// A tempo in quarter notes a minute as a MIDI file sets it, microseconds a quarter note, worked out as mido's bpm2tempo
/// works it out, in its order, so that every export and import rounds alike.
pub fn microseconds_a_quarter(tempo: f64) -> i64 {
    (SECONDS_A_MINUTE * midi_file::MICROSECONDS_A_SECOND / tempo * QUARTER_UNIT / QUARTER_UNIT)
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
pub(crate) struct StrumPlan {
    pub(crate) direction: StrumDirection,
    pub(crate) gap: Rational,
    pub(crate) fade: i64,
    pub(crate) loose_timing: i64,
    pub(crate) upstroke_count: Option<i64>,
    pub(crate) beat: Rational,
    pub(crate) seed: Option<i128>,
    pub(crate) offset: Rational,
    pub(crate) chords_before: i64,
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
        let StrummedChord { notes, time, count, place } = chord;
        let mut pitches: Vec<(i64, NoteSound)> = notes.to_vec();
        pitches.sort_by_key(|(midi, _)| *midi);
        let down = match self.direction {
            StrumDirection::ByTheBeat => ((time + self.offset) / self.beat).is_whole(),
            StrumDirection::DownUp => (count + self.chords_before) % STRUMS_A_TURN == 0,
            StrumDirection::Down => true,
            StrumDirection::Up => false,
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
    (Rational::whole(velocity as i128) * (Rational::whole(1) - fading)).round().max(1) as i64
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteEvent {
    pub start: Rational,
    pub end: Rational,
    /// Where it starts as written, before a groove, a loose timing or a strum moves it.
    pub written: Rational,
    pub midi_number: i64,
    pub velocity: i64,
    /// What it carries to a built-in synth: its marks, or for a note that says a line of Words (`said_lines::line_notes`),
    /// the line; nothing for a keyswitch.
    pub details: NoteDetails,
}

impl EndedNote for NoteEvent {
    fn pitch(&self) -> i64 {
        self.midi_number
    }

    fn start(&self) -> Rational {
        self.start
    }

    fn end_mut(&mut self) -> &mut Rational {
        &mut self.end
    }
}

/// A clip's notes as NoteEvents, its own and those a Hocket hands it, in time order, each ending by the time its pitch
/// starts again, and the clip's total length.
pub fn timed_events(clip: &FinishedClip) -> Rendered<(Vec<NoteEvent>, Rational)> {
    let positions = clip.resolved_sounds()?;
    let clip_length = clip.length.unwrap_or_else(|| total_length(&positions));
    let slots = slots_of(&positions);
    let mut timed = timed_slots(clip, &slots, clip_length);
    timed.extend(timed_handed(clip, clip_length));
    let mut events = without_overlaps(timed);
    if let Some(placer) = &clip.timing.placer {
        place_events(placer, &mut events);
    }
    Ok((events, clip_length))
}

/// A clip's timed notes each given the place in a lane its instrument chooses, where it has none yet.
fn place_events(placer: &NotePlacer, events: &mut [NoteEvent]) {
    let to_place = |event: &NoteEvent| NoteToPlace {
        start: event.start,
        end: event.end,
        written: event.written,
        pitch: event.midi_number,
        marks: event.details.marks,
        stays: None,
    };
    let mut notes: Vec<NoteToPlace> = events.iter().map(to_place).collect();
    placer.place(&mut notes);
    for (event, note) in events.iter_mut().zip(notes) {
        event.details.marks = note.marks;
    }
}

/// Where a clip's notes start as written, before any timing moves them, in order, notes starting together counted
/// once.
pub(crate) fn note_starts(clip: &Clip) -> Rendered<Vec<Rational>> {
    let positions = clip.resolved_sounds()?;
    let sounding = slots_of(&positions).into_iter().filter(|(_, notes)| !notes.is_empty());
    let mut starts: Vec<Rational> = sounding.map(|(start, _)| start).collect();
    starts.dedup();
    Ok(starts)
}

/// The slots a clip's sounds make, each a start and the notes that sound there, in time order; a stable sort keeps
/// positions that start together in the clip's order.
fn slots_of(positions: &[Playable]) -> Vec<OnsetNotes> {
    let mut slots = Vec::new();
    visit_played(positions, Rational::ZERO, &mut |start, position| {
        slots.push((start, sounding_notes(position)));
    });
    slots.sort_by_key(|(start, _)| *start);
    slots
}

/// A clip's own notes as NoteEvents, each moved by the clip's onset, strummed where the clip strums, and held within
/// the clip, a glided note overlapping a different note that follows.
fn timed_slots(clip: &FinishedClip, slots: &[OnsetNotes], clip_length: Rational) -> Vec<NoteEvent> {
    let mut timed = Vec::new();
    let mut strummed = 0;
    for (place, (slot_start, notes)) in slots.iter().enumerate() {
        if notes.is_empty() {
            continue;
        }
        let heard = SlotPlace {
            onset: clip.timing.onset_at(*slot_start),
            following: slots.get(place + 1).map_or(&[], |(_, notes)| notes.as_slice()),
            clip_length,
            glides: clip.timing.glides,
        };
        if let Some(strum) = clip.timing.strum.as_ref().filter(|_| notes.len() > 1) {
            let chord = StrummedChord { notes, time: *slot_start, count: strummed, place };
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
                    written: *slot_start,
                    midi_number: *midi_number,
                    velocity: note.velocity,
                    details: note.marks.into(),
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
        note.glide == NoteGlide::IntoNext && self.glides == Glides::Played && into_another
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
            written: chord.time,
            midi_number: note.midi,
            velocity: faded(note.velocity, fading),
            details: note.marks.into(),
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
            timed.push(NoteEvent { start, end, ..*note });
        }
    }
    timed
}

type OnsetNotes = (Rational, Vec<(i64, NoteSound)>);

/// The notes one position sounds by MIDI number, in the order it holds them, keeping the longest of any pitch in the place of
/// its first.
fn sounding_notes(position: &Playable) -> Vec<(i64, NoteSound)> {
    match position {
        Playable::Note(note) => vec![(note.midi, *note)],
        Playable::Chord { notes, .. } => {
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
/// that reads a clip's music, a grab, a Hocket or Scene View, ever meets one.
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
                written: note.start,
                midi_number: note.midi_number,
                velocity: KEYSWITCH_VELOCITY,
                details: NoteDetails::default(),
            });
        }
    }
    without_overlaps(events)
}

/// Notes in time order, each cut where its pitch starts again, as a groove, a long gate or a keyswitch's lead can make
/// it, since a note's end is sent by its pitch and would silence the later one. A stable sort leaves notes that start
/// together in the clip's order.
fn without_overlaps(mut events: Vec<NoteEvent>) -> Vec<NoteEvent> {
    events.sort_by_key(|event| event.start);
    let mut sounding = longest_starting_together(&events);
    end_at_next_starts(&mut sounding);
    sounding
}

/// Notes in time order, of those of a pitch that start together only the longest, in the place of the first.
fn longest_starting_together(events: &[NoteEvent]) -> Vec<NoteEvent> {
    let mut found: Vec<NoteEvent> = Vec::new();
    for event in events {
        let same = found
            .iter_mut()
            .rev()
            .take_while(|before| before.start == event.start)
            .find(|before| before.midi_number == event.midi_number);
        match same {
            Some(before) if before.end < event.end => *before = *event,
            Some(_) => {}
            None => found.push(*event),
        }
    }
    found
}
