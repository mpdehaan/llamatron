// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What identifies arena rock, held on the songs the wizard makes, as the pattern editor shows them (SW17): the
//! guitar plays power chords, sounding only roots and fifths, through an Accompaniment in guitar mode and then its
//! Musician, its strokes palm-muted in the first verse and ringing at least twice as long in the last chorus; the
//! tune plays an octave above the guitars;
//! the chorus has more players than the verse; the drummer keeps time on another cymbal in the chorus; the backing
//! voices sing only in the last chorus; and the lead plays every solo.

use std::collections::BTreeSet;

use llamatron_engine::generators::parts::parts_of;
use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{
    AccompanimentSetting, InstrumentSetting, Omission, Row, Stroke, TrackSetting,
};
use llamatron_names::generator_names::{ACCOMPANIMENT, MUSICIAN, TIMING};
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};
use llamatron_names::spec;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HATS_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_TUNE_TRACK, MSG_WIZARD_VOICES_TRACK,
};
use llamatron_tests::{built_ins_of, ClipPlace};
use llamatron_wizard::chart::{Chart, Choices, Part};
use llamatron_wizard::genres::presets_of;
use llamatron_wizard::make_song;

const SONG: &str = "arena rock song";
/// An octave of a seven-note scale, in the scale steps a track's Transpose counts.
const OCTAVE_IN_SCALE_STEPS: i128 = 7;
/// The seed the made song is played under.
const RENDER_SEED: i64 = 7;
/// The pitch classes of a power chord: its root and its fifth.
const ROOT_AND_FIFTH: usize = 2;
const SEEDS: [i64; 2] = [1, 17];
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

/// The built-in generators a track's clip in a scene plays through, in the order they run, each its kind and its
/// settings.
#[cfg(test)]
fn generators_of<'s>(set: &'s Setlist, scene: usize, track: &str) -> Vec<(&'static str, &'s Data)> {
    let clip = ClipPlace {
        song: SONG,
        scene,
        track,
    };
    built_ins_of(set, &clip)
}

/// The kinds of generator a track's clip in a scene plays through, in the order they run.
#[cfg(test)]
fn kinds_of(set: &Setlist, scene: usize, track: &str) -> Vec<&'static str> {
    generators_of(set, scene, track)
        .into_iter()
        .map(|(kind, _)| kind)
        .collect()
}

/// The strokes of the Accompaniment a track's clip in a scene plays through.
#[cfg(test)]
fn strokes_of(set: &Setlist, scene: usize, track: &str) -> Vec<String> {
    let generators = generators_of(set, scene, track);
    let Some((_, settings)) = generators.iter().find(|(kind, _)| *kind == ACCOMPANIMENT) else {
        return Vec::new();
    };
    settings
        .get(AccompanimentSetting::BAR)
        .and_then(|bar| bar.as_list())
        .unwrap_or(&[])
        .iter()
        .filter_map(|stroke| stroke.as_text())
        .collect()
}

/// The mean length of a bar's strokes, in eighths: a muted stroke half an eighth, any other ringing until the next.
#[cfg(test)]
fn mean_stroke_length(strokes: &[String]) -> f64 {
    let struck: Vec<usize> = (0..strokes.len())
        .filter(|place| strokes[*place] != Stroke::NOTHING)
        .collect();
    let lengths: Vec<f64> = struck
        .iter()
        .enumerate()
        .map(|(index, place)| match strokes[*place].as_str() {
            Stroke::MUTE => MUTED_LENGTH,
            _ => (struck.get(index + 1).copied().unwrap_or(strokes.len()) - place) as f64,
        })
        .collect();
    lengths.iter().sum::<f64>() / lengths.len() as f64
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

/// The pitch classes a track sounds in each bar of a scene.
#[cfg(test)]
fn classes_by_bar(grid: &Grid, scene: usize, track: &str) -> Vec<BTreeSet<i64>> {
    let Some(clip) = grid.rows[scene].clip_of(track) else {
        return Vec::new();
    };
    let sounds = clip.resolved_sounds().expect("the clip's sounds");
    let mut bars: Vec<BTreeSet<i64>> = Vec::new();
    for part in parts_of(&sounds).iter().filter(|part| part.is_note()) {
        let bar = part.start.floor() as usize;
        bars.resize(bars.len().max(bar + 1), BTreeSet::new());
        bars[bar].extend(
            part.notes()
                .iter()
                .map(|note| note.midi.rem_euclid(HALF_STEPS_PER_OCTAVE)),
        );
    }
    bars
}

#[test]
fn the_guitar_sounds_only_roots_and_fifths() {
    let (chart, set) = made(SEEDS[0]);
    let song = set.song(SONG).expect("the song");
    let grid = SongRealizer::new(&set, song, Some(RENDER_SEED))
        .render()
        .expect("the song plays");
    for (scene, section) in chart.sections.iter().enumerate() {
        if section.part == Part::Ending {
            continue;
        }
        for (bar, classes) in classes_by_bar(&grid, scene, MSG_WIZARD_GUITAR_TRACK)
            .iter()
            .enumerate()
        {
            assert!(
                classes.len() <= ROOT_AND_FIFTH,
                "scene {scene}, bar {bar}: {classes:?}"
            );
        }
    }
}

#[test]
fn the_guitar_plays_through_its_accompaniment_then_its_musician() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let kinds = kinds_of(&set, verse, MSG_WIZARD_GUITAR_TRACK);
        assert_eq!(kinds, vec![ACCOMPANIMENT, MUSICIAN], "seed {seed}");
    }
}

