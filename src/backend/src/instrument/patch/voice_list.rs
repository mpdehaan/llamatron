// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's sounding voices in the order they began. Each voice lives in a box made with the instrument, off the
//! audio thread, so that taking a voice out or moving it to the end moves a pointer rather than the voice, which is
//! several kilobytes; a voice taken out gives its box back to the spares, so that nothing is made or freed while it plays.

use std::ops::{Index, IndexMut};

use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::instrument::patch::voice::{NoteStart, Voice};

/// The empty list, with no boxes, which is made without allocating.
#[derive(Default)]
pub(crate) struct VoiceList {
    playing: Vec<Box<Voice>>,
    spare: Vec<Box<Voice>>,
}

impl VoiceList {
    /// A list with room for a number of voices, every box made now.
    pub(crate) fn with_room(room: usize) -> VoiceList {
        VoiceList {
            playing: Vec::with_capacity(room),
            spare: (0..room).map(|_| Box::new(resting_voice())).collect(),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.playing.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.playing.is_empty()
    }

    /// Whether every box holds a sounding voice.
    pub(crate) fn is_full(&self) -> bool {
        self.spare.is_empty()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Voice> {
        self.playing.iter().map(|voice| &**voice)
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut Voice> {
        self.playing.iter_mut().map(|voice| &mut **voice)
    }

    /// Add a voice as the newest, in a spare box. A voice with no box left for it is not added, and the drum's hit it
    /// would play is handed back, to be thrown away off the audio thread.
    pub(crate) fn push(&mut self, mut voice: Voice) -> Result<(), Option<HitSamples>> {
        let Some(mut place) = self.spare.pop() else {
            return Err(voice.hit.take());
        };
        *place = voice;
        self.playing.push(place);
        Ok(())
    }

    /// Put a voice in the place of another, keeping its place in the order.
    pub(crate) fn replace(&mut self, at: usize, voice: Voice) {
        *self.playing[at] = voice;
    }

    /// Put a voice in the place of another, and make it the newest.
    pub(crate) fn replace_as_newest(&mut self, at: usize, voice: Voice) {
        let mut place = self.playing.remove(at);
        *place = voice;
        self.playing.push(place);
    }

    /// Take a voice out, its box back among the spares, and hand back the drum's hit it played, if it played one.
    pub(crate) fn remove(&mut self, at: usize) -> Option<HitSamples> {
        let mut place = self.playing.remove(at);
        let hit = place.hit.take();
        self.spare.push(place);
        hit
    }

    /// Take the newest voice out, as `remove` does, or None where no voice sounds.
    pub(crate) fn remove_newest(&mut self) -> Option<Option<HitSamples>> {
        let at = self.playing.len().checked_sub(1)?;
        Some(self.remove(at))
    }

    /// Take over the oldest voices of another list, as many as this one has boxes for, each readied by a step, the boxes
    /// traded so that neither list makes or frees one.
    pub(crate) fn take_over(&mut self, from: &mut VoiceList, ready: &mut dyn FnMut(&mut Voice)) {
        let count = from.playing.len().min(self.spare.len());
        for _ in 0..count {
            let mut voice = from.playing.remove(0);
            if let Some(traded) = self.spare.pop() {
                from.spare.push(traded);
            }
            ready(&mut voice);
            self.playing.push(voice);
        }
    }
}

impl Index<usize> for VoiceList {
    type Output = Voice;

    fn index(&self, at: usize) -> &Voice {
        &self.playing[at]
    }
}

impl IndexMut<usize> for VoiceList {
    fn index_mut(&mut self, at: usize) -> &mut Voice {
        &mut self.playing[at]
    }
}

/// What a spare box holds until a note is struck in it.
fn resting_voice() -> Voice {
    Voice::new(NoteStart {
        id: 0,
        instrument: 0,
        pitch: 0.0,
        start: 0,
        level: 0.0,
        hit: None,
        words_line: None,
        marks: NoteMarks::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A voice for a note of a pitch, numbered by it.
    fn voice(pitch: f64) -> Voice {
        Voice::new(NoteStart {
            id: pitch as u64,
            instrument: 0,
            pitch,
            start: 0,
            level: 1.0,
            hit: None,
            words_line: None,
            marks: NoteMarks::default(),
        })
    }

    fn pitches(list: &VoiceList) -> Vec<f64> {
        list.iter().map(|voice| voice.pitch).collect()
    }

    #[test]
    fn voices_keep_their_order_as_they_come_and_go() {
        let (room, first, second, third, fourth) = (3, 60.0, 62.0, 64.0, 65.0);
        let mut list = VoiceList::with_room(room);
        for pitch in [first, second, third] {
            assert!(list.push(voice(pitch)).is_ok());
        }
        assert!(list.is_full());
        assert!(list.push(voice(fourth)).is_err(), "no box is made for a fourth");
        list.replace_as_newest(0, voice(fourth));
        assert_eq!(pitches(&list), vec![second, third, fourth]);
        list.remove(1);
        assert_eq!(pitches(&list), vec![second, fourth]);
        assert!(!list.is_full(), "a voice taken out gives its box back");
        assert!(list.push(voice(first)).is_ok());
        assert_eq!(pitches(&list), vec![second, fourth, first]);
    }

    #[test]
    fn a_new_list_takes_over_the_oldest_voices_it_has_room_for() {
        let (small, large) = (2, 3);
        let (first, second) = (60.0, 62.0);
        let third = 64.0;
        let later = 70.0;
        let mut old = VoiceList::with_room(large);
        for pitch in [first, second, third] {
            assert!(old.push(voice(pitch)).is_ok());
        }
        let mut new = VoiceList::with_room(small);
        let mut readied = 0;
        new.take_over(&mut old, &mut |_| readied += 1);
        assert_eq!(readied, small);
        assert_eq!(pitches(&new), vec![first, second]);
        assert_eq!(pitches(&old), vec![third]);
        assert!(new.is_full());
        old.remove_newest();
        let mut refilled = 0;
        while old.push(voice(later)).is_ok() {
            refilled += 1;
        }
        assert_eq!(refilled, large, "the old list kept a box for every voice it gave away");
    }
}
