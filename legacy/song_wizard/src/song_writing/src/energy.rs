// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's Energy, 1 to 10 (WIZ-47): the level the subgenre writes for its kind of section, plus the step the
//! energy curve gives it at this return of the kind, the step alone made wider or narrower by Contrast, so that no
//! Contrast puts a written level out of reach. A curve is a row of steps. Where a curve puts the last chorus at the peak,
//! the section before it is a valley at least three levels under it and the first chorus stays two or more under it
//! (WIZ-47.13). No player reads Energy directly: each player turns it into a state of its own.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::form::FormSection;

/// The least and the most Energy a section has.
pub const LEAST_ENERGY: i64 = 1;
pub const MOST_ENERGY: i64 = 10;
/// The Contrast at which an energy curve's steps are as written.
const PLAIN_CONTRAST: i64 = 5;
/// The least and the most Contrast a person may give a song.
pub(crate) const LEAST_CONTRAST: i64 = 1;
pub(crate) const MOST_CONTRAST: i64 = 10;
/// How far under the peak the valley before it falls, and the first chorus stays.
pub const VALLEY_UNDER_PEAK: i64 = 3;
pub const FIRST_CHORUS_UNDER_PEAK: i64 = 2;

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

/// Whether the band's loudness changes inside a section: it stays level, rises through the section, as into a chorus,
/// or falls through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergyDirection {
    Falling,
    Level,
    Rising,
}

