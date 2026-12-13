// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's Energy, 1 to 10 (WIZ-47): the subgenre's level for each kind of section, shaped over the song by an
//! arc and stretched or squeezed about its middle by Contrast. The peak is planned first, at the last chorus, with a
//! valley at least three steps under it just before, and the first chorus kept two or more steps under the peak
//! (WIZ-47.13). No player reads Energy directly: each player turns it into a state of its own.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::form::FormSection;

/// The least and the most Energy a section has.
pub const LEAST_ENERGY: i64 = 1;
pub const MOST_ENERGY: i64 = 10;
/// The Contrast at which an arc is played as written.
pub(crate) const PLAIN_CONTRAST: i64 = 5;
/// The least and the most Contrast a person may give a song.
pub(crate) const LEAST_CONTRAST: i64 = 1;
pub(crate) const MOST_CONTRAST: i64 = 10;
/// How far under the peak the valley before it falls, and the first chorus stays.
const VALLEY_UNDER_PEAK: i64 = 3;
const FIRST_CHORUS_UNDER_PEAK: i64 = 2;
/// How much each return of a kind of section adds, in an arc that rises in steps.
const STEP_UP: i64 = 1;
/// The Energy of a quiet close and of a long breakdown's middle.
const QUIET: i64 = 3;
const BREAKDOWN: i64 = 2;

/// A subgenre's Energy for each kind of section, and its peak, the last chorus's.
pub(crate) struct SectionEnergy {
    pub(crate) intro: i64,
    pub(crate) verse: i64,
    pub(crate) pre_chorus: i64,
    pub(crate) chorus: i64,
    pub(crate) bridge: i64,
    pub(crate) solo: i64,
    pub(crate) ending: i64,
    pub(crate) peak: i64,
}

impl SectionEnergy {
    /// The subgenre's Energy for a kind of section.
    pub(crate) fn of(&self, part: SectionKind) -> i64 {
        match part {
            SectionKind::Intro => self.intro,
            SectionKind::Verse => self.verse,
            SectionKind::PreChorus => self.pre_chorus,
            SectionKind::Chorus => self.chorus,
            SectionKind::Bridge => self.bridge,
            SectionKind::Solo => self.solo,
            SectionKind::Ending => self.ending,
        }
    }
}

/// The shape of a song's Energy (WIZ-47.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arc {
    RisingInSteps,
    OneLongClimb,
    BigStart,
    LoudChoruses,
    PlayerEachSection,
    BuildAndDropTwice,
    OneLongBreakdown,
    PeakAndQuietClose,
    SwellAndFade,
    Level,
}

impl ClosedSet for Arc {
    const ALL: &'static [Arc] = &[
        Arc::RisingInSteps,
        Arc::OneLongClimb,
        Arc::BigStart,
        Arc::LoudChoruses,
        Arc::PlayerEachSection,
        Arc::BuildAndDropTwice,
        Arc::OneLongBreakdown,
        Arc::PeakAndQuietClose,
        Arc::SwellAndFade,
        Arc::Level,
    ];
    /// Each arc by the name a person sees, which is its only word: a wizard's choice is never written to a file.
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_ARC_RISING_IN_STEPS,
        labels::MSG_WIZARD_ARC_ONE_LONG_CLIMB,
        labels::MSG_WIZARD_ARC_BIG_START,
        labels::MSG_WIZARD_ARC_LOUD_CHORUSES,
        labels::MSG_WIZARD_ARC_PLAYER_EACH_SECTION,
        labels::MSG_WIZARD_ARC_BUILD_AND_DROP_TWICE,
        labels::MSG_WIZARD_ARC_ONE_LONG_BREAKDOWN,
        labels::MSG_WIZARD_ARC_PEAK_AND_QUIET_CLOSE,
        labels::MSG_WIZARD_ARC_SWELL_AND_FADE,
        labels::MSG_WIZARD_ARC_LEVEL,
    ];
}

/// What an Energy plan is made from: the form, the subgenre's levels, the arc and the Contrast.
pub(crate) struct EnergyInputs<'p> {
    pub(crate) form: &'p [FormSection],
    pub(crate) levels: &'p SectionEnergy,
    pub(crate) arc: Arc,
    pub(crate) contrast: i64,
}

