// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drums through a made song, as its scenes hold them: the toms play only in a fill sized by its join; the crash
//! takes the riding cymbal's place and a quieter section opens on none; the song ends on the crash, the snare and the
//! kick together after a full bar's fill; and a bridge or a solo before the last chorus stops, the crash and the kick
//! on its last bar's first beat and nothing after but the snare's pickup.

use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Scene;
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CRASH_TRACK, MSG_WIZARD_HATS_TRACK, MSG_WIZARD_KICK_TRACK, MSG_WIZARD_RIDE_TRACK,
    MSG_WIZARD_SNARE_TRACK, MSG_WIZARD_TOMS_TRACK,
};
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::genres::{presets_of, SUBGENRES};
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::{Subgenre, EIGHTHS_IN_A_BAR};

const SONG: &str = "made by the wizard";
const SEEDS: std::ops::Range<i64> = 1..9;
/// The eighths of a fill of a beat, and of two.
const ONE_BEAT: usize = 2;
const TWO_BEATS: usize = 4;
/// The eighths of a bar on a beat.
const EIGHTHS_IN_A_BEAT: usize = 2;
/// The stop's pickup: the snare's last two eighths.
const PICKUP: [usize; 2] = [6, 7];

/// A made song: its chart, and the set holding it.
struct MadeSong {
    chart: Chart,
    set: Setlist,
}

impl MadeSong {
    fn of(subgenre: &'static Subgenre, seed: i64) -> MadeSong {
        let choices = Choices::new(subgenre, seed);
        let empty = Setlist::empty().expect("an empty set");
        let set = make_song(&empty, &choices, SONG).expect("the made song");
        MadeSong {
            chart: Chart::write(&choices),
            set,
        }
    }

    fn scenes(&self) -> Vec<Scene> {
        self.set.song(SONG).expect("the song").scenes().to_vec()
    }

    /// The first pattern a track plays in a scene, where it plays one.
    fn pattern_in(&self, scene: &Scene, track: &str) -> Option<Pattern> {
        let clip = scene.clip_slot(track)?;
        self.set.pattern(&clip.first_pattern_name()).cloned()
    }

    /// The place of the song's last chorus.
    fn last_chorus(&self) -> Option<usize> {
        self.chart
            .sections
            .iter()
            .rposition(|section| section.part == Part::Chorus)
    }
}

fn arena_rock() -> &'static Subgenre {
    presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock")
}

/// The steps of a pattern that sound.
fn struck(pattern: &Pattern) -> Vec<usize> {
    (0..pattern.step_count() as usize)
        .filter(|step| pattern.has_sound(*step))
        .collect()
}

/// The steps of a section's last bar that sound in a pattern, counted from the bar's start.
fn struck_in_last_bar(pattern: &Pattern, section: &Section) -> Vec<usize> {
    let last_bar = (section.bars() - 1) * EIGHTHS_IN_A_BAR;
    struck(pattern)
        .into_iter()
        .filter(|step| *step >= last_bar)
        .map(|step| step - last_bar)
        .collect()
}

fn is_a_detour(part: Part) -> bool {
    matches!(part, Part::Bridge | Part::Solo)
}

/// How many eighths of a section's last bar the toms may fill, by its join, or None where the drums play no fill
/// there: a bar into the ending; out of a chorus two beats into a bridge or a solo, none into a verse; into the last
/// chorus a bar, or the stop (no toms) from a bridge or a solo; into another chorus two beats from a bridge or a solo
/// and a beat from the rest; elsewhere a beat where the music grows louder.
fn fill_eighths(section: &Section, next: &Section, into_the_last_chorus: bool) -> Option<usize> {
    if next.part == Part::Ending {
        return Some(EIGHTHS_IN_A_BAR);
    }
    if section.part == Part::Chorus {
        return is_a_detour(next.part).then_some(TWO_BEATS);
    }
    if into_the_last_chorus {
        return (!is_a_detour(section.part)).then_some(EIGHTHS_IN_A_BAR);
    }
    if next.part == Part::Chorus {
        return Some(if is_a_detour(section.part) {
            TWO_BEATS
        } else {
            ONE_BEAT
        });
    }
    (next.energy > section.energy).then_some(ONE_BEAT)
}

/// Holds one scene's toms to the fill its join asks for.
fn assert_toms_fill(song: &MadeSong, place: usize, scene: &Scene) {
    let section = &song.chart.sections[place];
    let Some(next) = song.chart.sections.get(place + 1) else {
        return;
    };
    let into_the_last_chorus = song.last_chorus() == Some(place + 1);
    let toms = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK);
    let Some(eighths) = fill_eighths(section, next, into_the_last_chorus) else {
        assert!(toms.is_none(), "scene {place}: no fill, so no toms");
        return;
    };
    let toms = toms.expect("a fill strikes the toms");
    let fill_starts = section.bars() * EIGHTHS_IN_A_BAR - eighths;
    let strokes = struck(&toms);
    assert!(!strokes.is_empty(), "scene {place}: the toms strike");
    assert!(
        strokes.iter().all(|step| *step >= fill_starts),
        "scene {place}: {strokes:?} before {fill_starts}"
    );
}

