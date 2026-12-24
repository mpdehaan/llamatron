// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each step of a pattern starts in its time signature and grouping at its step size (a bar, a group of beats, a
//! beat, or only itself), which every view of the pattern draws its lines by, and the bar each step is in.

use llamatron_math::Rational;

use crate::addresses::scope::ReadScope;
use crate::objects::pattern::{grouping_played, time_signature_played, Pattern};

/// The largest of the meter's parts a step starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterPlace {
    Bar,
    Group,
    Beat,
    Step,
}

/// What each step starts, and the end of the last step, which starts a bar where the pattern fills its bars; and how many
/// steps a bar has, none where no pattern gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BeatSteps {
    places: Vec<MeterPlace>,
    steps_a_bar: Option<Rational>,
}

impl BeatSteps {
    /// A pattern's, in the time signature and grouping it plays in the song of a scope, at its step size.
    pub fn of(pattern: &Pattern, scope: ReadScope<'_>) -> BeatSteps {
        let signature = time_signature_played(pattern, scope.song());
        let group_starts = grouping_played(pattern, scope.song()).starts();
        let step_size = scope.setlist().pattern_step_size(pattern);
        let beat_length = Rational::new(1, signature.unit() as i128);
        let place = |step: usize| {
            let beats = step_size * Rational::whole(step as i128) / beat_length;
            if !beats.is_whole() {
                return MeterPlace::Step;
            }
            match (beats.numerator() % i128::from(signature.beats())) as i64 {
                0 => MeterPlace::Bar,
                beat if group_starts.contains(&beat) => MeterPlace::Group,
                _ => MeterPlace::Beat,
            }
        };
        let beats = Rational::whole(signature.beats().into());
        BeatSteps {
            places: (0..=pattern.step_count().max(0) as usize).map(place).collect(),
            steps_a_bar: Some(beats * beat_length / step_size),
        }
    }

    /// The bar a step starts in, counted from 0.
    pub fn bar(&self, step: usize) -> usize {
        let bars = |steps| (Rational::whole(step as i128) / steps).floor() as usize;
        self.steps_a_bar.map_or(0, bars)
    }

    /// Where each bar starts, in steps, a bar the pattern's end cuts short among them.
    pub fn bar_starts(&self) -> impl Iterator<Item = Rational> + '_ {
        let end = Rational::whole(self.places.len().saturating_sub(1) as i128);
        let starts = self
            .steps_a_bar
            .into_iter()
            .flat_map(|steps| (0..).map(move |bar| steps * Rational::whole(bar)));
        starts.take_while(move |start| *start < end)
    }

    /// What a step starts, the step after the last among them; a step past those only itself.
    pub fn place(&self, step: usize) -> MeterPlace {
        self.places.get(step).copied().unwrap_or(MeterPlace::Step)
    }
}