impl EnergyInputs<'_> {
    /// Each section's Energy, in the form's order.
    pub(crate) fn energies(&self) -> Vec<i64> {
        let shaped = match self.arc {
            Arc::RisingInSteps => self.rising_in_steps(),
            Arc::OneLongClimb => self.climb(0, self.form.len()),
            Arc::BigStart => self.big_start(),
            Arc::LoudChoruses => self.loud_choruses(),
            Arc::PlayerEachSection => self.player_each_section(),
            Arc::BuildAndDropTwice => self.build_and_drop_twice(),
            Arc::OneLongBreakdown => self.long_breakdown(),
            Arc::PeakAndQuietClose => self.quiet_close(),
            Arc::SwellAndFade => self.swell_and_fade(),
            Arc::Level => self.level(),
        };
        contrasted(&shaped, self.contrast)
    }

    /// Each section at its kind's level, a step higher at each return, the last chorus the peak and the section
    /// before it the valley, the first chorus kept under the peak.
    fn rising_in_steps(&self) -> Vec<i64> {
        let mut energies: Vec<i64> =
            (0..self.form.len()).map(|place| self.level_with_returns(place)).collect();
        self.place_peak(&mut energies);
        energies
    }

    /// A section's kind's level, raised a step for each earlier section of the same kind.
    fn level_with_returns(&self, place: usize) -> i64 {
        let part = self.form[place].part;
        let returns =
            self.form[..place].iter().filter(|section| section.part == part).count() as i64;
        clamped(self.levels.of(part) + returns * STEP_UP)
    }

    /// The peak at the last chorus, the valley just before it, and the first chorus under the peak.
    fn place_peak(&self, energies: &mut [i64]) {
        let Some(last) = self.last_of(SectionKind::Chorus) else {
            return;
        };
        let peak = self.levels.peak;
        energies[last] = peak;
        if let Some(before) = last.checked_sub(1) {
            energies[before] = energies[before].min(peak - VALLEY_UNDER_PEAK).max(LEAST_ENERGY);
        }
        if let Some(first) = self.first_of(SectionKind::Chorus).filter(|first| *first != last) {
            energies[first] = energies[first].min(peak - FIRST_CHORUS_UNDER_PEAK);
        }
    }

    /// Energy climbing evenly from the first section's level to the peak over a stretch of the form.
    fn climb(&self, from: usize, to: usize) -> Vec<i64> {
        if from >= to {
            return Vec::new();
        }
        let start = self.levels.of(self.form[from].part);
        let span = (to - from).max(1) as i64;
        (from..to)
            .map(|place| clamped(start + (self.levels.peak - start) * (place - from) as i64 / span))
            .collect()
    }

    /// The intro at the peak's level, dropping to the verse, then rising in steps.
    fn big_start(&self) -> Vec<i64> {
        let mut energies = self.rising_in_steps();
        if self.form.first().is_some_and(|section| section.part == SectionKind::Intro) {
            energies[0] = self.levels.peak - 1;
        }
        energies
    }

    /// Every chorus at the peak and every other section at its kind's level.
    fn loud_choruses(&self) -> Vec<i64> {
        self.form
            .iter()
            .map(|section| match section.part {
                SectionKind::Chorus => self.levels.peak,
                other => self.levels.of(other),
            })
            .collect()
    }

    /// One step more each section, from the verse's level, so that a player enters at each.
    fn player_each_section(&self) -> Vec<i64> {
        (0..self.form.len()).map(|place| clamped(self.levels.verse - 1 + place as i64)).collect()
    }

    /// A climb to a peak at the middle chorus, a drop, and a second climb to the last.
    fn build_and_drop_twice(&self) -> Vec<i64> {
        let middle = self.middle_chorus().unwrap_or(self.form.len() / 2);
        let mut energies = self.climb(0, middle + 1);
        energies.extend(self.climb(middle + 1, self.form.len()));
        energies
    }

    /// Rising in steps, with the middle of the song broken down to almost nothing.
    fn long_breakdown(&self) -> Vec<i64> {
        let mut energies = self.rising_in_steps();
        let middle = self.middle_section().unwrap_or(self.form.len() / 2);
        energies[middle] = BREAKDOWN;
        energies
    }

    /// Rising in steps, then quiet after the last chorus.
    fn quiet_close(&self) -> Vec<i64> {
        let mut energies = self.rising_in_steps();
        if let Some(last) = self.last_of(SectionKind::Chorus) {
            energies[last + 1..].iter_mut().for_each(|energy| *energy = QUIET);
        }
        energies
    }

    /// A climb to the peak at the middle, then a fall to the end.
    fn swell_and_fade(&self) -> Vec<i64> {
        let middle = self.form.len() / 2;
        let mut energies = self.climb(0, middle + 1);
        let fall: Vec<i64> = self.climb(middle + 1, self.form.len());
        energies.extend(fall.iter().rev());
        energies
    }

    /// Every section near the chorus's level, the chorus a step above the rest.
    fn level(&self) -> Vec<i64> {
        let ground = self.levels.chorus - 1;
        self.form
            .iter()
            .map(|section| match section.part {
                SectionKind::Chorus => ground + 1,
                _ => ground,
            })
            .collect()
    }

    fn first_of(&self, part: SectionKind) -> Option<usize> {
        self.form.iter().position(|section| section.part == part)
    }

    fn last_of(&self, part: SectionKind) -> Option<usize> {
        self.form.iter().rposition(|section| section.part == part)
    }

    /// The chorus nearest the middle of the form.
    fn middle_chorus(&self) -> Option<usize> {
        let middle = self.form.len() / 2;
        (0..self.form.len())
            .filter(|place| self.form[*place].part == SectionKind::Chorus)
            .min_by_key(|place| place.abs_diff(middle))
    }

    /// The bridge or solo, or else the section at the middle of the form.
    fn middle_section(&self) -> Option<usize> {
        self.form
            .iter()
            .position(|section| matches!(section.part, SectionKind::Bridge | SectionKind::Solo))
    }
}

/// Energies stretched about their middle by a Contrast, so that a higher Contrast widens the steps between sections.
fn contrasted(energies: &[i64], contrast: i64) -> Vec<i64> {
    let count = energies.len().max(1) as i64;
    let middle = energies.iter().sum::<i64>() / count;
    energies
        .iter()
        .map(|energy| clamped(middle + (energy - middle) * contrast / PLAIN_CONTRAST))
        .collect()
}

fn clamped(energy: i64) -> i64 {
    energy.clamp(LEAST_ENERGY, MOST_ENERGY)
}
