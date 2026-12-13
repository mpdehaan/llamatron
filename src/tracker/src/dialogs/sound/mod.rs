// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks a General MIDI sound from groups, and plays a sound to try it.

mod drawing;
mod keys;

use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_session::playback::realtime::preview::SoundTrial;

use crate::prelude::*;

/// A sound as the dialog lists it: its name, and the key its choice answers with, a General MIDI sound's number or a
/// choice of no sound of its own.
pub(crate) type Sound = (String, String);

const RUN_STEP: &str = "1/8";
const RUN_OCTAVE: i64 = 4;

pub(crate) struct SoundDialog {
    title: String,
    ungrouped: Vec<Sound>,
    groups: Vec<(String, Vec<Sound>)>,
    current: String,
    cursor: usize,
    flyout: Option<usize>,
    flyout_row: usize,
    typed: Option<String>,
    found_index: usize,
    refusal: String,
}

impl SoundDialog {
    pub(crate) fn new(
        title: &str,
        ungrouped: Vec<Sound>,
        groups: Vec<(String, Vec<Sound>)>,
        current: String,
    ) -> SoundDialog {
        let cursor = match ungrouped.iter().position(|(_, value)| *value == current) {
            Some(place) => place,
            None => groups
                .iter()
                .position(|(_, sounds)| sounds.iter().any(|(_, value)| *value == current))
                .map_or(0, |group| ungrouped.len() + group),
        };
        SoundDialog {
            title: title.to_string(),
            ungrouped,
            groups,
            current,
            cursor,
            flyout: None,
            flyout_row: 0,
            typed: None,
            found_index: 0,
            refusal: String::new(),
        }
    }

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

    fn under_cursor(&self) -> Option<String> {
        if self.typed.is_some() {
            return None;
        }
        if let Some(group) = self.flyout {
            return self.groups[group].1.get(self.flyout_row).map(|(_, value)| value.clone());
        }
        self.ungrouped.get(self.cursor).map(|(_, value)| value.clone())
    }

    /// The General MIDI sound a choice's key names; None for a choice of no sound of its own.
    fn sound_number(key: Option<&String>) -> Option<usize> {
        key?.parse().ok()
    }

    fn try_sound(&mut self, app: &mut App, value: usize) {
        let low = RUN_OCTAVE * HALF_STEPS_PER_OCTAVE;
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
        if let Err(problem) = app.session.preview.play_sound(&app.session.document, &trial) {
            self.refusal = problem;
        }
    }
}
