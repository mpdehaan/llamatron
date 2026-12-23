// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads how loud each drum's hits are and how far they stand over everything else that sounds at that moment: the first
//! 100 ms of each hit, K-weighted as Recommendation ITU-R BS.1770-4 weighs a block of 400 ms, whole and between 2 and
//! 5 kHz, where the ear is most sensitive (the equal-loudness contours of ISO 226) and a sharp drum is heard first. A
//! track is played alone whole, so a hit of a kit holds whatever other drum of the kit is struck with it.

use std::collections::BTreeMap;
use std::ops::Range;

use llamatron_model::objects::ids::TrackId;
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::utils::pairs::lookup;
use llamatron_synthesis::dsp::testing::loudness::{lufs, WeightedSound};

use super::stems::{PlayedScene, Stems};

/// The band a sharp drum is heard in, and how much of a hit is read.
pub(super) const PRESENCE_HERTZ: Range<f64> = 2000.0..5000.0;
const HIT_SECONDS: f64 = 0.1;
/// The level under which what else sounds counts as silence, the absolute gate of the loudness standard.
const SILENT_REST: f64 = -70.0;

/// Something read of a hit, over every frequency and between 2 and 5 kHz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HitReading {
    pub(crate) whole: f64,
    pub(crate) presence: f64,
}

/// A drum's hits in one scene, the middle one of them: the scene by its place, how many there are, their velocity, their
/// level in LUFS and by how much that passes everything else that sounds at that moment, in decibels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrumHits {
    pub(crate) drum: String,
    pub(crate) scene: usize,
    pub(crate) count: usize,
    pub(crate) velocity: f64,
    pub(crate) level: HitReading,
    pub(crate) over_the_rest: HitReading,
}

/// One hit a drum track strikes: the track by its place among those that sound, the scene by its place, which drum it
/// is, and when it is struck.
pub(super) struct DrumStrike {
    track: usize,
    scene: usize,
    drum: String,
    velocity: i64,
    seconds: f64,
}

/// Every hit of every drum track.
pub(super) fn drum_strikes(
    stems: &Stems,
    sounding: &[TrackId],
    scenes: &[PlayedScene],
) -> Result<Vec<DrumStrike>, String> {
    let mut strikes = Vec::new();
    for (place, track) in sounding.iter().enumerate() {
        let column = stems
            .song()
            .columns
            .iter()
            .find(|column| column.id == *track);
        let Some(column) = column.filter(|column| column.drum) else {
            continue;
        };
        let is_one_drum = stems.is_one_drum(*track);
        for note in stems.strikes(*track)? {
            strikes.push(DrumStrike {
                track: place,
                scene: scenes
                    .partition_point(|scene| scene.start <= note.seconds)
                    .max(1)
                    - 1,
                drum: if is_one_drum {
                    column.name.clone()
                } else {
                    drum_name(note.pitch)
                },
                velocity: note.velocity,
                seconds: note.seconds,
            });
        }
    }
    Ok(strikes)
}

/// General MIDI's name of a drum, or its note's number where it names none.
pub(super) fn drum_name(pitch: i64) -> String {
    lookup(MSG_DRUM_NAMES, &pitch).map_or(pitch.to_string(), |name| name.to_string())
}

/// How strong a track's sound is at each hit.
pub(super) fn powers_at(
    strikes: &[DrumStrike],
    whole: &WeightedSound,
    presence: &WeightedSound,
) -> Vec<HitReading> {
    let read = |strike: &DrumStrike| {
        let hit = strike.seconds..strike.seconds + HIT_SECONDS;
        HitReading {
            whole: whole.power(&hit),
            presence: presence.power(&hit),
        }
    };
    strikes.iter().map(read).collect()
}

