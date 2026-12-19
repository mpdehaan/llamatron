// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each bar line of a clip says the next line of the Words of the pattern playing there (SYN-37.15): the lines in
//! order, looping, their count going on as the pattern plays again; however many notes a bar holds, it says one line,
//! for its bar, at the pitch its notes have steered to, and a bar with no note says its line at the last note's pitch;
//! a pattern with no Words says none.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::said_lines::line_notes;
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{
    ChordQualityWords, PatternRowWords, SetSectionWords,
};
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::{Pattern, WORDS};
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::{self, NewTrack};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;
use llamatron_tests::scenarios::first_clip;
use llamatron_tests::{test_names, track_id};

const TRACK: &str = test_names::LEAD;
const FIRST_SCENE: usize = 0;
/// A quarter note, each step's length, and the steps of a bar of four.
const STEP_SIZE: (i128, i128) = (1, 4);
const BAR_STEPS: usize = 4;
/// A bar of four, in whole notes.
const BAR: (i128, i128) = (1, 1);
/// The countdown the tests' patterns say, three lines.
const COUNTDOWN: [&str; 3] = ["Count from three", "Then two", "Then one"];
/// The degrees a step plays: the key's root, and its fifth, a note the root's pitch is told apart from.
const ROOT: i64 = 1;
const FIFTH: i64 = 5;

/// A song whose one track plays, a number of times over in one clip, a pattern of steps with Words: each step the
/// degree it plays, or none.
fn played(degrees: &[Option<i64>], words: &[&str], repeat: i64) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let scale = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
    set.add_item(SetSectionWords::SCALES, test_names::C_MAJOR, Item::Scale(scale))
        .expect("the scale");
    let pattern = Item::Pattern(pattern_of(degrees, words));
    set.add_item(SetSectionWords::PATTERNS, TRACK, pattern).expect("the pattern");
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::SCALE, Some(test_names::C_MAJOR.to_string())).expect("the scale just added");
    let new_track = NewTrack { name: TRACK, place: None, kind: TrackType::Normal };
    song.add_track(&new_track, Instrument::general_midi(None).expect("an instrument"));
    song.add_scene(FIRST_SCENE, test_names::ONE);
    let mut clip = ClipSlot::playing(TRACK).expect("a clip plays the pattern");
    clip.set_repeat(Some(repeat)).expect("the clip's repeat");
    let track = track_id(song, TRACK);
    song.replace_or_add_clip(FIRST_SCENE, track, clip);
    set.check_references().expect("the song reads");
    set
}

/// A pattern whose steps each play their degree, or nothing, and which says some Words.
fn pattern_of(degrees: &[Option<i64>], words: &[&str]) -> Pattern {
    let step_size = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let mut pattern = Pattern::blank(degrees.len() as i64, None, TrackType::Normal, step_size)
        .expect("a pattern");
    for (step, degree) in degrees.iter().enumerate() {
        if let Some(degree) = degree {
            pattern
                .set_value(PatternRowWords::DEGREE, step, Some(Data::whole(*degree)))
                .expect("the degree");
        }
    }
    let lines: Vec<String> = words.iter().map(|line| line.to_string()).collect();
    pattern.set(&WORDS, Some(lines)).expect("the words");
    pattern
}

/// Bars whose first step plays a degree, the others resting, one bar for each degree given.
fn first_beats(degrees: &[Option<i64>]) -> Vec<Option<i64>> {
    degrees
        .iter()
        .flat_map(|degree| std::iter::once(*degree).chain([None; BAR_STEPS - 1]))
        .collect()
}

/// The lines the clip's bar lines say, each with where it starts, in whole notes, and the pitch and length of the
/// note it is said on.
fn lines_said(set: &Setlist) -> Vec<(Rational, u16, i64, Rational)> {
    let clip = first_clip(set, TRACK);
    let (notes, _) = timed_events(&clip).expect("the clip's notes");
    line_notes(&clip.lines, &notes)
        .iter()
        .filter_map(|note| {
            let said = note.words_line?;
            Some((note.start, said.line, note.midi_number, said.length))
        })
        .collect()
}

fn bar() -> Rational {
    Rational::new(BAR.0, BAR.1)
}

fn bars(count: i128) -> Rational {
    bar() * Rational::whole(count)
}

/// Bars a test plays: one, two, or four, more than the countdown's lines.
const ONE_BAR: usize = 1;
const TWO_BARS: usize = 2;
const FOUR_BARS: usize = 4;

#[test]
fn each_bar_line_says_the_next_line_and_the_lines_loop() {
    let once = 1;
    let set = played(&first_beats(&[Some(ROOT); FOUR_BARS]), &COUNTDOWN, once);
    let said: Vec<(Rational, u16)> =
        lines_said(&set).iter().map(|(start, line, ..)| (*start, *line)).collect();
    let expected: Vec<(Rational, u16)> = (0..FOUR_BARS)
        .map(|place| (bars(place as i128), (place % COUNTDOWN.len()) as u16))
        .collect();
    assert_eq!(said, expected);
}

#[test]
fn a_line_is_said_for_its_bar() {
    let once = 1;
    let set = played(&first_beats(&[Some(ROOT); TWO_BARS]), &COUNTDOWN, once);
    let lengths: Vec<Rational> = lines_said(&set).iter().map(|(.., length)| *length).collect();
    assert_eq!(lengths, vec![bar(); TWO_BARS]);
}

#[test]
fn the_pattern_looping_says_the_next_line_rather_than_starting_over() {
    let three_times = 3;
    let set = played(&first_beats(&[Some(ROOT); ONE_BAR]), &COUNTDOWN, three_times);
    let lines: Vec<u16> = lines_said(&set).iter().map(|(_, line, ..)| *line).collect();
    let each_in_turn: Vec<u16> = (0..COUNTDOWN.len() as u16).collect();
    assert_eq!(lines, each_in_turn);
}

#[test]
fn a_busy_melody_says_one_line_a_bar() {
    let once = 1;
    let every_step = vec![Some(ROOT); BAR_STEPS * TWO_BARS];
    let set = played(&every_step, &COUNTDOWN, once);
    let starts: Vec<Rational> = lines_said(&set).iter().map(|(start, ..)| *start).collect();
    let bar_lines: Vec<Rational> = (0..TWO_BARS).map(|place| bars(place as i128)).collect();
    assert_eq!(starts, bar_lines);
}

#[test]
fn a_bar_with_no_note_says_its_line_at_the_last_notes_pitch() {
    let once = 1;
    let set = played(&first_beats(&[Some(FIFTH), None]), &COUNTDOWN, once);
    let pitches: Vec<i64> = lines_said(&set).iter().map(|(_, _, pitch, _)| *pitch).collect();
    let first = pitches.first().copied();
    assert_eq!(pitches.len(), TWO_BARS, "both bars say a line");
    assert_eq!(pitches.last().copied(), first, "the silent bar keeps the fifth's pitch");
    let (fifth_set, root_set) = (
        played(&first_beats(&[Some(FIFTH)]), &COUNTDOWN, once),
        played(&first_beats(&[Some(ROOT)]), &COUNTDOWN, once),
    );
    let pitch_of = |set: &Setlist| lines_said(set).first().map(|(_, _, pitch, _)| *pitch);
    assert_ne!(pitch_of(&fifth_set), pitch_of(&root_set), "a line takes its bar's note's pitch");
}

#[test]
fn a_pattern_with_no_words_says_no_line() {
    let once = 1;
    let set = played(&first_beats(&[Some(ROOT); TWO_BARS]), &[], once);
    assert!(lines_said(&set).is_empty());
}
