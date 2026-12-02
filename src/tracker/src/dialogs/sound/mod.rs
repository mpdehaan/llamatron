// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound picker: General MIDI sounds by group, each heard as it is chosen. How it is drawn is in `drawing.rs` and
//! its keys in `keys.rs`.

mod drawing;
mod keys;

use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::page_core::app::App;
use crate::playback::realtime::preview::{PatternPreview, SoundTrial};

/// A sound and the value choosing it answers with.
pub type Sound = (String, usize);

/// A sound is tried with a run in eighth notes of the major scale from the C of the fourth octave, as half steps above C.
const RUN_STEP: &str = "1/8";
const USUAL_OCTAVE: i64 = 4;

/// A sound chosen from groups, each a row drawn as a button that opens a flyout of its sounds. Its
/// first rows are choices of their own, such as no sound. / searches every group's sounds at once, and L tries the sound
/// under the cursor. It answers with the value of the sound taken.
pub struct SoundDialog {
    title: String,
    top: Vec<Sound>,
    groups: Vec<(String, Vec<Sound>)>,
    /// The value the dialog opened on.
    current: usize,
    cursor: usize,
    /// The group whose flyout is open, and the cursor's place in it.
    flyout: Option<usize>,
    flyout_place: usize,
    /// What the search has typed, or None while nothing is searched for, and the cursor's place among what it found.
    typed: Option<String>,
    found_place: usize,
    /// Why the sound last tried did not play, shown until the next key.
    said: String,
}

impl SoundDialog {
    /// A sound dialog opened on the row that holds a value: its own row at the top, its group's, or the first.
    pub fn new(
        title: &str,
        top: Vec<Sound>,
        groups: Vec<(String, Vec<Sound>)>,
        current: usize,
    ) -> SoundDialog {
        let cursor = match top.iter().position(|(_, held)| *held == current) {
            Some(place) => place,
            None => groups
                .iter()
                .position(|(_, sounds)| sounds.iter().any(|(_, held)| *held == current))
                .map_or(0, |group| top.len() + group),
        };
        SoundDialog {
            title: title.to_string(),
            top,
            groups,
            current,
            cursor,
            flyout: None,
            flyout_place: 0,
            typed: None,
            found_place: 0,
            said: String::new(),
        }
    }

    /// Every group's sounds that hold what was typed, ignoring case, each as its group, its place there and its label.
    fn found(&self) -> Vec<(usize, usize, String)> {
        let wanted = self.typed.clone().unwrap_or_default().to_lowercase();
        let mut found = Vec::new();
        for (group, (_, sounds)) in self.groups.iter().enumerate() {
            for (place, (label, _)) in sounds.iter().enumerate() {
                if label.to_lowercase().contains(&wanted) {
                    found.push((group, place, label.clone()));
                }
            }
        }
        found
    }

    /// The value of the sound under the cursor, or None on a group's row and while searching.
    fn under_cursor(&self) -> Option<usize> {
        if self.typed.is_some() {
            return None;
        }
        if let Some(group) = self.flyout {
            return self.groups[group]
                .1
                .get(self.flyout_place)
                .map(|(_, value)| *value);
        }
        self.top.get(self.cursor).map(|(_, value)| *value)
    }

    /// Whether a value is a sound to hear: anything but no sound.
    fn can_try(value: Option<usize>) -> bool {
        value.is_some_and(|value| value != 0)
    }

    /// Try a sound: the usual run, the major scale from the C of the fourth octave played up an octave and back down in
    /// eighth notes, in a General MIDI sound; and keep why nothing plays where it cannot.
    fn try_sound(&mut self, app: &mut App, value: usize) {
        if let Some(refusal) = PatternPreview::sound_refusal(&app.document) {
            self.said = refusal;
            return;
        }
        let low = USUAL_OCTAVE * HALF_STEPS_PER_OCTAVE;
        let mut run: Vec<i64> = MAJOR.iter().map(|step| low + step).collect();
        run.push(low + HALF_STEPS_PER_OCTAVE);
        let down: Vec<i64> = run[..run.len() - 1].iter().rev().copied().collect();
        run.extend(down);
        let trial = SoundTrial {
            numbers: &run,
            step_size: RUN_STEP,
            sound: Some(value as i64),
            key: value,
        };
        if let Err(problem) = app.preview.play_sound(&app.document, &trial) {
            self.said = problem;
        }
    }
}
