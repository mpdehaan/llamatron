// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A band player whose state names a keys/band style plays it in every made song, of every subgenre: its clip plays
//! through an Accompaniment in keys/band mode with that style, reading the guide track's chords, built into the clip,
//! then its track's Musician, which gives way on every note the figure strikes, then its Timing where its type leans
//! against the beat.

use std::thread::{spawn, JoinHandle};

use llamatron_engine::generators::parts::parts_of;
use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{AccompanimentSetting, AccompanimentStyle};
use llamatron_names::generator_names::{ACCOMPANIMENT, CHORDS_FROM, KEYS_BAND, MUSICIAN, TIMING};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;
use llamatron_tests::{built_ins_of, ClipPlace};
use llamatron_wizard::band::{Accompaniment, Job, State};
use llamatron_wizard::band_choices::BandMember;
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::Subgenre;

const SONG: &str = "made with keys and band styles";
const SEEDS: [i64; 2] = [1, 17];
/// The seed the made songs are played under.
const RENDER_SEED: i64 = 7;
/// The beats of a bar of four, counted and as a length of a list.
const BEATS_IN_A_BAR: i128 = 4;
const BEATS: usize = BEATS_IN_A_BAR as usize;
/// How far a note of a walking line lies from the next chord's root, in half steps, when it steps into the root.
const HALF_STEP: i64 = 1;
/// The notes struck on each beat of a bar: short beat chords' triad and octave on every beat, and quarter-note chords'
/// triad with the low root under it on one and three and the triad alone on two and four.
const SHORT_BEAT_CHORD_NOTES: [usize; BEATS] = [4, 4, 4, 4];
const QUARTER_NOTE_CHORD_NOTES: [usize; BEATS] = [4, 3, 4, 3];

/// A note or chord heard: when it starts in the scene, and its MIDI numbers, lowest first.
type Heard = (Rational, Vec<i64>);

