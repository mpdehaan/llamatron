// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row's clock: how many seconds into a written-out scene a moment of its music falls, at the row's tempo and every
//! change of tempo inside it. A row with one tempo is one multiplication; a row whose scene ramps its tempo holds a
//! tempo for each beat of the ramp, and a moment is found among them.

use llamatron_math::Rational;

use crate::realizer::grid::{ExportedScene, ExportedSong};
use crate::song_events::tempos_in;
use crate::units::WHOLE_NOTE_SECONDS_AT_ONE;

/// How long a whole note lasts in seconds at a tempo in quarter notes a minute.
fn seconds_per_whole(tempo: f64) -> f64 {
    WHOLE_NOTE_SECONDS_AT_ONE as f64 / tempo
}

/// The tempos of one row in order, each from a time in whole notes counted from the row's start.
#[derive(Clone, Debug)]
pub struct RowClock {
    starts: Vec<f64>,
    seconds: Vec<f64>,
    wholes: Vec<f64>,
    /// Each tempo's start exactly and its tempo, as the row gave them, which a built-in instrument's LFOs are told.
    tempos: Vec<(Rational, f64)>,
}

impl RowClock {
    /// The clock of a row's tempos, each a time in whole notes and a tempo, the first from the row's start.
    pub fn new(tempos: &[(Rational, f64)]) -> RowClock {
        let mut clock = RowClock {
            starts: Vec::new(),
            seconds: Vec::new(),
            wholes: Vec::new(),
            tempos: tempos.to_vec(),
        };
        let mut seconds = 0.0;
        for (start, tempo) in tempos {
            let start = start.to_float();
            if let (Some(last_start), Some(last_whole)) = (clock.starts.last(), clock.wholes.last())
            {
                seconds += (start - last_start) * last_whole;
            }
            clock.starts.push(start);
            clock.seconds.push(seconds);
            clock.wholes.push(seconds_per_whole(*tempo));
        }
        clock
    }

    /// The clock of a rendered row: its tempo, else the song's, and the changes inside it.
    pub fn of(grid: &ExportedSong, row: &ExportedScene) -> RowClock {
        RowClock::new(&tempos_in(grid, row))
    }

    /// Each tempo of the row from where it starts, in whole notes from the row's start, and in quarter notes a minute.
    pub fn tempos(&self) -> &[(Rational, f64)] {
        &self.tempos
    }

    /// How many seconds into the row a time in whole notes falls.
    pub fn seconds_at(&self, time: f64) -> f64 {
        if self.starts.len() == 1 {
            return time * self.wholes[0];
        }
        let place = self.starts.iter().rposition(|start| *start <= time).unwrap_or(0);
        self.seconds[place] + (time - self.starts[place]) * self.wholes[place]
    }

    /// How many seconds into the row an exact time falls.
    pub fn seconds_at_exact(&self, time: Rational) -> f64 {
        self.seconds_at(time.to_float())
    }

    /// The tempo a moment in seconds from the row's start plays at, in quarter notes a minute.
    pub fn tempo_at(&self, seconds: f64) -> f64 {
        self.tempos[self.tempo_place(seconds)].1
    }

    /// Which of the row's tempos a moment in seconds from the row's start plays at, the first before the row starts.
    fn tempo_place(&self, seconds: f64) -> usize {
        self.seconds.iter().rposition(|start| *start <= seconds).unwrap_or(0)
    }

    /// How many whole notes into the row a moment in seconds falls.
    pub fn whole_at(&self, seconds: f64) -> f64 {
        if self.starts.len() == 1 {
            return seconds / self.wholes[0];
        }
        let place = self.tempo_place(seconds);
        self.starts[place] + (seconds - self.seconds[place]) / self.wholes[place]
    }
}