/// A track's hits by scene and drum, from how strong every track is at every hit.
pub(super) fn hits_of(
    track: usize,
    strikes: &[DrumStrike],
    powers: &[Vec<HitReading>],
) -> Vec<DrumHits> {
    let mut struck: BTreeMap<(usize, &str), Vec<usize>> = BTreeMap::new();
    let own = strikes
        .iter()
        .enumerate()
        .filter(|(_, strike)| strike.track == track);
    for (place, strike) in own {
        struck
            .entry((strike.scene, &strike.drum))
            .or_default()
            .push(place);
    }
    let hits = struck.into_iter().map(|((scene, drum), places)| {
        let middle = |read: &dyn Fn(usize) -> f64| middle(places.iter().map(|place| read(*place)));
        let whole = |power: &HitReading| power.whole;
        let presence = |power: &HitReading| power.presence;
        let level = |part: Part, place: usize| lufs(part(&powers[track][place]));
        let over = |part: Part, place: usize| {
            let others = powers
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != track);
            let rest = others.map(|(_, powers)| part(&powers[place])).sum();
            level(part, place) - lufs(rest).max(SILENT_REST)
        };
        DrumHits {
            drum: drum.to_string(),
            scene,
            count: places.len(),
            velocity: middle(&|place| strikes[place].velocity as f64),
            level: HitReading {
                whole: middle(&|place| level(whole, place)),
                presence: middle(&|place| level(presence, place)),
            },
            over_the_rest: HitReading {
                whole: middle(&|place| over(whole, place)),
                presence: middle(&|place| over(presence, place)),
            },
        }
    });
    hits.collect()
}

/// The part of a hit's strength that is read.
type Part = fn(&HitReading) -> f64;

/// The middle one of some numbers, of which there is one or more.
fn middle(numbers: impl Iterator<Item = f64>) -> f64 {
    let mut numbers: Vec<f64> = numbers.collect();
    numbers.sort_by(f64::total_cmp);
    numbers[numbers.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEAR: f64 = 0.001;
    const SNARE: &str = "acoustic snare";
    const VELOCITIES: [i64; 2] = [90, 80];
    /// The power of a hit, and of each of the two players the first one stands over: together a tenth of it.
    const HIT_POWER: f64 = 0.1;
    const PLAYER_POWER: f64 = 0.005;
    const OVER_THE_PLAYERS: f64 = 10.0;
    /// What the hit's power is in LUFS: ten times its logarithm, less 0.691.
    const HIT_LEVEL: f64 = -10.691;
    /// What a hit with nothing else sounding is read against: the level under which a sound is silence.
    const SILENCE: f64 = -70.0;

    fn strike(track: usize, velocity: i64) -> DrumStrike {
        DrumStrike {
            track,
            scene: 0,
            drum: SNARE.to_string(),
            velocity,
            seconds: 0.0,
        }
    }

    fn reading(power: f64) -> HitReading {
        HitReading {
            whole: power,
            presence: power,
        }
    }

    #[test]
    fn a_hit_is_read_against_everything_else_that_sounds() {
        let strikes = [strike(0, VELOCITIES[0]), strike(1, VELOCITIES[1])];
        let powers = [
            vec![reading(HIT_POWER), reading(0.0)],
            vec![reading(PLAYER_POWER), reading(HIT_POWER)],
            vec![reading(PLAYER_POWER), reading(0.0)],
        ];
        let hits = hits_of(0, &strikes, &powers);
        assert_eq!((hits.len(), hits[0].count), (1, 1));
        assert!((hits[0].velocity - VELOCITIES[0] as f64).abs() < NEAR);
        assert!((hits[0].over_the_rest.whole - OVER_THE_PLAYERS).abs() < NEAR);
        assert!((hits[0].over_the_rest.presence - OVER_THE_PLAYERS).abs() < NEAR);
        assert!((hits[0].level.whole - HIT_LEVEL).abs() < NEAR);
        let alone = hits_of(1, &strikes, &powers);
        assert!((alone[0].over_the_rest.whole - (HIT_LEVEL - SILENCE)).abs() < NEAR);
    }
}
