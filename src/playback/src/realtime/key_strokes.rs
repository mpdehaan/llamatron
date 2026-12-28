// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the hand that plays an instrument's lanes moves from key to key of a MIDI keyboard: which way it plucks each key,
//! which keys, pressed nearly together, are the strings of one strum, and which key each lane last played.

use llamatron_model::objects::ids::TrackId;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, PickStroke};
use llamatron_synthesis::synth::oscillators::guitar::strokes::JoiningKey;

use crate::realtime::keys::KeyEngine;

/// How long after the last key a key goes on with its line, plucked with the other stroke, in seconds; a later one
/// starts with a downstroke.
const ALTERNATE_SECONDS: f64 = 0.3;
/// How long after the first key of a strum a key still joins it, in seconds.
const STRUM_WINDOW: f64 = 0.05;

/// Where and when a key is pressed: the engine and the track its note goes to, and the engine's time, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeyMoment {
    pub(crate) engine: KeyEngine,
    pub(crate) track: TrackId,
    pub(crate) seconds: f64,
}

/// The last strum of the keys on one engine's track: its stroke, when its first key was pressed and in which lane, when
/// its last key was pressed, and how many it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeyStrum {
    engine: KeyEngine,
    track: TrackId,
    stroke: PickStroke,
    first_seconds: f64,
    first_lane: usize,
    last_seconds: f64,
    keys: usize,
}

/// Where a key is in its strum: when the first key of the strum was pressed, in seconds, and how many were before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StrumOrder {
    pub(crate) started: f64,
    pub(crate) keys_before: usize,
}

impl KeyStrum {
    /// The same strum with its first key in another lane.
    pub(crate) fn with_first_lane(self, first_lane: usize) -> KeyStrum {
        KeyStrum { first_lane, ..self }
    }

    /// The lane of its first key.
    pub(crate) fn first_lane(&self) -> usize {
        self.first_lane
    }

    /// One of its keys in a lane, pressed at a moment after so many others, as the hand that strums it reaches it.
    pub(crate) fn joining_key(
        &self,
        moment: &KeyMoment,
        keys_before: usize,
        lane: usize,
    ) -> JoiningKey {
        JoiningKey {
            strings_apart: lane.abs_diff(self.first_lane),
            keys_before,
            since_first: moment.seconds - self.first_seconds,
        }
    }
}

/// Whether a moment is no more than some seconds after another, and not before it.
fn is_within(seconds: f64, moment: f64, before: f64) -> bool {
    (0.0..seconds).contains(&(moment - before))
}

/// A key as it was pressed: when and on which track, when the first key of its strum was, the lane it plays, its note and
/// the note's marks; and when it was let go, once it has been, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LaneKey {
    pub(crate) moment: KeyMoment,
    pub(crate) strum_started: f64,
    pub(crate) lane: usize,
    pub(crate) note: u8,
    pub(crate) marks: NoteMarks,
    pub(crate) released: Option<f64>,
}

/// The last strum of the keys on every track they have played, and the last key of each of its lanes.
#[derive(Clone, Debug, Default)]
pub(crate) struct KeyStrokes {
    strums: Vec<KeyStrum>,
    lane_keys: Vec<LaneKey>,
}

impl KeyStrokes {
    /// The last strum on a moment's track.
    fn last(&self, moment: &KeyMoment) -> Option<&KeyStrum> {
        self.strums.iter().find(|last| last.engine == moment.engine && last.track == moment.track)
    }

    /// The strum that a key pressed at a moment joins, where it does.
    pub(crate) fn joined(&self, moment: &KeyMoment) -> Option<&KeyStrum> {
        let is_joined =
            |last: &&KeyStrum| is_within(STRUM_WINDOW, moment.seconds, last.first_seconds);
        self.last(moment).filter(is_joined)
    }

    /// Where a key pressed at a moment is in its strum: the next of the one it joins, or the first of one that starts
    /// with it.
    pub(crate) fn strum_order(&self, moment: &KeyMoment) -> StrumOrder {
        self.joined(moment).map_or(
            StrumOrder { started: moment.seconds, keys_before: 0 },
            |strum| StrumOrder { started: strum.first_seconds, keys_before: strum.keys },
        )
    }

    /// The stroke a key pressed at a moment is plucked with: its strum's; else up soon after a downstroke, and down.
    pub(crate) fn stroke_at(&self, moment: &KeyMoment) -> PickStroke {
        if let Some(joined) = self.joined(moment) {
            return joined.stroke;
        }
        let follows_down = self.last(moment).is_some_and(|last| {
            last.stroke == PickStroke::Down
                && is_within(ALTERNATE_SECONDS, moment.seconds, last.last_seconds)
        });
        if follows_down {
            PickStroke::Up
        } else {
            PickStroke::Down
        }
    }

    /// The last key pressed in each lane of a moment's track, where that was so shortly before the moment that a key
    /// pressed then goes on with its line, in the order they were pressed.
    pub(crate) fn recent(&self, moment: &KeyMoment) -> impl Iterator<Item = &LaneKey> {
        let KeyMoment { engine, track, seconds } = *moment;
        self.lane_keys.iter().filter(move |last| {
            last.moment.engine == engine
                && last.moment.track == track
                && is_within(ALTERNATE_SECONDS, seconds, last.moment.seconds)
        })
    }

