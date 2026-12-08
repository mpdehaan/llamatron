// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drums through a made song, as its scenes hold them: the toms play only in a fill sized by its join; the crash
//! takes the riding cymbal's place and a quieter section opens on none; the song ends on the crash, the snare and the
//! kick together after a full bar's fill; and a bridge or a solo before the last chorus stops, the crash and the kick
//! on its last bar's first beat and nothing after but the snare's pickup. Each section's shape plays bar by bar: a
//! pre-chorus builds, the riding hand on the floor tom and the kick on every beat, after the drums are out for its first
//! half in a song whose pre-choruses drop; a bridge plays half-time, the snare on beat 3 alone; an intro adds the
//! riding cymbal, then the kick, then the rest; and a verse of eight bars lifts its fourth with an open hat.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::Row;
use llamatron_names::genre_names::{ARENA_ROCK, ROCK};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CRASH_TRACK, MSG_WIZARD_HATS_TRACK, MSG_WIZARD_KICK_TRACK, MSG_WIZARD_RIDE_TRACK,
    MSG_WIZARD_SNARE_TRACK, MSG_WIZARD_TOMS_TRACK,
};
use llamatron_wizard::chart::{Chart, Choices, Part, PreChorusDrums, Section};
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
/// Beat 3 counted from 0, the bars of a phrase, and the fewest bars of an intro that adds its pieces in layers.
const BEAT_THREE: usize = 2;
/// Beats 2 and 4 counted from 0, where a half-time bar leaves the backbeat out.
const BEAT_TWO: usize = 1;
const BEAT_FOUR: usize = 3;
/// The beats of a bar, and the steps of the stop's pickup at the bar's end.
const BEATS_IN_A_BAR: usize = 4;
const PICKUP_STEPS: usize = 2;
const PHRASE_BARS: usize = 4;
const LAYERED_INTRO_BARS: usize = 4;

/// A made song: its chart, and the set holding it.
pub(crate) struct MadeSong {
    pub(crate) chart: Chart,
    set: Setlist,
}

impl MadeSong {
    pub(crate) fn of(subgenre: &'static Subgenre, seed: i64) -> MadeSong {
        let choices = Choices::new(subgenre, seed);
        let empty = Setlist::empty().expect("an empty set");
        let set = make_song(&empty, &choices, SONG).expect("the made song");
        MadeSong {
            chart: Chart::write(&choices),
            set,
        }
    }

    pub(crate) fn scenes(&self) -> Vec<Scene> {
        self.set.song(SONG).expect("the song").scenes().to_vec()
    }

