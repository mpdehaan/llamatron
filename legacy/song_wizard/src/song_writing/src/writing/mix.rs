// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud each of a made song's tracks is against the others, so that no player alone is most of the band's sound and
//! the tune is louder than it: each track's own Velocity, by its General MIDI sound, and the submixer it plays into, a
//! driven guitar's and the lead's turned down. The amounts are measured: each player's loudness alone in songs of every
//! style, against the kick's, taken to a few decibels over it for the chords and under it for what lies behind them.

use std::ops::RangeInclusive;

use llamatron_synthesis::mixers::{MixerPlace, FIRST_SUBMIXER};

use crate::band::PlayerRole;

/// The General MIDI electric guitars, counted from 1: jazz, clean, muted, overdriven, distortion and harmonics.
pub(super) const ELECTRIC_GUITARS: RangeInclusive<i64> = 27..=32;

/// A track's Velocity, in percent, where its sound is as loud as the kick against it should be.
const EVEN_VELOCITY: i64 = 100;
/// The tune's track's Velocity, in percent: over the band.
pub(super) const TUNE_VELOCITY: i64 = 120;
/// The Velocity, in percent, of a player's track by its General MIDI sound, where the sound is louder or quieter than its
/// place in the band: pianos, organs, strings and voices.
const SOUND_VELOCITIES: [(RangeInclusive<i64>, i64); 5] =
    [(1..=8, 80), (17..=18, 58), (19..=19, 65), (41..=52, 82), (53..=55, 72)];

/// How loud a submixer passes its group, in percent: as it is, and what a driven guitar's sound and a driven lead's are
/// turned down to.
const EVEN_VOLUME: i64 = 100;
const DRIVEN_CHORDS_VOLUME: i64 = 28;
const DRIVEN_LEAD_VOLUME: i64 = 32;

/// How loud a made song's master mixer passes the whole band, in percent, about 1.5 dB under full, so that the limiter
/// after it has room.
pub(super) const MASTER_VOLUME: i64 = 84;

/// A submixer the wizard mixes with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MixGroup {
    Band,
    DrivenChords,
    DrivenLead,
    Tune,
}

/// Every group, in the submixers' order.
pub(super) const MIX_GROUPS: [MixGroup; 4] =
    [MixGroup::Band, MixGroup::DrivenChords, MixGroup::DrivenLead, MixGroup::Tune];

impl MixGroup {
    /// The group a player's track plays into: an electric guitar's drive makes it many times louder than the rest.
    pub(super) fn of_player(role: PlayerRole, sound: i64) -> MixGroup {
        match role {
            PlayerRole::LeadFills if ELECTRIC_GUITARS.contains(&sound) => MixGroup::DrivenLead,
            PlayerRole::Chords | PlayerRole::Texture if ELECTRIC_GUITARS.contains(&sound) => {
                MixGroup::DrivenChords
            }
            _ => MixGroup::Band,
        }
    }

    fn index(self) -> usize {
        MIX_GROUPS.iter().position(|group| *group == self).unwrap_or(0)
    }

    pub(super) fn place(self) -> MixerPlace {
        MixerPlace::Submixer(self.index())
    }

    /// The submixer's number, as an instrument's Mixer names it.
    pub(super) fn number(self) -> i64 {
        self.index() as i64 + FIRST_SUBMIXER
    }

    /// How loud the submixer passes the group, in percent.
    pub(super) fn volume(self) -> i64 {
        match self {
            MixGroup::Band | MixGroup::Tune => EVEN_VOLUME,
            MixGroup::DrivenChords => DRIVEN_CHORDS_VOLUME,
            MixGroup::DrivenLead => DRIVEN_LEAD_VOLUME,
        }
    }
}

/// A player's track's Velocity, in percent, by its General MIDI sound.
pub(super) fn player_velocity(sound: i64) -> i64 {
    let of_sound = SOUND_VELOCITIES.iter().find(|(sounds, _)| sounds.contains(&sound));
    of_sound.map_or(EVEN_VELOCITY, |(_, velocity)| *velocity)
}
