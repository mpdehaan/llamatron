// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks a General MIDI sound from groups, and plays a sound to try it.

mod drawing;
mod keys;

use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::page_core::app::App;
use crate::playback::realtime::preview::{PatternPreview, SoundTrial};

pub type Sound = (String, usize);

const RUN_STEP: &str = "1/8";
const RUN_OCTAVE: i64 = 4;

pub struct SoundDialog {
    title: String,
    ungrouped: Vec<Sound>,
    groups: Vec<(String, Vec<Sound>)>,
    current: usize,
    cursor: usize,
    flyout: Option<usize>,
    flyout_row: usize,
    typed: Option<String>,
    found_index: usize,
    refusal: String,
}

impl SoundDialog {
    pub fn new(
        title: &str,
        ungrouped: Vec<Sound>,
        groups: Vec<(String, Vec<Sound>)>,
        current: usize,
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

    fn under_cursor(&self) -> Option<usize> {
        if self.typed.is_some() {
            return None;
        }
        if let Some(group) = self.flyout {
            return self.groups[group]
                .1
                .get(self.flyout_row)
                .map(|(_, value)| *value);
        }
        self.ungrouped.get(self.cursor).map(|(_, value)| *value)
    }

    fn can_try(value: Option<usize>) -> bool {
        value.is_some_and(|value| value != 0)
    }

    fn try_sound(&mut self, app: &mut App, value: usize) {
        if let Some(refusal) = PatternPreview::sound_refusal(&app.document) {
            self.refusal = refusal;
            return;
        }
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
        if let Err(problem) = app.preview.play_sound(&app.document, &trial) {
            self.refusal = problem;
        }
    }
}