    /// The first pattern a track plays in a scene, where it plays one.
    pub(crate) fn pattern_in(&self, scene: &Scene, track: &str) -> Option<Pattern> {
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

/// The steps a bar of a pattern holds, by its step size: eight on eighths, twelve on triplets, sixteen on sixteenths.
pub(crate) fn steps_in_a_bar(pattern: &Pattern) -> usize {
    let step = pattern.step_size().expect("a drum pattern has a step size");
    (step.denominator() / step.numerator()) as usize
}

/// The steps of a bar on each beat.
pub(crate) fn beats_of(steps: usize) -> Vec<usize> {
    (0..steps).step_by(steps / BEATS_IN_A_BAR).collect()
}

/// The steps of a pattern that sound.
fn struck(pattern: &Pattern) -> Vec<usize> {
    (0..pattern.step_count() as usize)
        .filter(|step| pattern.has_sound(*step))
        .collect()
}

/// The steps of a section's last bar that sound in a pattern, counted from the bar's start: a pattern of one bar,
/// shared by every bar of the section, is its own last bar.
pub(crate) fn struck_in_last_bar(pattern: &Pattern, section: &Section) -> Vec<usize> {
    let steps = steps_in_a_bar(pattern);
    let bars = (pattern.step_count() as usize / steps).min(section.bars());
    let last_bar = bars.saturating_sub(1) * steps;
    struck(pattern)
        .into_iter()
        .filter(|step| *step >= last_bar)
        .map(|step| step - last_bar)
        .collect()
}

/// Whether the riding hand plays the floor tom through a part: a pre-chorus building, a bridge in half-time.
fn rides_the_floor_tom(part: Part) -> bool {
    matches!(part, Part::PreChorus | Part::Intro)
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
    if rides_the_floor_tom(section.part) {
        return;
    }
    let into_the_last_chorus = song.last_chorus() == Some(place + 1);
    let toms = song.pattern_in(scene, MSG_WIZARD_TOMS_TRACK);
    let Some(eighths) = fill_eighths(section, next, into_the_last_chorus) else {
        assert!(toms.is_none(), "scene {place}: no fill, so no toms");
        return;
    };
    let toms = toms.expect("a fill strikes the toms");
    let steps_in_an_eighth = steps_in_a_bar(&toms) / EIGHTHS_IN_A_BAR;
    let fill_starts = (section.bars() * EIGHTHS_IN_A_BAR - eighths) * steps_in_an_eighth;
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
fn the_crash_takes_the_riding_cymbals_place_and_a_quieter_section_but_a_bridge_has_none() {
    for seed in SEEDS {
        let song = MadeSong::of(arena_rock(), seed);
        for (place, scene) in song.scenes().iter().enumerate().skip(1) {
            let section = &song.chart.sections[place];
            if section.part == Part::Bridge {
                assert!(
                    opens_on_the_crash(&song, scene),
                    "seed {seed}, scene {place}: a bridge opens on the crash"
                );
            }
            if section.part == Part::Ending || !opens_on_the_crash(&song, scene) {
                continue;
            }
            let quieter = section.part != Part::Bridge
                && song.chart.sections[place - 1].energy > section.energy;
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
        let every_beat = beats_of(steps_in_a_bar(&kick));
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

/// The stop's pickup: the snare's last two steps of the bar.
fn pickup_of(song: &MadeSong, scene: &Scene) -> Option<Vec<usize>> {
    let steps = steps_in_a_bar(&song.pattern_in(scene, MSG_WIZARD_SNARE_TRACK)?);
    Some((steps - PICKUP_STEPS..steps).collect())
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
            pickup_of(&song, scene),
            "{name}"
        );
        assert_eq!(
            last_bar_of(MSG_WIZARD_TOMS_TRACK).unwrap_or_default(),
            Vec::<usize>::new()
        );
    }
}

/// The first scene of a part in songs of every subgenre, on a few seeds, with its song and its place.
fn first_scenes_of(part: Part) -> Vec<(MadeSong, usize)> {
    let mut found = Vec::new();
    for subgenre in SUBGENRES {
        let song = MadeSong::of(subgenre, SEEDS.start);
        let place = song
            .chart
            .sections
            .iter()
            .position(|section| section.part == part);
        if let Some(place) = place {
            found.push((song, place));
        }
    }
    assert!(!found.is_empty(), "some song has a {part:?}");
    found
}

/// The steps a track strikes in a scene's first bar.
fn first_bar_of(song: &MadeSong, place: usize, track: &str) -> Vec<usize> {
    let scene = &song.scenes()[place];
    let Some(pattern) = song.pattern_in(scene, track) else {
        return Vec::new();
    };
    let steps = steps_in_a_bar(&pattern);
    struck(&pattern)
        .into_iter()
        .filter(|step| *step < steps)
        .collect()
}

/// The steps a bar of a scene's kick holds, eight where the kick plays nothing.
fn steps_of_kick(song: &MadeSong, place: usize) -> usize {
    let scene = &song.scenes()[place];
    song.pattern_in(scene, MSG_WIZARD_KICK_TRACK)
        .map_or(EIGHTHS_IN_A_BAR, |pattern| steps_in_a_bar(&pattern))
}

#[test]
fn a_pre_chorus_builds_on_the_floor_tom_and_the_kick_on_every_beat_or_starts_with_the_drums_out() {
    for (song, place) in first_scenes_of(Part::PreChorus) {
        let name = song.chart.subgenre.name;
        let every_beat = beats_of(steps_of_kick(&song, place));
        let kick = first_bar_of(&song, place, MSG_WIZARD_KICK_TRACK);
        if song.chart.subgenre_draws.pre_chorus_drums == PreChorusDrums::DropThenBuild {
            assert!(kick.is_empty(), "{name}: the drums drop out");
            continue;
        }
        assert_eq!(kick, every_beat, "{name}");
        assert!(
            !first_bar_of(&song, place, MSG_WIZARD_TOMS_TRACK).is_empty(),
            "{name}: the floor tom rides"
        );
        let hats = first_bar_of(&song, place, MSG_WIZARD_HATS_TRACK);
        let only_the_pedal = hats.iter().all(|step| every_beat.contains(step));
        assert!(
            only_the_pedal,
            "{name}: the hats only on the beat, the pedal: {hats:?}"
        );
    }
}

#[test]
fn some_songs_pre_choruses_start_with_the_drums_out() {
    let dropping = SUBGENRES
        .iter()
        .flat_map(|subgenre| SEEDS.map(|seed| Chart::write(&Choices::new(subgenre, seed))))
        .filter(|chart| chart.subgenre_draws.pre_chorus_drums == PreChorusDrums::DropThenBuild)
        .count();
    assert!(dropping > 0);
}

#[test]
fn a_bridge_plays_half_time_the_snare_on_beat_three_alone() {
    for (song, place) in first_scenes_of(Part::Bridge) {
        let name = song.chart.subgenre.name;
        let snare = first_bar_of(&song, place, MSG_WIZARD_SNARE_TRACK);
        let beats = beats_of(steps_of_kick(&song, place));
        let two_and_four = [beats[BEAT_TWO], beats[BEAT_FOUR]];
        let on_three = snare.is_empty() || snare.contains(&beats[BEAT_THREE]);
        assert!(on_three, "{name}: {snare:?}");
        let backbeat_off = !two_and_four.iter().any(|beat| snare.contains(beat));
        assert!(backbeat_off, "{name}: {snare:?}");
        let kick = first_bar_of(&song, place, MSG_WIZARD_KICK_TRACK);
        assert!(
            !two_and_four.iter().any(|beat| kick.contains(beat)),
            "{name}: {kick:?}"
        );
    }
}

#[test]
fn an_intro_adds_the_riding_cymbal_then_the_kick_then_the_rest() {
    for (song, place) in first_scenes_of(Part::Intro) {
        if song.chart.sections[place].bars() < LAYERED_INTRO_BARS {
            continue;
        }
        let name = song.chart.subgenre.name;
        let kick = first_bar_of(&song, place, MSG_WIZARD_KICK_TRACK);
        let snare = first_bar_of(&song, place, MSG_WIZARD_SNARE_TRACK);
        assert!(
            kick.is_empty() && snare.is_empty(),
            "{name}: the riding cymbal alone first"
        );
    }
}

/// The piece a drum pattern strikes on a step, by its Degree row, the piece's note name.
fn drum_at(pattern: &Pattern, step: usize) -> Option<Data> {
    pattern.row(Row::DEGREE)?.get(step).cloned()
}

#[test]
fn a_verse_of_eight_bars_lifts_its_fourth_with_an_open_hat() {
    let fourth_bar = PHRASE_BARS - 1;
    for seed in SEEDS {
        let song = MadeSong::of(arena_rock(), seed);
        let place = song
            .chart
            .sections
            .iter()
            .position(|section| section.part == Part::Verse && section.bars() > PHRASE_BARS);
        let Some(place) = place else {
            continue;
        };
        let scene = &song.scenes()[place];
        let hats = song
            .pattern_in(scene, MSG_WIZARD_HATS_TRACK)
            .expect("the hats play the verse");
        let steps = steps_in_a_bar(&hats);
        let eighth = steps / EIGHTHS_IN_A_BAR;
        let last_eighth = fourth_bar * steps + steps - eighth;
        assert!(hats.has_sound(last_eighth), "seed {seed}");
        assert_ne!(
            drum_at(&hats, last_eighth),
            drum_at(&hats, last_eighth - EIGHTHS_IN_A_BEAT * eighth),
            "seed {seed}: the hat opens"
        );
    }
}

/// The velocities a pattern strikes in a section's last bar, eighth by eighth, or None for an eighth it leaves silent.
fn last_bar_velocities(pattern: &Pattern, section: &Section) -> Option<Vec<i64>> {
    let steps = steps_in_a_bar(pattern);
    let last_bar = (section.bars() - 1) * steps;
    let velocities = pattern.row(Row::VELOCITY)?;
    velocities[last_bar..last_bar + steps]
        .iter()
        .map(Data::as_i64)
        .collect()
}

#[test]
fn a_pre_chorus_ends_in_a_bar_of_snare_and_floor_tom_growing_louder() {
    for (song, place) in first_scenes_of(Part::PreChorus) {
        let name = song.chart.subgenre.name;
        let section = &song.chart.sections[place];
        let scene = &song.scenes()[place];
        for track in [MSG_WIZARD_SNARE_TRACK, MSG_WIZARD_TOMS_TRACK] {
            let pattern = song
                .pattern_in(scene, track)
                .expect("the fill strikes the track");
            let velocities = last_bar_velocities(&pattern, section)
                .unwrap_or_else(|| panic!("{name}: {track} on every eighth"));
            let grows = velocities.is_sorted() && velocities.first() < velocities.last();
            assert!(grows, "{name}: {track} {velocities:?}");
        }
    }
}
