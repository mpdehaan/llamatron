// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What identifies arena rock, held on the songs the wizard makes, as the pattern editor shows them (SW17): the
//! guitar plays power chords, palm-muted in the first verse and ringing at least twice as long in the last chorus;
//! the chorus has more players than the verse; the drummer keeps time on another cymbal in the chorus; the backing
//! voices sing only in the last chorus; and the lead plays every solo.

use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{Omission, Row};
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HATS_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_VOICES_TRACK,
};
use llamatron_wizard::chart::{Chart, Choices, Part};
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::make_song;
use llamatron_wizard::touch::MUTED_GATE;

const SONG: &str = "arena rock song";
const SEEDS: [i64; 6] = [1, 2, 3, 17, 404, 90_210];
/// How many times longer the last chorus's guitar notes are than the first verse's, at least (WIZ-21.16).
const CHORUS_RINGS_LONGER: f64 = 2.0;
/// The share of the first verse's guitar strokes that are palm-muted, at least.
const MUTED_SHARE: f64 = 0.5;
/// A muted stroke counts as half an eighth long.
const MUTED_LENGTH: f64 = 0.5;

/// An arena rock song made under a seed: its chart and the set holding it.
#[cfg(test)]
fn made(seed: i64) -> (Chart, Setlist) {
    let subgenre = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
    let choices = Choices::new(subgenre, seed);
    let empty = Setlist::empty().expect("an empty set");
    let set = make_song(&empty, &choices, SONG).expect("the made song");
    (Chart::write(&choices), set)
}

/// The pattern a track plays in a scene, where it plays.
#[cfg(test)]
fn pattern_in<'s>(set: &'s Setlist, scene: usize, track: &str) -> Option<&'s Pattern> {
    let song = set.song(SONG)?;
    let names = song.scenes()[scene].clip_slot(track)?.pattern_names();
    set.pattern(names.first()?)
}

/// The place of the first and the last section of a kind.
#[cfg(test)]
fn first_and_last(chart: &Chart, part: Part) -> (usize, usize) {
    let places: Vec<usize> = (0..chart.sections.len())
        .filter(|place| chart.sections[*place].part == part)
        .collect();
    (places[0], places[places.len() - 1])
}

/// The steps of a pattern that sound.
#[cfg(test)]
fn sounding(pattern: &Pattern) -> Vec<usize> {
    (0..pattern.step_count() as usize)
        .filter(|step| pattern.has_sound(*step))
        .collect()
}

/// Whether a step of a row holds a text.
#[cfg(test)]
fn holds(pattern: &Pattern, row: &str, step: usize, text: &str) -> bool {
    let value = pattern.row(row).and_then(|values| values.get(step));
    value.and_then(|value| value.as_str()) == Some(text)
}

/// A stroke's length in eighths: half an eighth where muted, else its step and every tied step after it.
#[cfg(test)]
fn stroke_length(pattern: &Pattern, step: usize) -> f64 {
    if holds(pattern, Row::GATE, step, MUTED_GATE) {
        return MUTED_LENGTH;
    }
    let ties = pattern.row(Row::TIE).unwrap_or(&[]);
    let after = ties.get(step + 1..).unwrap_or(&[]);
    let tied = after.iter().take_while(|tie| tie.is_true()).count();
    (1 + tied) as f64
}

/// The mean length of a pattern's strokes, in eighths.
#[cfg(test)]
fn mean_length(pattern: &Pattern) -> f64 {
    let steps = sounding(pattern);
    let total: f64 = steps.iter().map(|step| stroke_length(pattern, *step)).sum();
    total / steps.len() as f64
}

/// How many pitched players have a clip in a scene, the guide and the tune aside.
#[cfg(test)]
fn players_in(chart: &Chart, set: &Setlist, scene: usize) -> usize {
    chart
        .band
        .iter()
        .filter(|member| pattern_in(set, scene, member.style.track).is_some())
        .count()
}

#[test]
fn the_guitar_plays_only_power_chords() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        for scene in 0..chart.sections.len() {
            let Some(pattern) = pattern_in(&set, scene, MSG_WIZARD_GUITAR_TRACK) else {
                continue;
            };
            for step in sounding(pattern) {
                assert!(
                    holds(pattern, Row::OMIT, step, Omission::NO_THIRD),
                    "seed {seed}, scene {scene}, step {step}"
                );
            }
        }
    }
}

#[test]
fn the_first_verse_guitar_is_palm_muted() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let pattern = pattern_in(&set, verse, MSG_WIZARD_GUITAR_TRACK).expect("the verse guitar");
        let steps = sounding(pattern);
        let muted = steps
            .iter()
            .filter(|step| holds(pattern, Row::GATE, **step, MUTED_GATE))
            .count();
        assert!(
            muted as f64 >= steps.len() as f64 * MUTED_SHARE,
            "seed {seed}: {muted} of {}",
            steps.len()
        );
    }
}

#[test]
fn the_last_chorus_guitar_rings_twice_as_long_as_the_first_verse() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let (_, chorus) = first_and_last(&chart, Part::Chorus);
        let verse_guitar = pattern_in(&set, verse, MSG_WIZARD_GUITAR_TRACK);
        let chorus_guitar = pattern_in(&set, chorus, MSG_WIZARD_GUITAR_TRACK);
        let verse_length = mean_length(verse_guitar.expect("the first verse's guitar"));
        let chorus_length = mean_length(chorus_guitar.expect("the last chorus's guitar"));
        assert!(
            chorus_length >= verse_length * CHORUS_RINGS_LONGER,
            "seed {seed}: {chorus_length} against {verse_length}"
        );
    }
}

#[test]
fn the_last_chorus_has_more_players_than_the_first_verse() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let (_, chorus) = first_and_last(&chart, Part::Chorus);
        assert!(
            players_in(&chart, &set, chorus) > players_in(&chart, &set, verse),
            "seed {seed}"
        );
    }
}

#[test]
fn the_chorus_keeps_time_off_the_closed_hats() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let (_, chorus) = first_and_last(&chart, Part::Chorus);
        assert!(
            pattern_in(&set, verse, MSG_WIZARD_HATS_TRACK).is_some(),
            "seed {seed}: verse hats"
        );
        let chorus_hats = pattern_in(&set, chorus, MSG_WIZARD_HATS_TRACK);
        let verse_hats = pattern_in(&set, verse, MSG_WIZARD_HATS_TRACK);
        assert_ne!(chorus_hats, verse_hats, "seed {seed}");
    }
}

#[test]
fn the_backing_voices_sing_only_in_the_last_chorus() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (_, last_chorus) = first_and_last(&chart, Part::Chorus);
        for scene in 0..chart.sections.len() {
            let sings = pattern_in(&set, scene, MSG_WIZARD_VOICES_TRACK).is_some();
            let in_last_chorus = scene == last_chorus;
            let ending = chart.sections[scene].part == Part::Ending;
            assert!(
                sings == in_last_chorus || ending,
                "seed {seed}, scene {scene}"
            );
        }
    }
}

#[test]
fn the_lead_plays_every_solo() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        for (scene, section) in chart.sections.iter().enumerate() {
            if section.part != Part::Solo {
                continue;
            }
            assert!(
                pattern_in(&set, scene, MSG_WIZARD_LEAD_TRACK).is_some(),
                "seed {seed}"
            );
        }
    }
}