#[test]
fn every_drum_track_plays_through_the_drummers_musician() {
    let (chart, set) = made(SEEDS[0]);
    let (verse, _) = first_and_last(&chart, Part::Verse);
    assert_eq!(kinds_of(&set, verse, MSG_WIZARD_HATS_TRACK), vec![MUSICIAN]);
}

#[test]
fn every_drum_bar_accents_some_strokes_over_others() {
    let (chart, set) = made(SEEDS[0]);
    for (scene, section) in chart.sections.iter().enumerate() {
        if section.part == Part::Ending {
            continue;
        }
        let Some(hats) = pattern_in(&set, scene, MSG_WIZARD_HATS_TRACK) else {
            continue;
        };
        let mut velocities: Vec<i128> = hats
            .row(Row::VELOCITY)
            .unwrap_or(&[])
            .iter()
            .filter_map(Data::as_whole)
            .collect();
        velocities.sort_unstable();
        velocities.dedup();
        assert!(velocities.len() > 1, "scene {scene}: {velocities:?}");
    }
}

#[test]
fn no_clip_plays_an_empty_pattern() {
    for seed in SEEDS {
        let (_, set) = made(seed);
        let song = set.song(SONG).expect("the song");
        for scene in song.scenes() {
            for track in scene.track_names() {
                let names = scene.clip_slot(track).map(|clip| clip.pattern_names());
                let pattern = names
                    .and_then(|names| set.pattern(names.first()?))
                    .expect("the clip's pattern");
                let sounds =
                    (0..pattern.step_count() as usize).any(|step| pattern.holds_anything(step));
                assert!(sounds, "seed {seed}: {track}");
            }
        }
    }
}

#[test]
fn the_tune_plays_an_octave_above_the_rhythm_guitars() {
    let (_, set) = made(SEEDS[0]);
    let tune = set
        .song(SONG)
        .and_then(|song| song.track(MSG_WIZARD_TUNE_TRACK))
        .expect("the tune's track");
    let transpose = tune
        .stored_value(TrackSetting::TRANSPOSE)
        .and_then(Data::as_whole);
    assert_eq!(transpose, Some(OCTAVE_IN_SCALE_STEPS));
}

#[test]
fn the_organ_plays_through_the_rotating_speaker() {
    let (_, set) = made(SEEDS[0]);
    let organ = set
        .song(SONG)
        .and_then(|song| song.track(MSG_WIZARD_ORGAN_TRACK))
        .expect("the organ's track");
    let effects = organ
        .own_instrument()
        .stored_value(InstrumentSetting::SOUND)
        .and_then(|sound| sound.get(spec::EFFECTS))
        .and_then(|effects| effects.as_list())
        .unwrap_or(&[]);
    let first = effects.first().and_then(|block| block.get(spec::EFFECT));
    assert_eq!(first.and_then(|effect| effect.as_str()), Some(spec::ROTARY));
}

#[test]
fn the_melodic_lead_lays_back_through_timing() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (_, chorus) = first_and_last(&chart, Part::Chorus);
        let kinds = kinds_of(&set, chorus, MSG_WIZARD_LEAD_TRACK);
        assert_eq!(kinds.last().copied(), Some(TIMING), "seed {seed}");
    }
}

#[test]
fn the_first_verse_guitar_is_palm_muted() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let strokes: Vec<String> = strokes_of(&set, verse, MSG_WIZARD_GUITAR_TRACK)
            .into_iter()
            .filter(|stroke| *stroke != Stroke::NOTHING)
            .collect();
        let muted = strokes
            .iter()
            .filter(|stroke| *stroke == Stroke::MUTE)
            .count();
        assert!(
            muted as f64 >= strokes.len() as f64 * MUTED_SHARE,
            "seed {seed}: {strokes:?}"
        );
    }
}

#[test]
fn the_last_chorus_guitar_rings_twice_as_long_as_the_first_verse() {
    for seed in SEEDS {
        let (chart, set) = made(seed);
        let (verse, _) = first_and_last(&chart, Part::Verse);
        let (_, chorus) = first_and_last(&chart, Part::Chorus);
        let verse_length = mean_stroke_length(&strokes_of(&set, verse, MSG_WIZARD_GUITAR_TRACK));
        let chorus_length = mean_stroke_length(&strokes_of(&set, chorus, MSG_WIZARD_GUITAR_TRACK));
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
