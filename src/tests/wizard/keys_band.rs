// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A band player whose state names a keys/band style plays it in every made song, of every subgenre: its clip plays
//! through its Musician, then an Accompaniment in keys/band mode with that style and no Chords from, so that the
//! figure is built from the chords the Musician leaves, then its Timing where its type leans against the beat.

use llamatron_engine::generators::parts::parts_of;
use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{AccompanimentSetting, AccompanimentStyle};
use llamatron_names::generator_names::{
    ACCOMPANIMENT, ACCOMPANIMENTS, CHORDS_FROM, KEYS_BAND, MUSICIAN, TIMING,
};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;
use llamatron_wizard::band::{Accompaniment, Job, State};
use llamatron_wizard::band_choices::BandMember;
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::make_song;
use llamatron_wizard::subgenre::Subgenre;

const SONG: &str = "made with keys and band styles";
const SEEDS: [i64; 3] = [1, 17, 404];
/// The seed the made songs are played under.
const RENDER_SEED: i64 = 7;
/// The beats of a bar of four, counted and as a length of a list.
const BEATS_IN_A_BAR: i128 = 4;
const BEATS: usize = BEATS_IN_A_BAR as usize;
/// How far a note of a walking line lies from the next chord's root, in half steps, when it steps into the root.
const HALF_STEP: i64 = 1;
/// The notes struck on each beat of a bar: block chords' triad and octave on every beat, and ballad quarter chords'
/// triad with the low root under it on one and three and the triad alone on two and four.
const BLOCK_CHORD_NOTES: [usize; BEATS] = [4, 4, 4, 4];
const BALLAD_QUARTER_CHORD_NOTES: [usize; BEATS] = [4, 3, 4, 3];

/// A note or chord heard: when it starts in the scene, and its MIDI numbers, lowest first.
type Heard = (Rational, Vec<i64>);

/// A song of a subgenre made under a seed: its chart and the set holding it.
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

/// The kinds of generator a track's clip in a scene plays through, in order, each with its name.
fn generators_of(set: &Setlist, scene: usize, track: &str) -> Vec<(String, String)> {
    let Some(clip) = set
        .song(SONG)
        .and_then(|song| song.scenes()[scene].clip_slot(track))
    else {
        return Vec::new();
    };
    clip.chain_names()
        .iter()
        .filter_map(|name| set.chain(name))
        .flat_map(|chain| chain.steps().to_vec())
        .collect()
}

/// A stored value of an Accompaniment, as its file writes it.
fn accompaniment_value(set: &Setlist, name: &str, setting: &str) -> Option<String> {
    let accompaniment = set.generator(ACCOMPANIMENTS, name)?;
    accompaniment
        .stored_value(setting)
        .filter(|value| !value.is_null())
        .map(Data::as_written)
}

/// Holds that a member's clip in a scene plays through its Musician, an Accompaniment in keys/band mode with a style
/// and no Chords from, then its Timing where its type leans; the label names the song in a failure.
fn assert_plays_style(set: &Setlist, scene: usize, member: &BandMember, style: AccompanimentStyle) {
    let label = format!("{}, scene {scene}", member.style.track);
    let steps = generators_of(set, scene, member.style.track);
    let kinds: Vec<&str> = steps.iter().map(|(kind, _)| kind.as_str()).collect();
    let mut expected = vec![MUSICIAN, ACCOMPANIMENT];
    if member.player_type.lean().is_some() {
        expected.push(TIMING);
    }
    assert_eq!(kinds, expected, "{label}");
    let name = &steps[1].1;
    let mode = accompaniment_value(set, name, AccompanimentSetting::MODE);
    assert_eq!(mode.as_deref(), Some(KEYS_BAND), "{label}");
    let written = accompaniment_value(set, name, AccompanimentSetting::STYLE);
    assert_eq!(written.as_deref(), Some(style.word()), "{label}");
    assert_eq!(accompaniment_value(set, name, CHORDS_FROM), None, "{label}");
}

#[test]
fn every_state_with_a_keys_band_style_plays_musician_then_accompaniment_then_timing() {
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let (chart, set) = made(subgenre, seed);
            for played in scenes_playing(&chart, &AccompanimentStyle::ALL) {
                let member = &chart.band[played.member];
                let style = style_in(member, &chart.sections[played.scene]);
                let style = style.expect("the scene's state has a style");
                assert_plays_style(&set, played.scene, member, style);
            }
        }
    }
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
            if plays_one && chart.plays(member, section) {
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

#[test]
fn every_walking_bass_steps_quarter_by_quarter_into_each_next_chords_root() {
    let walking = [AccompanimentStyle::WalkingBass];
    let mut stepped = 0;
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let (chart, set) = made(subgenre, seed);
            let scenes = scenes_playing(&chart, &walking);
            if scenes.is_empty() {
                continue;
            }
            let grid = rendered(&set);
            for played in &scenes {
                stepped += assert_walks(&grid, played, &chart);
            }
        }
    }
    assert!(stepped > 0, "no walking bass steps into a new root");
}

/// The notes a chord style strikes on each beat of a bar, for the chord styles held here.
fn notes_on_the_beats(style: AccompanimentStyle) -> Option<[usize; BEATS]> {
    match style {
        AccompanimentStyle::BlockChords => Some(BLOCK_CHORD_NOTES),
        AccompanimentStyle::BalladQuarterChords => Some(BALLAD_QUARTER_CHORD_NOTES),
        _ => None,
    }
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
fn every_block_chord_and_ballad_quarter_chord_keyboard_strikes_its_chords_on_the_beats() {
    let styles = [
        AccompanimentStyle::BlockChords,
        AccompanimentStyle::BalladQuarterChords,
    ];
    let mut held = 0;
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let (chart, set) = made(subgenre, seed);
            let scenes = scenes_playing(&chart, &styles);
            if scenes.is_empty() {
                continue;
            }
            let grid = rendered(&set);
            for played in &scenes {
                held += assert_strikes_the_beats(&grid, played, &chart);
            }
        }
    }
    assert!(
        held > 0,
        "no keyboard plays block chords or ballad quarter chords"
    );
}