    /// Note a key as pressed at a moment in a lane, the last of that lane: one more of the strum it joins, or the first
    /// of one with a stroke.
    pub(crate) fn press(&mut self, key: LaneKey) {
        let LaneKey { moment, lane, .. } = key;
        let joined = self.joined(&moment).copied();
        let stroke = self.stroke_at(&moment);
        let KeyMoment { engine, track, seconds } = moment;
        self.lane_keys.retain(|last| {
            last.lane != lane || last.moment.engine != engine || last.moment.track != track
        });
        self.lane_keys.push(key);
        self.strums.retain(|last| last.engine != engine || last.track != track);
        self.strums.push(match joined {
            Some(strum) => KeyStrum { last_seconds: seconds, keys: strum.keys + 1, ..strum },
            None => KeyStrum {
                engine,
                track,
                stroke,
                first_seconds: seconds,
                first_lane: lane,
                last_seconds: seconds,
                keys: 1,
            },
        });
    }

    /// Note keys, each pressed at its moment, as moved to the lanes of their new marks, the last key of each: every one of
    /// them before any other key of those lanes is forgotten, since two may change places.
    pub(crate) fn move_keys(&mut self, moved: &[(KeyMoment, u8, NoteMarks)]) {
        let is_of = |key: &LaneKey, (moment, note, _): &(KeyMoment, u8, NoteMarks)| {
            key.moment == *moment && key.note == *note
        };
        for key in &mut self.lane_keys {
            let Some((.., marks)) = moved.iter().find(|one| is_of(key, one)) else { continue };
            let Some(place) = marks.style.place else { continue };
            (key.lane, key.marks) = (place.lane(), *marks);
        }
        for one @ (moment, _, marks) in moved {
            let Some(lane) = marks.style.place.map(LanePlace::lane) else { continue };
            self.lane_keys.retain(|key| {
                let is_on_track =
                    key.moment.engine == moment.engine && key.moment.track == moment.track;
                !(is_on_track && key.lane == lane) || is_of(key, one)
            });
            let is_first = |strum: &&mut KeyStrum| {
                strum.engine == moment.engine
                    && strum.track == moment.track
                    && strum.first_seconds == moment.seconds
            };
            if let Some(strum) = self.strums.iter_mut().find(is_first) {
                strum.first_lane = lane;
            }
        }
    }

    /// Note the key of a note pressed at a moment as let go at a time, where it is still the last of its lane.
    pub(crate) fn release(&mut self, pressed: &KeyMoment, note: u8, seconds: f64) {
        let is_key = |last: &&mut LaneKey| last.moment == *pressed && last.note == note;
        if let Some(key) = self.lane_keys.iter_mut().find(is_key) {
            key.released = Some(seconds);
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_midi::MIDDLE_C;
    use llamatron_synthesis::constants::spec::TYPE;
    use llamatron_synthesis::synth::note_details::StrumPlace;
    use llamatron_synthesis::synth::oscillators::guitar::constants::NAME;
    use llamatron_synthesis::synth::oscillators::NotePlacer;

    use super::*;

    /// A key pressed on the song's first track at a time.
    fn at(seconds: f64) -> KeyMoment {
        let track = TrackId::first_free(std::iter::empty());
        KeyMoment { engine: KeyEngine::Song, track, seconds }
    }

    /// Middle C pressed at a time in a lane.
    fn key(seconds: f64, lane: usize) -> LaneKey {
        LaneKey {
            moment: at(seconds),
            strum_started: seconds,
            lane,
            note: MIDDLE_C as u8,
            marks: NoteMarks::default(),
            released: None,
        }
    }

    /// The strokes of keys pressed at times, one lane.
    fn strokes(times: &[f64]) -> Vec<PickStroke> {
        let mut strokes = KeyStrokes::default();
        let pressed = times.iter().map(|seconds| {
            let stroke = strokes.stroke_at(&at(*seconds));
            strokes.press(key(*seconds, 0));
            stroke
        });
        pressed.collect()
    }

    #[test]
    fn keys_close_together_are_plucked_down_and_up_and_a_later_one_down() {
        use PickStroke::{Down, Up};
        let cases: &[(&[f64], &[PickStroke])] = &[
            (&[1.0, 1.2], &[Down, Up]),
            (&[1.0, 1.4], &[Down, Down]),
            (&[1.0, 1.2, 1.4], &[Down, Up, Down]),
            (&[1.0, 1.01, 1.02, 1.2, 1.21], &[Down, Down, Down, Up, Up]),
        ];
        for (times, expected) in cases {
            assert_eq!(strokes(times), *expected, "keys at {times:?}");
        }
    }

    #[test]
    fn keys_pressed_together_are_reached_as_the_pick_crosses_their_strings() {
        let guitar = Data::Map(vec![(TYPE.into(), Data::text(NAME))]);
        let placer = NotePlacer::from_spec(&guitar).expect("the Guitar plays in lanes");
        let mut strokes = KeyStrokes::default();
        // Each key's time, its string, and how long after its own press it is plucked, in tenths of a millisecond.
        let keys = [(1.0, 0, 0), (1.001, 1, 60), (1.002, 2, 120), (1.030, 3, 0), (1.2, 4, 0)];
        for (seconds, string, waits) in keys {
            let keys_before = strokes.strum_order(&at(seconds)).keys_before;
            let joined = strokes.joined(&at(seconds));
            let strum = joined.map_or(StrumPlace::FIRST, |strum| {
                placer.strum_key(strum.joining_key(&at(seconds), keys_before, string))
            });
            strokes.press(key(seconds, string));
            assert_eq!(strum.crossing, waits, "the key at {seconds}");
        }
    }
}
