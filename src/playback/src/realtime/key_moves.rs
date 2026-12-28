// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When the notes of keys that a later key of their chord moves to other lanes go there: all at one moment, so that one
//! has left a lane before another comes to it, each after its start has reached the engine and never where its string
//! may be plucked, since the voice draws by itself how much sooner or later than planned that is.

use llamatron_synthesis::synth::note_details::{StrumPlace, CUT_FADE_SECONDS};

/// How long after its start, or its string's pluck, a note can end at the earliest, in seconds: of an end and a start at
/// one sample the end comes first, and would find no note.
const AFTER_START: f64 = 0.001;

/// When a key's note starts in its engine, and when its string is plucked there: the earliest it can be, as it is
/// planned, and the latest, in the engine's seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NoteTimes {
    pub(crate) starts: f64,
    earliest: f64,
    plucked: f64,
    latest: f64,
}

impl NoteTimes {
    /// The times of a note that starts at a time and is plucked at its place in a strum.
    pub(crate) fn new(starts: f64, strum: StrumPlace) -> NoteTimes {
        NoteTimes {
            starts,
            earliest: starts + strum.earliest_seconds(),
            plucked: starts + strum.seconds(),
            latest: starts + strum.latest_seconds(),
        }
    }

    /// The first moment, from one on, that the note can end at.
    pub(crate) fn earliest_end(&self, moment: f64) -> f64 {
        moment.max(self.starts + AFTER_START)
    }

    /// How long before a moment its string was plucked, as it was planned, in seconds; none where it is still to be.
    pub(crate) fn plucked_before(&self, moment: f64) -> Option<f64> {
        (self.latest < moment).then_some(moment - self.plucked)
    }

    /// Whether its string may be plucked while the note fades out from a moment on.
    fn can_be_plucked_from(&self, moment: f64) -> bool {
        (self.earliest - CUT_FADE_SECONDS..=self.latest).contains(&moment)
    }
}

/// The moment that sounding notes move to their new lanes at, from now on: once every one has started, and, where a
/// string may be plucked as its note fades out, right after the latest that it can be.
pub(crate) fn moment_to_move(now: f64, notes: &[NoteTimes]) -> f64 {
    let started = notes.iter().fold(now, |moment, note| note.earliest_end(moment));
    let mut notes = notes.to_vec();
    notes.sort_by(|one, other| one.latest.total_cmp(&other.latest));
    // Past one note's latest pluck, only a note with a later one can still be in the way.
    notes.iter().fold(started, |moment, note| {
        if note.can_be_plucked_from(moment) {
            note.latest + AFTER_START
        } else {
            moment
        }
    })
}

/// How long after its press, at a time, a key's note starts, in seconds: as long as its hand takes; or, where the press
/// moves notes at a moment, until every one has left its lane and faded out there, where that is longer.
pub(crate) fn start_after_moves(hand_wait: f64, now: f64, moves: Option<f64>) -> f64 {
    moves.map_or(hand_wait, |moment| hand_wait.max(moment - now + CUT_FADE_SECONDS + AFTER_START))
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;

    use super::*;

    /// The least difference between two times that counts, in seconds.
    const NEAR: f64 = 1e-9;
    /// When the note of each test starts, in the engine's seconds.
    const STARTS: f64 = 5.0;

    /// The strum of a note plucked so many tenths of a millisecond after its chord starts, by the hand and by a finger.
    fn strum(crossing: u16, finger: u16) -> StrumPlace {
        StrumPlace { crossed: 0, crossing, finger }
    }

    #[test]
    fn a_note_that_no_strum_delays_moves_once_it_has_started() {
        let note = NoteTimes::new(STARTS, StrumPlace::FIRST);
        // When it is asked to move and when it does, in seconds after its start.
        let cases = [(0.030, 0.030), (0.0005, 0.001), (-0.004, 0.001)];
        for (asked, moves) in cases {
            let moment = moment_to_move(STARTS + asked, &[note]);
            assert!(
                (moment - STARTS - moves).abs() < NEAR,
                "asked at {asked}: {}",
                moment - STARTS
            );
            let before = note.plucked_before(moment).expect("it is plucked as it starts");
            assert!((before - moves).abs() < NEAR, "asked at {asked}: plucked {before} before");
        }
    }

    /// How long after a press the notes move that it moves, none where nothing moves, and how long after it the key's note
    /// starts, in seconds, where its hand takes 8 ms.
    const WAITS: &[(Option<f64>, f64)] =
        &[(None, 0.008), (Some(0.0), 0.008), (Some(0.004), 0.008), (Some(0.009), 0.013)];

    #[test]
    fn a_keys_note_starts_once_every_note_that_its_press_moves_has_faded_out() {
        let hand_wait = 0.008;
        for (moves, starts) in WAITS {
            let waits = start_after_moves(hand_wait, STARTS, moves.map(|after| STARTS + after));
            assert!((waits - starts).abs() < NEAR, "moved {moves:?} after: {waits}");
        }
    }

    #[test]
    fn a_note_never_moves_where_its_string_may_be_plucked() {
        // Strums by a pick, by fingers and by a thumb with fingers; where each can be plucked, in seconds after its start.
        let strums = [
            ((140, 0), (0.0126, 0.0154)),
            ((0, 90), (0.0045, 0.0135)),
            ((140, 60), (0.0156, 0.0244)),
        ];
        // The milliseconds after its earliest pluck that it is asked to move at.
        let (first_asked, last_asked) = (-5, 30);
        for ((crossing, finger), (earliest, latest)) in strums {
            let strum = strum(crossing, finger);
            let note = NoteTimes::new(STARTS, strum);
            for millisecond in first_asked..=last_asked {
                let asked = STARTS + earliest + f64::from(millisecond) / MILLISECONDS_A_SECOND;
                let after_start = moment_to_move(asked, &[note]) - STARTS;
                let is_before = after_start < earliest - CUT_FADE_SECONDS;
                let is_after = after_start > latest;
                assert!(is_before || is_after, "{strum:?}: moves {after_start} after its start");
                let before = note.plucked_before(STARTS + after_start);
                let planned = is_after.then_some(after_start - strum.seconds());
                assert_eq!(before.is_some(), planned.is_some(), "{strum:?} at {after_start}");
                let apart = before.zip(planned).map_or(0.0, |(before, planned)| before - planned);
                assert!(apart.abs() < NEAR, "{strum:?} at {after_start}: {before:?} before");
            }
        }
    }

    #[test]
    fn notes_that_move_together_wait_for_the_last_pluck_in_the_way() {
        let crossings = [140, 70];
        let notes = crossings.map(|crossing| NoteTimes::new(STARTS, strum(crossing, 0)));
        // Past the first pluck, at most 7.7 ms after the start, the fade would meet the second, at least 12.6 ms after it.
        let cases = [(0.002, 0.002), (0.005, 0.0087), (0.0096, 0.0164)];
        for (asked, moves) in cases {
            let moment = moment_to_move(STARTS + asked, &notes);
            assert!(
                (moment - STARTS - moves).abs() < NEAR,
                "asked at {asked}: {}",
                moment - STARTS
            );
        }
    }
}
