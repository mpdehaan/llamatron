// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The last chorus dressed (WIZ-59.49): in a style that changes key, some songs set the last chorus's scene and every
//! scene after it to a scale a whole step above the song's, and the scenes before keep the song's; a style that never
//! changes key keeps its scale; and the lead plays its own pattern in the last chorus.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::genre_names::{ARENA_ROCK, BLUES, ROCK, SHUFFLE};
use llamatron_strings::song_wizard::MSG_WIZARD_LEAD_TRACK;
use llamatron_wizard::chart::{Chart, Choices, Part};
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::Subgenre;

const SONG: &str = "made by the wizard";
const SEEDS: std::ops::Range<i64> = 1..13;

/// A made song's chart and set.
fn made(subgenre: &'static Subgenre, seed: i64) -> (Chart, Setlist) {
    let choices = Choices::new(subgenre, seed);
    let empty = Setlist::empty().expect("an empty set");
    let set = make_song(&empty, &choices, SONG).expect("the made song");
    (Chart::write(&choices), set)
}

/// Each scene's own scale's name, in order.
fn scene_scales(set: &Setlist) -> Vec<Option<String>> {
    let song = set.song(SONG).expect("the song");
    song.scenes()
        .iter()
        .map(|scene| scene.scale_name())
        .collect()
}

/// The place of a song's last chorus, where its chorus returns.
fn last_chorus(chart: &Chart) -> Option<usize> {
    let choruses = chart
        .sections
        .iter()
        .filter(|section| section.part == Part::Chorus)
        .count();
    let place = chart
        .sections
        .iter()
        .rposition(|section| section.part == Part::Chorus);
    place.filter(|_| choruses > 1)
}

#[test]
fn a_song_that_changes_key_does_so_from_its_last_chorus_on() {
    let arena_rock = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    let mut raised = 0;
    for seed in SEEDS {
        let (chart, set) = made(arena_rock, seed);
        let Some(raised_key) = chart.frame.raised_key else {
            assert!(
                scene_scales(&set).iter().all(Option::is_none),
                "seed {seed}"
            );
            continue;
        };
        raised += 1;
        let from = last_chorus(&chart).expect("a song that changes key has a returning chorus");
        let scales = scene_scales(&set);
        assert!(scales[..from].iter().all(Option::is_none), "seed {seed}");
        let lifted = scales[from..].iter().flatten();
        assert!(
            lifted.clone().count() == scales.len() - from,
            "seed {seed}: {scales:?}"
        );
        assert!(
            lifted
                .into_iter()
                .all(|scale| scale.starts_with(raised_key)),
            "seed {seed}: {raised_key}"
        );
    }
    assert!(raised > 0, "some arena rock song changes key");
}

#[test]
fn a_style_that_never_changes_key_keeps_its_scale() {
    let shuffle = presets_of(BLUES, SHUFFLE).expect("the wizard writes the shuffle");
    for seed in SEEDS {
        let (chart, set) = made(shuffle, seed);
        assert_eq!(chart.frame.raised_key, None, "seed {seed}");
        assert!(
            scene_scales(&set).iter().all(Option::is_none),
            "seed {seed}"
        );
    }
}

#[test]
fn the_lead_plays_its_own_pattern_in_the_last_chorus() {
    let arena_rock = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    for seed in SEEDS {
        let (chart, set) = made(arena_rock, seed);
        let Some(place) = last_chorus(&chart) else {
            continue;
        };
        let song = set.song(SONG).expect("the song");
        let Some(clip) = song.scenes()[place].clip_slot(MSG_WIZARD_LEAD_TRACK) else {
            continue;
        };
        let pattern = clip.first_pattern_name();
        let shared_elsewhere = song
            .scenes()
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != place)
            .filter_map(|(_, scene)| scene.clip_slot(MSG_WIZARD_LEAD_TRACK))
            .any(|other| other.first_pattern_name() == pattern);
        assert!(!shared_elsewhere, "seed {seed}: {pattern}");
    }
}