/// Every direction, in the order a person picks among them, each by the name a person sees.
impl ClosedSet for EnergyDirection {
    const ALL: &'static [EnergyDirection] =
        &[EnergyDirection::Falling, EnergyDirection::Level, EnergyDirection::Rising];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_DIRECTION_FALLING,
        labels::MSG_WIZARD_DIRECTION_STEADY,
        labels::MSG_WIZARD_DIRECTION_RISING,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl EnergyDirection {
    /// The direction of a kind of section where a person chooses none: a pre-chorus rises into its chorus.
    pub(crate) fn of_part(part: SectionKind) -> EnergyDirection {
        match part {
            SectionKind::PreChorus => EnergyDirection::Rising,
            _ => EnergyDirection::Level,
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

/// A step of an energy curve: levels above the written one, fewer than none under it; or levels under the peak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CurveStep {
    Above(i64),
    UnderPeak(i64),
}

use CurveStep::{Above, UnderPeak};

/// The steps of a kind of section: at its first return, its second, any later one, and its last where it returns.
type PartSteps = [CurveStep; LAST + 1];
const SECOND: usize = 1;
const LATER: usize = 2;
const LAST: usize = 3;

/// The same step at every return.
const fn throughout(step: CurveStep) -> PartSteps {
    [step; LAST + 1]
}

const LEVEL: PartSteps = throughout(Above(0));

/// An energy curve's steps, a row a kind of section.
struct CurveSteps {
    intro: PartSteps,
    verse: PartSteps,
    pre_chorus: PartSteps,
    chorus: PartSteps,
    bridge: PartSteps,
    solo: PartSteps,
    ending: PartSteps,
}

/// A step higher at each return, the last chorus the peak (WIZ-47.4): the rise most of the curves below are a change of.
const STEPPED_RISE: CurveSteps = CurveSteps {
    intro: LEVEL,
    verse: [Above(0), Above(1), Above(2), Above(1)],
    pre_chorus: [Above(0), Above(1), Above(2), Above(1)],
    chorus: [Above(0), Above(1), Above(2), UnderPeak(0)],
    bridge: [Above(0), Above(1), Above(1), Above(1)],
    solo: [Above(0), Above(1), Above(2), Above(2)],
    ending: LEVEL,
};

/// Each energy curve's steps, in the order of the curves (judgment, from the arranging notes, WIZ-47.4).
const CURVES: [CurveSteps; 10] = [
    STEPPED_RISE,
    // Gradual build: starting under the written levels and climbing through every section to the last chorus.
    CurveSteps {
        intro: throughout(Above(-1)),
        verse: [Above(-1), Above(0), Above(1), Above(1)],
        pre_chorus: [Above(-1), Above(0), Above(1), Above(1)],
        chorus: [Above(-1), Above(1), Above(2), UnderPeak(0)],
        bridge: throughout(Above(1)),
        solo: [Above(1), Above(2), Above(2), Above(2)],
        ending: throughout(Above(1)),
    },
    // Strong opening: the intro a level under the peak, then down to the verse.
    CurveSteps {
        intro: throughout(UnderPeak(1)),
        verse: [Above(0), Above(1), Above(1), Above(1)],
        pre_chorus: [Above(0), Above(1), Above(1), Above(1)],
        chorus: [Above(0), Above(0), Above(1), UnderPeak(0)],
        bridge: LEVEL,
        solo: [Above(0), Above(1), Above(1), Above(1)],
        ending: throughout(Above(1)),
    },
    // High-energy choruses: every chorus near the peak, every other section at its written level.
    CurveSteps {
        intro: LEVEL,
        verse: LEVEL,
        pre_chorus: LEVEL,
        chorus: [UnderPeak(2), UnderPeak(1), UnderPeak(1), UnderPeak(0)],
        bridge: LEVEL,
        solo: LEVEL,
        ending: LEVEL,
    },
    // Layered build: from few players to all of them, a player more at each section.
    CurveSteps {
        intro: throughout(Above(-2)),
        verse: [Above(-2), Above(-1), Above(1), Above(1)],
        pre_chorus: [Above(-1), Above(0), Above(1), Above(1)],
        chorus: [Above(-1), Above(0), Above(1), UnderPeak(0)],
        bridge: LEVEL,
        solo: [Above(1), Above(1), Above(2), Above(2)],
        ending: throughout(Above(1)),
    },
    // Two drops: a first climb to the second chorus, a fall, and a second climb to the last.
    CurveSteps {
        intro: LEVEL,
        verse: [Above(0), Above(1), Above(-1), Above(-1)],
        pre_chorus: [Above(0), Above(1), Above(-1), Above(0)],
        chorus: [Above(1), UnderPeak(1), Above(0), UnderPeak(0)],
        bridge: throughout(Above(-1)),
        solo: [Above(-1), Above(0), Above(0), Above(1)],
        ending: LEVEL,
    },
    // Extended breakdown: a stepped rise with the bridge or the solo broken down to few players.
    CurveSteps { bridge: throughout(Above(-2)), solo: throughout(Above(-2)), ..STEPPED_RISE },
    // Peak, quiet ending: a stepped rise, then down to the quietest.
    CurveSteps { ending: throughout(Above(-4)), ..STEPPED_RISE },
    // Swell and fade: up to the peak at the middle of the song, then down again.
    CurveSteps {
        intro: LEVEL,
        verse: [Above(0), Above(1), Above(0), Above(-1)],
        pre_chorus: [Above(0), Above(1), Above(0), Above(0)],
        chorus: [Above(0), UnderPeak(1), UnderPeak(0), Above(1)],
        bridge: throughout(Above(1)),
        solo: [Above(1), UnderPeak(0), UnderPeak(1), Above(1)],
        ending: throughout(Above(-2)),
    },
    // Steady: every section at its written level, the last chorus a level over the rest.
    CurveSteps {
        intro: LEVEL,
        verse: LEVEL,
        pre_chorus: LEVEL,
        chorus: [Above(0), Above(0), Above(0), Above(1)],
        bridge: LEVEL,
        solo: LEVEL,
        ending: LEVEL,
    },
];

impl CurveSteps {
    /// The steps of a kind of section.
    fn of(&self, part: SectionKind) -> &PartSteps {
        match part {
            SectionKind::Intro => &self.intro,
            SectionKind::Verse => &self.verse,
            SectionKind::PreChorus => &self.pre_chorus,
            SectionKind::Chorus => &self.chorus,
            SectionKind::Bridge => &self.bridge,
            SectionKind::Solo => &self.solo,
            SectionKind::Ending => &self.ending,
        }
    }

    /// Whether the curve puts a song's last chorus at the peak.
    fn peaks_at_the_last_chorus(&self) -> bool {
        self.chorus[LAST] == UnderPeak(0)
    }
}

impl EnergyCurve {
    fn steps(self) -> &'static CurveSteps {
        &CURVES[self.index()]
    }

    /// Whether the curve puts a song's last chorus at the peak.
    pub fn peaks_at_the_last_chorus(self) -> bool {
        self.steps().peaks_at_the_last_chorus()
    }

    /// Whether a kind of section breaks down in the curve, the bass and the drums out for its first half.
    pub(crate) fn breaks_down(self, part: SectionKind) -> bool {
        self == EnergyCurve::ExtendedBreakdown
            && matches!(part, SectionKind::Bridge | SectionKind::Solo)
    }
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
        let mut energies: Vec<i64> =
            (0..self.form.len()).map(|place| self.stepped_level(place)).collect();
        if self.energy_curve.peaks_at_the_last_chorus() {
            self.clear_room_for_the_peak(&mut energies);
        }
        energies
    }

    /// The level written for a section's kind plus the curve's step for this return of it, or the levels the curve puts
    /// it under the peak.
    fn stepped_level(&self, place: usize) -> i64 {
        let part = self.form[place].part;
        let steps = self.energy_curve.steps().of(part);
        let level = match steps[self.return_index(place)] {
            Above(step) => self.levels.of(part) + self.contrasted(step),
            UnderPeak(step) => self.levels.peak - self.contrasted(step),
        };
        level.clamp(LEAST_ENERGY, MOST_ENERGY)
    }

    /// Which of a kind's returns a section is, as the steps of a kind are listed.
    fn return_index(&self, place: usize) -> usize {
        let is_like = |section: &FormSection| section.part == self.form[place].part;
        let before = self.form[..place].iter().filter(|section| is_like(section)).count();
        let returns_later = self.form[place + 1..].iter().any(is_like);
        match before {
            0 => 0,
            _ if !returns_later => LAST,
            SECOND => SECOND,
            _ => LATER,
        }
    }

    /// A step made wider by a Contrast over the plain one and narrower by one under it, to the nearest level.
    fn contrasted(&self, step: i64) -> i64 {
        let half = PLAIN_CONTRAST / 2;
        step.signum() * ((step.abs() * self.contrast + half) / PLAIN_CONTRAST)
    }

    /// The section before the last chorus a valley under the peak, and the first chorus of more than one under it.
    fn clear_room_for_the_peak(&self, energies: &mut [i64]) {
        let is_chorus = |section: &FormSection| section.part == SectionKind::Chorus;
        let choruses =
            self.form.iter().position(is_chorus).zip(self.form.iter().rposition(is_chorus));
        let Some((first, last)) = choruses.filter(|(first, last)| first < last) else { return };
        let under = |levels: i64| (self.levels.peak - levels).max(LEAST_ENERGY);
        energies[last - 1] = energies[last - 1].min(under(VALLEY_UNDER_PEAK));
        energies[first] = energies[first].min(under(FIRST_CHORUS_UNDER_PEAK));
    }
}