#[test]
fn the_toms_play_only_in_a_fill_sized_by_its_join() {
    for seed in SEEDS {
        let song = MadeSong::of(arena_rock(), seed);
        for (place, scene) in song.scenes().iter().enumerate() {
            assert_toms_fill(&song, place, scene);
        }
    }
}

/// Whether no riding cymbal of a scene, the hats or the ride, strikes on its first step.
fn cymbals_rest_on_the_one(song: &MadeSong, scene: &Scene) -> bool {
    [MSG_WIZARD_HATS_TRACK, MSG_WIZARD_RIDE_TRACK]
        .iter()
        .filter_map(|cymbal| song.pattern_in(scene, cymbal))
        .all(|pattern| !pattern.has_sound(0))
}

/// Whether a scene opens on the crash.
fn opens_on_the_crash(song: &MadeSong, scene: &Scene) -> bool {
    song.pattern_in(scene, MSG_WIZARD_CRASH_TRACK)
        .is_some_and(|pattern| pattern.has_sound(0))
}

#[test]
fn the_crash_takes_the_riding_cymbals_place_and_a_quieter_section_has_none() {
    for seed in SEEDS {
        let song = MadeSong::of(arena_rock(), seed);
        for (place, scene) in song.scenes().iter().enumerate().skip(1) {
            let section = &song.chart.sections[place];
            if section.part == Part::Ending || !opens_on_the_crash(&song, scene) {
                continue;
            }
            let quieter = song.chart.sections[place - 1].energy > section.energy;
            assert!(
                !quieter,
                "seed {seed}, scene {place}: a quieter section crashes"
            );
            assert!(
                cymbals_rest_on_the_one(&song, scene),
                "seed {seed}, scene {place}: a cymbal under the crash"
            );
        }
    }
}

#[test]
fn a_song_ends_on_the_crash_the_snare_and_the_kick_after_a_full_bars_fill() {
    for seed in SEEDS {
        let song = MadeSong::of(arena_rock(), seed);
        let scenes = song.scenes();
        let last = scenes.last().expect("the song has scenes");
        for track in [
            MSG_WIZARD_CRASH_TRACK,
            MSG_WIZARD_SNARE_TRACK,
            MSG_WIZARD_KICK_TRACK,
        ] {
            let hit = song.pattern_in(last, track).map(|pattern| struck(&pattern));
            assert_eq!(hit, Some(vec![0]), "seed {seed}: {track}");
        }
        let ending = scenes.len() - 1;
        let before = ending - 1;
        let section = &song.chart.sections[before];
        let kick = song
            .pattern_in(&scenes[before], MSG_WIZARD_KICK_TRACK)
            .expect("the kick plays before the ending");
        let every_beat: Vec<usize> = (0..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT).collect();
        assert_eq!(
            struck_in_last_bar(&kick, section),
            every_beat,
            "seed {seed}"
        );
    }
}

/// Songs of every subgenre whose last chorus follows a bridge or a solo, with the place of the section before it.
fn songs_stopping_before_the_last_chorus() -> Vec<(MadeSong, usize)> {
    let mut found = Vec::new();
    for subgenre in SUBGENRES {
        let song = MadeSong::of(subgenre, SEEDS.start);
        let Some(before) = song.last_chorus().and_then(|place| place.checked_sub(1)) else {
            continue;
        };
        if is_a_detour(song.chart.sections[before].part) {
            found.push((song, before));
        }
    }
    found
}

#[test]
fn a_bridge_or_a_solo_stops_before_the_last_chorus() {
    let songs = songs_stopping_before_the_last_chorus();
    assert!(
        !songs.is_empty(),
        "some song has a bridge or a solo before its last chorus"
    );
    for (song, before) in songs {
        let name = song.chart.subgenre.name;
        let scene = &song.scenes()[before];
        let section = &song.chart.sections[before];
        let last_bar_of = |track: &str| {
            song.pattern_in(scene, track)
                .map(|pattern| struck_in_last_bar(&pattern, section))
        };
        assert_eq!(last_bar_of(MSG_WIZARD_KICK_TRACK), Some(vec![0]), "{name}");
        let crash = last_bar_of(MSG_WIZARD_CRASH_TRACK).unwrap_or_default();
        assert!(crash.contains(&0), "{name}: the crash lands the stop");
        assert_eq!(
            last_bar_of(MSG_WIZARD_SNARE_TRACK),
            Some(PICKUP.to_vec()),
            "{name}"
        );
        assert_eq!(
            last_bar_of(MSG_WIZARD_TOMS_TRACK).unwrap_or_default(),
            Vec::<usize>::new()
        );
    }
}
