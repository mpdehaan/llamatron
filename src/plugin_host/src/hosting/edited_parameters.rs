// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parameters a person changed in the plugin's own window, each with its newest value, on their way from the
//! window's thread to the thread that plays spans, with no lock and no allocation: VST3 has the host pass each value on
//! to the plugin's sound engine with the next span.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use vst3::Steinberg::Vst::{ParamID, ParamValue};

use crate::hosting::constants::MOST_EDITED_PARAMETERS;

/// The place of an ID no parameter has taken yet, which no parameter's ID is, since those have 32 bits.
const NO_PARAMETER: u64 = u64::MAX;
/// How long the window's thread waits for the plugin to be told of every edit, and how long between two looks.
const TELLING_DEADLINE: Duration = Duration::from_millis(200);
const TELLING_LOOK: Duration = Duration::from_millis(1);

/// One parameter that was edited: its ID, its newest value's bits, and whether the plugin is still to be told of it.
struct EditedParameter {
    id: AtomicU64,
    value: AtomicU64,
    is_waiting: AtomicBool,
}

/// Every parameter edited since the plugin loaded, the places that none has taken after them.
pub(crate) struct EditedParameters {
    places: Vec<EditedParameter>,
    /// How many edits were made, and how many of those the plugin has been told of.
    made: AtomicU64,
    told: AtomicU64,
    /// Whether the plugin is to be told between two spans, since a span may not come.
    is_telling_asked: AtomicBool,
}

impl EditedParameters {
    pub(crate) fn new() -> EditedParameters {
        let no_parameter = || EditedParameter {
            id: AtomicU64::new(NO_PARAMETER),
            value: AtomicU64::new(0),
            is_waiting: AtomicBool::new(false),
        };
        EditedParameters {
            places: (0..MOST_EDITED_PARAMETERS).map(|_| no_parameter()).collect(),
            made: AtomicU64::new(0),
            told: AtomicU64::new(0),
            is_telling_asked: AtomicBool::new(false),
        }
    }

    /// Store a parameter's newest value, in place of an older one that the plugin was not yet told of. A plugin that has
    /// edited more parameters than there are places for has no more of them passed on.
    pub(crate) fn edit(&self, id: ParamID, value: ParamValue) {
        if let Some(place) = self.places.iter().find(|place| place.takes(id)) {
            place.value.store(value.to_bits(), Ordering::Relaxed);
            place.is_waiting.store(true, Ordering::Release);
            self.made.fetch_add(1, Ordering::Release);
        }
    }

    /// Whether the plugin is still to be told of an edit.
    pub(crate) fn is_waiting(&self) -> bool {
        self.told.load(Ordering::Acquire) != self.made.load(Ordering::Acquire)
    }

    /// Give the newest value of each edited parameter that waits, up to so many of them, the rest waiting on; how many
    /// edits the plugin has been told of once it has played them (`finish`).
    pub(crate) fn take(&self, most: usize, mut give: impl FnMut(ParamID, ParamValue)) -> u64 {
        if !self.is_waiting() {
            return self.told.load(Ordering::Acquire);
        }
        let made = self.made.load(Ordering::Acquire);
        let edited = self.places.iter().map_while(|place| Some((place.parameter()?, place)));
        let waiting = edited.filter(|(_, place)| place.is_waiting.load(Ordering::Acquire));
        for (taken, (id, place)) in waiting.enumerate() {
            if taken == most {
                return self.told.load(Ordering::Acquire);
            }
            place.is_waiting.store(false, Ordering::Release);
            give(id, f64::from_bits(place.value.load(Ordering::Acquire)));
        }
        made
    }

    /// Count the edits that the plugin has been told of, as `take` answered.
    pub(crate) fn finish(&self, told: u64) {
        self.told.store(told, Ordering::Release);
    }

    /// Have the plugin told of every edit, also where no span comes, and wait for it, but no longer than a deadline;
    /// `wake` wakes the thread that plays spans.
    pub(crate) fn wait_until_told(&self, wake: impl Fn()) {
        let began = Instant::now();
        while self.is_waiting() && began.elapsed() < TELLING_DEADLINE {
            self.is_telling_asked.store(true, Ordering::Release);
            wake();
            thread::sleep(TELLING_LOOK);
        }
    }

    /// Whether the plugin was asked to be told between two spans, since this was last asked.
    pub(crate) fn take_telling_asked(&self) -> bool {
        self.is_telling_asked.swap(false, Ordering::AcqRel)
    }
}

impl EditedParameter {
    /// Whether this is a parameter's place, taken for it now where no parameter has it.
    fn takes(&self, id: ParamID) -> bool {
        let id = u64::from(id);
        let taken = self.id.compare_exchange(NO_PARAMETER, id, Ordering::AcqRel, Ordering::Acquire);
        taken.is_ok() || taken == Err(id)
    }

    /// The parameter whose place it is; none where no parameter has taken it.
    fn parameter(&self) -> Option<ParamID> {
        ParamID::try_from(self.id.load(Ordering::Acquire)).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parameters and values taken, at most so many, and counted as told.
    fn told(edits: &EditedParameters, most: usize) -> Vec<(ParamID, ParamValue)> {
        let mut given = Vec::new();
        edits.finish(edits.take(most, |id, value| given.push((id, value))));
        given
    }

    /// Several knobs turned at once all arrive, each once and at its newest value, those past the most that one span
    /// takes with the next.
    #[test]
    fn knobs_turned_at_once_all_arrive_at_their_newest_values() {
        let (low, high, far) = (7, 8, 900_000);
        let (older, newer, newest) = (0.1, 0.2, 0.3);
        let (most, all) = (2, 3);
        let edits = EditedParameters::new();
        for (id, value) in [(low, older), (high, older), (low, newer), (far, newer), (low, newest)]
        {
            edits.edit(id, value);
        }
        assert_eq!(told(&edits, most), [(low, newest), (high, older)]);
        assert!(edits.is_waiting());
        assert_eq!(told(&edits, most), [(far, newer)]);
        assert!(!edits.is_waiting());
        assert_eq!(told(&edits, all), []);
        edits.edit(high, newest);
        assert_eq!(told(&edits, all), [(high, newest)]);
    }
}
