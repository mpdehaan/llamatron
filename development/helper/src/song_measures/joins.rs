// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The change of level between two sections of a song played offline, and what of it comes from the players' velocity,
//! from the notes they play, from who comes in or drops out, and from the guard that holds a loud output down.

use std::collections::BTreeSet;

use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::dsp::testing::loudness::power_at;

use super::heard::{mean, HeardClip, HeardSection, HeardSong};
use crate::sound_levels::levels::{BandLevels, SceneLevels};

/// The part of a section whose level is read.
type Stretch = fn(&SceneLevels) -> f64;

/// The decibels of a power decade.
const DECIBELS_A_DECADE: f64 = 10.0;

/// Two sections, one played after the other or compared with it, and the stretch of each that is read.
#[derive(Clone, Copy)]
pub(super) struct LevelStep<'s> {
    pub(super) before: &'s HeardSection,
    pub(super) after: &'s HeardSection,
    of_before: Stretch,
    of_after: Stretch,
}

/// Where a change of level comes from, in decibels, which add up to it.
#[derive(Clone, Copy, Debug)]
pub(super) struct StepCauses {
    /// What the patterns' velocities add: the change less the change with every note at one velocity.
    pub(super) velocity: f64,
    /// The notes the players in both sections play, how many and how long.
    pub(super) notes: f64,
    /// The players in one of the two sections alone.
    pub(super) entries: f64,
    /// The guard that holds a loud output down.
    pub(super) guard: f64,
}

impl<'s> LevelStep<'s> {
    /// The join of two sections: the last two bars of the first against the first two of the second.
    fn of_join(before: &'s HeardSection, after: &'s HeardSection) -> LevelStep<'s> {
        LevelStep {
            before,
            after,
            of_before: |levels| levels.closing,
            of_after: |levels| levels.opening,
        }
    }

    /// Two sections, each whole.
    pub(super) fn of_sections(before: &'s HeardSection, after: &'s HeardSection) -> LevelStep<'s> {
        LevelStep {
            before,
            after,
            of_before: |levels| levels.whole,
            of_after: |levels| levels.whole,
        }
    }

    /// How much louder the band is after the step as a person hears it, in decibels; none where the song was not played
    /// offline or one side is silent.
    pub(super) fn change(&self) -> Option<f64> {
        self.change_in(|levels| &levels.heard)
    }

    fn change_in(&self, band: fn(&BandLevels) -> &SceneLevels) -> Option<f64> {
        let before = (self.of_before)(band(self.before.levels.as_ref()?));
        let after = (self.of_after)(band(self.after.levels.as_ref()?));
        Some(after - before).filter(|change| change.is_finite())
    }

    /// Whether one player alone, or none, plays one of the two sections.
    pub(super) fn has_a_lone_player(&self) -> bool {
        self.before
            .sounding()
            .len()
            .min(self.after.sounding().len())
            <= 1
    }

    /// The names of the players in either section.
    pub(super) fn players(&self) -> BTreeSet<&'s str> {
        self.before
            .sounding()
            .union(&self.after.sounding())
            .copied()
            .collect()
    }

    /// The names of the players in one of the two sections alone.
    pub(super) fn entries(&self) -> BTreeSet<&'s str> {
        let (before, after) = (self.before.sounding(), self.after.sounding());
        before.symmetric_difference(&after).copied().collect()
    }

    /// The power of some players' sounds together before the step and after it.
    fn powers(&self, players: &BTreeSet<&str>) -> (f64, f64) {
        (
            power_of(self.before, players, self.of_before),
            power_of(self.after, players, self.of_after),
        )
    }

    /// How much of the change one player gives, in decibels: its part of the power the band gains or loses. The players'
    /// shares add up to the change of their sounds together.
    pub(super) fn share_of(&self, player: &str) -> Option<f64> {
        let (before, after) = self.powers(&self.players());
        let gained = after - before;
        if before <= 0.0 || after <= 0.0 || gained == 0.0 {
            return None;
        }
        let (own_before, own_after) = self.powers(&BTreeSet::from([player]));
        Some(decibels(after / before) * (own_after - own_before) / gained)
    }

    /// How much louder one player is alone, in decibels, where it plays in both sections.
    pub(super) fn change_of(&self, player: &str) -> Option<f64> {
        let (before, after) = self.powers(&BTreeSet::from([player]));
        let plays_in_both = [self.before, self.after]
            .iter()
            .all(|section| section.sounding().contains(player));
        (plays_in_both && before > 0.0 && after > 0.0).then(|| decibels(after / before))
    }

    /// How many points of the change of the band's mean velocity one player gives: its notes' distance from the middle of
    /// the two sections' means, spread over all the band's notes. The players' shares add up to the change.
    pub(super) fn velocity_share_of(&self, player: &str) -> Option<f64> {
        let means = [self.before.band_velocity()?, self.after.band_velocity()?];
        let [before, after] = [self.before, self.after].map(|section| {
            let band = section.clips.iter().filter(|clip| clip.is_of_the_band());
            let played = band.flat_map(|clip| clip.notes.iter().map(|note| (&clip.track, note)));
            mean(played.map(|(track, note)| {
                let distance = note.velocity as f64 - means.iter().sum::<f64>() / PAIR as f64;
                if track == player {
                    distance
                } else {
                    0.0
                }
            }))
        });
        Some(after? - before?)
    }

    /// Where the change comes from.
    pub(super) fn causes(&self) -> Option<StepCauses> {
        let unguarded = self.change_in(|levels| &levels.unguarded)?;
        let velocity = unguarded - self.change_in(|levels| &levels.at_one_velocity)?;
        let entries = self
            .entries()
            .into_iter()
            .filter_map(|player| self.share_of(player))
            .sum();
        Some(StepCauses {
            velocity,
            entries,
            notes: unguarded - velocity - entries,
            guard: self.change()? - unguarded,
        })
    }
}

/// The joins between a song's sections, in order, each with the place of the section after it.
pub(super) fn joins(song: &HeardSong) -> Vec<(usize, LevelStep<'_>)> {
    let pairs = song.sections.iter().zip(song.sections.iter().skip(1));
    let steps = pairs.map(|(before, after)| LevelStep::of_join(before, after));
    steps
        .enumerate()
        .map(|(place, step)| (place + 1, step))
        .collect()
}

/// The mean velocity of what a player plays in a section.
pub(super) fn velocity_in(section: &HeardSection, player: &str) -> Option<f64> {
    let clip = section.clips.iter().find(|clip| clip.track == player)?;
    mean(clip.notes.iter().map(|note| note.velocity as f64))
}

/// The power of some players' sounds together over a stretch of a section.
fn power_of(section: &HeardSection, players: &BTreeSet<&str>, stretch: Stretch) -> f64 {
    let among = |clip: &&HeardClip| players.contains(clip.track.as_str());
    let played = section
        .clips
        .iter()
        .filter(among)
        .filter_map(|clip| clip.played.as_ref());
    played.map(|played| power_at(stretch(&played.levels))).sum()
}

fn decibels(ratio: f64) -> f64 {
    DECIBELS_A_DECADE * ratio.log10()
}