/// A song of a subgenre made under a seed: its chart and the set holding it.
/// The sum of a count taken of every subgenre's songs, each subgenre counted on a thread of its own.
fn summed_over_subgenres(count: fn(&'static Subgenre, i64) -> usize) -> usize {
    let mut handles = Vec::new();
    for subgenre in SUBGENRES {
        handles.push(spawn(move || seeds_count(count, subgenre)));
    }
    handles.into_iter().map(joined_count).sum()
}

/// A count taken of a subgenre's song from each seed, added up.
fn seeds_count(count: fn(&'static Subgenre, i64) -> usize, subgenre: &'static Subgenre) -> usize {
    SEEDS.iter().map(|seed| count(subgenre, *seed)).sum()
}

fn joined_count(handle: JoinHandle<usize>) -> usize {
    handle.join().expect("a subgenre's songs are held")
}

fn made(subgenre: &'static Subgenre, seed: i64) -> (Chart, Setlist) {
    let choices = Choices::new(subgenre, seed);
    let empty = Setlist::empty().expect("an empty set");
    let set = make_song(&empty, &choices, SONG).expect("the made song");
    (Chart::write(&choices), set)
}

/// The keys/band style a member plays in a section, where the member plays one of its states there with a style.
fn style_in(member: &BandMember, section: &Section) -> Option<AccompanimentStyle> {
    let Accompaniment::KeysBand(keys_band) = member.style.accompaniment else {
        return None;
    };
    let solo = section.part == Part::Solo && member.style.job == Job::Lead;
    if section.part == Part::Ending || solo {
        return None;
    }
    let state = member
        .style
        .state_at(section.energy)
        .unwrap_or(State::Light);
    member.style.way_in(state)?;
    keys_band.style_in(state)
}

/// A stored value of a built-in generator's settings, as its file writes it.
fn written_value(settings: &Data, setting: &str) -> Option<String> {
    settings
        .get(setting)
        .filter(|value| !value.is_null())
        .map(Data::as_written)
}

/// Holds that a member's clip in a scene plays through an Accompaniment in keys/band mode with a style, reading the
/// guide track's chords, then its track's Musician, then its Timing where its type leans; the label names the song in
/// a failure.
fn assert_plays_style(set: &Setlist, scene: usize, member: &BandMember, style: AccompanimentStyle) {
    let label = format!("{}, scene {scene}", member.style.track);
    let clip = ClipPlace {
        song: SONG,
        scene,
        track: member.style.track,
    };
    let generators = built_ins_of(set, &clip);
    let kinds: Vec<&str> = generators.iter().map(|(kind, _)| *kind).collect();
    let mut expected = vec![ACCOMPANIMENT, MUSICIAN];
    if member.player_type.lean().is_some() {
        expected.push(TIMING);
    }
    assert_eq!(kinds, expected, "{label}");
    let accompaniment = generators[0].1.written_data();
    let mode = written_value(accompaniment, AccompanimentSetting::MODE);
    assert_eq!(mode.as_deref(), Some(KEYS_BAND), "{label}");
    let written = written_value(accompaniment, AccompanimentSetting::STYLE);
    assert_eq!(written.as_deref(), Some(style.word()), "{label}");
    assert_eq!(
        written_value(accompaniment, CHORDS_FROM).as_deref(),
        Some(MSG_WIZARD_CHORDS_TRACK),
        "{label}"
    );
}

#[test]
fn every_state_with_a_keys_band_style_plays_accompaniment_then_musician_then_timing() {
    summed_over_subgenres(styles_held);
}

/// Holds that each state with a keys/band style in a subgenre's song from a seed plays it; the states held.
fn styles_held(subgenre: &'static Subgenre, seed: i64) -> usize {
    let (chart, set) = made(subgenre, seed);
    let scenes = scenes_playing(&chart, &AccompanimentStyle::ALL);
    for played in &scenes {
        let member = &chart.band[played.member];
        let style = style_in(member, &chart.sections[played.scene]);
        let style = style.expect("the scene's state has a style");
        assert_plays_style(&set, played.scene, member, style);
    }
    scenes.len()
}

/// A scene of a made song where a member plays a style: the scene's place, and the member's.
struct Played {
    scene: usize,
    member: usize,
}

/// Every scene of a chart where a member plays one of some styles.
fn scenes_playing(chart: &Chart, styles: &[AccompanimentStyle]) -> Vec<Played> {
    let mut found = Vec::new();
    for (scene, section) in chart.sections.iter().enumerate() {
        for (member, player) in chart.band.iter().enumerate() {
            let plays_one = style_in(player, section).is_some_and(|style| styles.contains(&style));
            let as_written = chart.plays_riff(member, section);
            if plays_one && chart.plays(member, section) && !as_written {
                found.push(Played { scene, member });
            }
        }
    }
    found
}

/// A made song played into clips.
fn rendered(set: &Setlist) -> Grid {
    let song = set.song(SONG).expect("the made song");
    SongRealizer::new(set, song, Some(RENDER_SEED))
        .render()
        .expect("the made song plays")
}

/// What a track sounds in a scene: each note or chord's start and its MIDI numbers, lowest first.
fn heard_in(grid: &Grid, scene: usize, track: &str) -> Vec<Heard> {
    let Some(clip) = grid.rows[scene].clip_of(track) else {
        return Vec::new();
    };
    let sounds = clip.resolved_sounds().expect("the clip's sounds");
    let mut heard = Vec::new();
    for part in parts_of(&sounds).iter().filter(|part| part.is_note()) {
        let mut pitches: Vec<i64> = part.notes().iter().map(|note| note.midi).collect();
        pitches.sort();
        heard.push((part.start, pitches));
    }
    heard
}

/// What is heard in one bar, in order.
fn in_bar(heard: &[Heard], bar: usize) -> Vec<&Heard> {
    let start = Rational::whole(bar as i128);
    let end = start + Rational::whole(1);
    heard
        .iter()
        .filter(|(at, _)| *at >= start && *at < end)
        .collect()
}

fn pitch_class(note: i64) -> i64 {
    note.rem_euclid(HALF_STEPS_PER_OCTAVE)
}

/// The pitch class of each bar's chord root in a scene, the lowest note the `CHORDS` guide strikes in the bar.
fn chord_roots(grid: &Grid, scene: usize, bars: usize) -> Vec<i64> {
    let guide = heard_in(grid, scene, MSG_WIZARD_CHORDS_TRACK);
    (0..bars)
        .map(|bar| lowest_class(&in_bar(&guide, bar)))
        .collect()
}

/// The pitch class of the lowest note first struck in a bar.
fn lowest_class(bar: &[&Heard]) -> i64 {
    let (_, notes) = bar.first().expect("the guide strikes a chord in every bar");
    pitch_class(notes[0])
}

/// The start of each beat of a bar.
fn beats_of(bar: usize) -> Vec<Rational> {
    let start = Rational::whole(bar as i128);
    (0..BEATS_IN_A_BAR)
        .map(|beat| start + Rational::new(beat, BEATS_IN_A_BAR))
        .collect()
}

/// Holds that a bass line walks through a scene, bar by bar but the scene's last: a note on every beat, the first
/// on the bar's chord root, and the last a half step from the next bar's root where the root changes; the number of
/// bars that step into a new root.
fn assert_walks(grid: &Grid, played: &Played, chart: &Chart) -> usize {
    let track = chart.band[played.member].style.track;
    let bars = chart.sections[played.scene].bars();
    let line = heard_in(grid, played.scene, track);
    let roots = chord_roots(grid, played.scene, bars);
    let mut stepped = 0;
    for bar in 0..bars.saturating_sub(1) {
        let label = format!("{track}, scene {}, bar {bar}", played.scene);
        let notes = in_bar(&line, bar);
        let starts: Vec<Rational> = notes.iter().map(|(at, _)| *at).collect();
        assert_eq!(starts, beats_of(bar), "{label}");
        assert_eq!(pitch_class(notes[0].1[0]), roots[bar], "{label}");
        if roots[bar + 1] == roots[bar] {
            continue;
        }
        let last = pitch_class(notes[notes.len() - 1].1[0]);
        let apart = (last - roots[bar + 1]).rem_euclid(HALF_STEPS_PER_OCTAVE);
        let steps_in = apart == HALF_STEP || apart == HALF_STEPS_PER_OCTAVE - HALF_STEP;
        assert!(steps_in, "{label}: {last} into {}", roots[bar + 1]);
        stepped += 1;
    }
    stepped
}

/// Holds that a player's clip in a scene sounds, in every bar it strikes a note, the root of the bar's chord in the
/// `CHORDS` guide; the number of bars held.
fn assert_sounds_roots(grid: &Grid, scene: usize, track: &str, bars: usize) -> usize {
    let roots = chord_roots(grid, scene, bars);
    let line = heard_in(grid, scene, track);
    let mut held = 0;
    for (bar, root) in roots.iter().enumerate() {
        let notes = in_bar(&line, bar);
        if notes.is_empty() {
            continue;
        }
        let classes: Vec<i64> = notes
            .iter()
            .flat_map(|(_, pitches)| pitches.iter().map(|pitch| pitch_class(*pitch)))
            .collect();
        assert!(
            classes.contains(root),
            "{track}, scene {scene}, bar {bar}: {classes:?} without {root}"
        );
        held += 1;
    }
    held
}

/// Whether a member plays a section through an Accompaniment: a guitarist's strokes, or a keys/band style.
fn accompanies(member: &BandMember, section: &Section) -> bool {
    matches!(member.style.accompaniment, Accompaniment::Guitar(_))
        || style_in(member, section).is_some()
}

/// Holds that every player who plays through an Accompaniment in a subgenre's song from a seed sounds each bar's
/// chord root, outside the solos and the ending; the bars held.
fn roots_held(subgenre: &'static Subgenre, seed: i64) -> usize {
    let (chart, set) = made(subgenre, seed);
    let grid = rendered(&set);
    let mut held = 0;
    for (scene, section) in chart.sections.iter().enumerate() {
        if matches!(section.part, Part::Solo | Part::Ending) {
            continue;
        }
        for (place, member) in chart.band.iter().enumerate() {
            if chart.plays(place, section) && accompanies(member, section) {
                held += assert_sounds_roots(&grid, scene, member.style.track, section.bars());
            }
        }
    }
    held
}

#[test]
fn every_player_through_an_accompaniment_sounds_each_bars_chord_root() {
    let held = summed_over_subgenres(roots_held);
    assert!(held > 0, "no player plays through an Accompaniment");
}

#[test]
fn every_walking_bass_steps_quarter_by_quarter_into_each_next_chords_root() {
    let stepped = summed_over_subgenres(walking_steps_held);
    assert!(stepped > 0, "no walking bass steps into a new root");
}

/// Holds the walking bass of a subgenre's song from a seed; the steps into a new root held.
fn walking_steps_held(subgenre: &'static Subgenre, seed: i64) -> usize {
    let chart = Chart::write(&Choices::new(subgenre, seed));
    let scenes = scenes_playing(&chart, &[AccompanimentStyle::WalkingBass]);
    if scenes.is_empty() {
        return 0;
    }
    let (chart, set) = made(subgenre, seed);
    let grid = rendered(&set);
    scenes
        .iter()
        .map(|played| assert_walks(&grid, played, &chart))
        .sum()
}

/// The notes a chord style strikes on each beat of a bar, for the chord styles held here.
fn notes_on_the_beats(style: AccompanimentStyle) -> Option<[usize; BEATS]> {
    match style {
        AccompanimentStyle::ShortBeatChords => Some(SHORT_BEAT_CHORD_NOTES),
        AccompanimentStyle::QuarterNoteChords => Some(QUARTER_NOTE_CHORD_NOTES),
        _ => None,
    }
}

/// The chord styles held on the beats.
const BEAT_CHORD_STYLES: [AccompanimentStyle; 2] = [
    AccompanimentStyle::ShortBeatChords,
    AccompanimentStyle::QuarterNoteChords,
];

/// Holds the keyboards striking chords on the beats in a subgenre's song from a seed; the bars held.
fn beat_chords_held(subgenre: &'static Subgenre, seed: i64) -> usize {
    let chart = Chart::write(&Choices::new(subgenre, seed));
    let scenes = scenes_playing(&chart, &BEAT_CHORD_STYLES);
    if scenes.is_empty() {
        return 0;
    }
    let (chart, set) = made(subgenre, seed);
    let grid = rendered(&set);
    scenes
        .iter()
        .map(|played| assert_strikes_the_beats(&grid, played, &chart))
        .sum()
}

/// Holds that a keyboard plays a chord style's onsets in every bar of a scene: a chord on each beat and nothing
/// between, each as many notes as the style strikes there; the number of bars held.
fn assert_strikes_the_beats(grid: &Grid, played: &Played, chart: &Chart) -> usize {
    let member = &chart.band[played.member];
    let section = &chart.sections[played.scene];
    let Some(counts) = style_in(member, section).and_then(notes_on_the_beats) else {
        return 0;
    };
    let heard = heard_in(grid, played.scene, member.style.track);
    for bar in 0..section.bars() {
        let label = format!("{}, scene {}, bar {bar}", member.style.track, played.scene);
        let struck = in_bar(&heard, bar);
        let starts: Vec<Rational> = struck.iter().map(|(at, _)| *at).collect();
        assert_eq!(starts, beats_of(bar), "{label}");
        let sizes: Vec<usize> = struck.iter().map(|(_, notes)| notes.len()).collect();
        assert_eq!(sizes, counts.to_vec(), "{label}");
    }
    section.bars()
}

#[test]
fn every_short_beat_chord_and_quarter_note_chord_keyboard_strikes_its_chords_on_the_beats() {
    let held = summed_over_subgenres(beat_chords_held);
    assert!(
        held > 0,
        "no keyboard plays short beat chords or quarter-note chords"
    );
}
