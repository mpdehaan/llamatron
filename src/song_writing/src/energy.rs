// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's Energy, 1 to 10 (WIZ-47): the subgenre's level for each kind of section, shaped over the song by an
//! energy curve and stretched or squeezed about its middle by Contrast. The peak is planned first, at the last chorus,
//! with a valley at least three steps under it just before, and the first chorus kept two or more steps under the peak
//! (WIZ-47.13). No player reads Energy directly: each player turns it into a state of its own.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::form::FormSection;

/// The least and the most Energy a section has.
pub const LEAST_ENERGY: i64 = 1;
pub const MOST_ENERGY: i64 = 10;
/// The Contrast at which an energy curve is played as written.
pub(crate) const PLAIN_CONTRAST: i64 = 5;
/// The least and the most Contrast a person may give a song.
pub(crate) const LEAST_CONTRAST: i64 = 1;
pub(crate) const MOST_CONTRAST: i64 = 10;
/// How far under the peak the valley before it falls, and the first chorus stays.
const VALLEY_UNDER_PEAK: i64 = 3;
const FIRST_CHORUS_UNDER_PEAK: i64 = 2;
/// How much each return of a kind of section adds, in a stepped rise.
const STEP_UP: i64 = 1;
/// The Energy of a quiet ending and of an extended breakdown's middle.
const QUIET: i64 = 3;
const BREAKDOWN: i64 = 2;

/// A subgenre's Energy for each kind of section, and its peak, the last chorus's.
#[derive(Clone)]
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
pub enum EnergyCurve {
    SteppedRise,
    GradualBuild,
    StrongOpening,
    HighEnergyChoruses,
    LayeredBuild,
    TwoDrops,
    ExtendedBreakdown,
    PeakAndQuietEnding,
    SwellAndFade,
    Steady,
}

impl ClosedSet for EnergyCurve {
    const ALL: &'static [EnergyCurve] = &[
        EnergyCurve::SteppedRise,
        EnergyCurve::GradualBuild,
        EnergyCurve::StrongOpening,
        EnergyCurve::HighEnergyChoruses,
        EnergyCurve::LayeredBuild,
        EnergyCurve::TwoDrops,
        EnergyCurve::ExtendedBreakdown,
        EnergyCurve::PeakAndQuietEnding,
        EnergyCurve::SwellAndFade,
        EnergyCurve::Steady,
    ];
    /// Each energy curve by the name a person sees, which is its only word: a wizard's choice is never written to a
    /// file.
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_ENERGY_CURVE_STEPPED_RISE,
        labels::MSG_WIZARD_ENERGY_CURVE_GRADUAL_BUILD,
        labels::MSG_WIZARD_ENERGY_CURVE_STRONG_OPENING,
        labels::MSG_WIZARD_ENERGY_CURVE_HIGH_ENERGY_CHORUSES,
        labels::MSG_WIZARD_ENERGY_CURVE_LAYERED_BUILD,
        labels::MSG_WIZARD_ENERGY_CURVE_TWO_DROPS,
        labels::MSG_WIZARD_ENERGY_CURVE_EXTENDED_BREAKDOWN,
        labels::MSG_WIZARD_ENERGY_CURVE_PEAK_AND_QUIET_ENDING,
        labels::MSG_WIZARD_ENERGY_CURVE_SWELL_AND_FADE,
        labels::MSG_WIZARD_ENERGY_CURVE_STEADY,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// What an Energy plan is made from: the form, the subgenre's levels, the energy curve and the Contrast.
pub(crate) struct EnergyInputs<'p> {
    pub(crate) form: &'p [FormSection],
    pub(crate) levels: &'p SectionEnergy,
    pub(crate) energy_curve: EnergyCurve,
    pub(crate) contrast: i64,
}

impl EnergyInputs<'_> {
    /// Each section's Energy, in the form's order.
    pub(crate) fn energies(&self) -> Vec<i64> {
        let shaped = match self.energy_curve {
            EnergyCurve::SteppedRise => self.stepped_rise(),
            EnergyCurve::GradualBuild => self.climb(0, self.form.len()),
            EnergyCurve::StrongOpening => self.strong_opening(),
            EnergyCurve::HighEnergyChoruses => self.high_energy_choruses(),
            EnergyCurve::LayeredBuild => self.layered_build(),
            EnergyCurve::TwoDrops => self.two_drops(),
            EnergyCurve::ExtendedBreakdown => self.extended_breakdown(),
            EnergyCurve::PeakAndQuietEnding => self.quiet_ending(),
            EnergyCurve::SwellAndFade => self.swell_and_fade(),
            EnergyCurve::Steady => self.steady(),
        };
        contrasted(&shaped, self.contrast)
    }

    /// Each section at its kind's level, a step higher at each return, the last chorus the peak and the section
    /// before it the valley, the first chorus kept under the peak.
    fn stepped_rise(&self) -> Vec<i64> {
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
    fn strong_opening(&self) -> Vec<i64> {
        let mut energies = self.stepped_rise();
        if self.form.first().is_some_and(|section| section.part == SectionKind::Intro) {
            energies[0] = self.levels.peak - 1;
        }
        energies
    }

    /// Every chorus at the peak and every other section at its kind's level.
    fn high_energy_choruses(&self) -> Vec<i64> {
        self.form
            .iter()
            .map(|section| match section.part {
                SectionKind::Chorus => self.levels.peak,
                other => self.levels.of(other),
            })
            .collect()
    }

    /// One step more each section, from the verse's level, so that a player enters at each.
    fn layered_build(&self) -> Vec<i64> {
        (0..self.form.len()).map(|place| clamped(self.levels.verse - 1 + place as i64)).collect()
    }

    /// A climb to a peak at the middle chorus, a drop, and a second climb to the last.
    fn two_drops(&self) -> Vec<i64> {
        let middle = self.middle_chorus().unwrap_or(self.form.len() / 2);
        let mut energies = self.climb(0, middle + 1);
        energies.extend(self.climb(middle + 1, self.form.len()));
        energies
    }

    /// Rising in steps, with the middle of the song broken down to almost nothing.
    fn extended_breakdown(&self) -> Vec<i64> {
        let mut energies = self.stepped_rise();
        let middle = self.middle_section().unwrap_or(self.form.len() / 2);
        energies[middle] = BREAKDOWN;
        energies
    }

    /// Rising in steps, then quiet after the last chorus.
    fn quiet_ending(&self) -> Vec<i64> {
        let mut energies = self.stepped_rise();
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
    fn steady(&self) -> Vec<i64> {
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
