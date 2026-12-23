// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The change of level between two sections is told by its causes, which add up to it, as the players' shares do.

use super::constants::{BASS, ORGAN, PLAYER as GUITAR};
use super::sketch::sketched_songs;
use crate::song_measures::heard::StyleSongs;
use crate::song_measures::joins::{joins, LevelStep};

/// How near a number worked out by hand a reading must be.
const NEAR: f64 = 0.001;

/// Two sections: the guitar rises tenfold in power, the bass stays and an organ comes in as loud as the bass. The band's
/// levels are the players' powers together.
const GUITAR_RISES: &str = "verse 4 loud -16.9897 -16.9897 -16.9897 \
| guitar loud -20 -20 -20 0+12=60@60 | bass loud -20 -20 -20 0+12=40@80 \
// chorus 4 loud -9.20819 -9.20819 -9.20819 \
| guitar loud -10 -10 -10 0+12=60@120 | bass loud -20 -20 -20 0+12=40@80 | organ loud -20 -20 -20 0+12=60@100";

/// The band gains 0.10 of power, from 0.02 to 0.12: nine tenths of it are the guitar's, a tenth the organ's.
const BANDS_CHANGE: f64 = 7.78151;
const GUITARS_SHARE: f64 = 7.00336;
const ORGANS_SHARE: f64 = 0.77815;
/// The guitar's own rise, tenfold in power.
const GUITARS_RISE: f64 = 10.0;
/// The band's mean velocity goes from 70 to 100, and each note's distance is taken from 85, the middle of the two: the
/// guitar's note is 25 under it, then 35 over it; the bass's 5 under it twice; the organ's 15 over it.
const VELOCITY_CHANGE: f64 = 30.0;
const VELOCITY_SHARES: [(&str, f64); 3] = [
    (GUITAR, 35.0 / 3.0 + 25.0 / 2.0),
    (BASS, -5.0 / 3.0 + 5.0 / 2.0),
    (ORGAN, 15.0 / 3.0),
];
/// How much of the chorus's level goes with every note at one velocity, and what the guard takes of what is heard.
const BY_VELOCITY: f64 = 2.0;
const BY_THE_GUARD: f64 = -1.0;

fn assert_near(read: Option<f64>, known: f64) {
    assert!(
        read.is_some_and(|read| (read - known).abs() < NEAR),
        "read {read:?}, known {known}"
    );
}

fn only_join(style: &StyleSongs) -> LevelStep<'_> {
    joins(&style.songs[0])[0].1
}

#[test]
fn the_players_shares_add_up_to_the_change_of_level() {
    let style = sketched_songs(GUITAR_RISES);
    let join = only_join(&style);
    assert_near(join.change(), BANDS_CHANGE);
    assert_near(join.share_of(GUITAR), GUITARS_SHARE);
    assert_near(join.share_of(BASS), 0.0);
    assert_near(join.share_of(ORGAN), ORGANS_SHARE);
    assert_near(join.change_of(GUITAR), GUITARS_RISE);
    assert_eq!(
        join.change_of(ORGAN),
        None,
        "a player who comes in has no change of its own"
    );
}

#[test]
fn the_players_shares_of_velocity_add_up_to_the_change_of_the_bands_mean() {
    let style = sketched_songs(GUITAR_RISES);
    let join = only_join(&style);
    let mut together = 0.0;
    for (player, share) in VELOCITY_SHARES {
        assert_near(join.velocity_share_of(player), share);
        together += share;
    }
    assert_near(Some(together), VELOCITY_CHANGE);
}

#[test]
fn the_causes_of_a_change_of_level_add_up_to_it() {
    let mut style = sketched_songs(GUITAR_RISES);
    let chorus = style.songs[0].sections[1].levels.as_mut();
    let chorus = chorus.expect("the chorus's levels");
    chorus.at_one_velocity.opening -= BY_VELOCITY;
    chorus.heard.opening += BY_THE_GUARD;
    let causes = only_join(&style).causes();
    let causes = causes.expect("the join's causes");
    assert_near(Some(causes.velocity), BY_VELOCITY);
    assert_near(Some(causes.entries), ORGANS_SHARE);
    let by_the_notes = BANDS_CHANGE - BY_VELOCITY - ORGANS_SHARE;
    assert_near(Some(causes.notes), by_the_notes);
    assert_near(Some(causes.guard), BY_THE_GUARD);
}
