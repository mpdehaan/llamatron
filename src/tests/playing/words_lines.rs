// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each pass of a pattern says the next line of its Words, spread over the whole pass (SYN-37.16): the lines in order,
//! starting over when they run out, their count going on from pass to pass and through the scene's repeats, and
//! starting from the first line when a scene is launched afresh; however many notes a pass holds, it says one line, at
//! the pitch its notes have steered to; a pattern with no Words says none.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::clip::FinishedClip;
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
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::{self, NewTrack};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;
use llamatron_tests::scenarios::{first_clip, rendered};
use llamatron_tests::{test_names, track_id};

const TRACK: &str = test_names::LEAD;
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
/// How many times a clip or a scene plays: once, or more.
const ONCE: i64 = 1;
const TWICE: i64 = 2;
const FOUR_TIMES: i64 = 4;

/// How the test's song plays its one pattern: the pattern's steps, each the degree it plays or none, and its Words; how
/// many times the clip plays it over; how many times the first scene repeats; and whether a second scene follows,
/// playing the same clip.
struct Played<'a> {
    degrees: &'a [Option<i64>],
    words: &'a [&'a str],
    clip_repeat: i64,
    scene_repeat: i64,
    scenes: usize,
}

impl<'a> Played<'a> {
    /// A pattern played once, by one scene played once.
    fn once(degrees: &'a [Option<i64>], words: &'a [&'a str]) -> Played<'a> {
        Played { degrees, words, clip_repeat: ONCE, scene_repeat: ONCE, scenes: 1 }
    }

    fn set(&self) -> Setlist {
        let mut set = Setlist::empty().expect("an empty set");
        set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
        let scale = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
        set.add_item(SetSectionWords::SCALES, test_names::C_MAJOR, Item::Scale(scale))
            .expect("the scale");
        let pattern = Item::Pattern(pattern_of(self.degrees, self.words));
        set.add_item(SetSectionWords::PATTERNS, TRACK, pattern).expect("the pattern");
        let song = set.song_mut(spec::SONG).expect("the song");
        song.set(&song::SCALE, Some(test_names::C_MAJOR.to_string()))
            .expect("the scale just added");
        let new_track = NewTrack { name: TRACK, place: None, kind: TrackType::Normal };
        song.add_track(&new_track, Instrument::general_midi(None).expect("an instrument"));
        let track = track_id(song, TRACK);
        for (index, name) in
            [test_names::ONE, test_names::AFTER].into_iter().take(self.scenes).enumerate()
        {
            song.add_scene(index, name);
            let mut clip = ClipSlot::playing(TRACK).expect("a clip plays the pattern");
            clip.set_repeat(Some(self.clip_repeat)).expect("the clip's repeat");
            song.replace_or_add_clip(index, track, clip);
        }
        let first = song.scene_mut(0).expect("the first scene");
        first.set(&scene::REPEAT, Some(self.scene_repeat)).expect("the scene's repeat");
        set.check_references().expect("the song reads");
        set
    }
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

/// The lines a clip says, each with where it starts, in whole notes, and the pitch and length of the note it is said
/// on.
fn lines_of(clip: &FinishedClip) -> Vec<(Rational, u16, i64, Rational)> {
    let (notes, _) = timed_events(clip).expect("the clip's notes");
    line_notes(&clip.lines, &notes)
        .iter()
        .filter_map(|note| {
            let said = note.words_line?;
            Some((note.start, said.line, note.midi_number, said.length))
        })
        .collect()
}

/// The lines the first scene's clip says.
fn lines_said(set: &Setlist) -> Vec<(Rational, u16, i64, Rational)> {
    lines_of(&first_clip(set, TRACK))
}

/// The line each written-out play of each scene starts its clip with, in the song's order.
fn first_line_of_each_play(set: &Setlist) -> Vec<Option<u16>> {
    let song = set.song(spec::SONG).expect("the song");
    let track = track_id(song, TRACK);
    let grid = rendered(set);
    let first_line = |clip: &FinishedClip| lines_of(clip).first().map(|(_, line, ..)| *line);
    grid.rows.iter().map(|row| row.clip_of(track).and_then(first_line)).collect()
}

fn bars(count: i128) -> Rational {
    Rational::new(BAR.0, BAR.1) * Rational::whole(count)
}

/// Bars a pattern lasts: one or two.
const ONE_BAR: usize = 1;
const TWO_BARS: usize = 2;

#[test]
fn a_line_spans_its_whole_pattern() {
    let degrees = first_beats(&[Some(ROOT); TWO_BARS]);
    let said = lines_said(&Played::once(&degrees, &COUNTDOWN).set());
    let first_line = 0;
    assert_eq!(said.len(), 1, "one pass says one line");
    let (start, line, _, length) = said[0];
    assert_eq!((start, line, length), (Rational::ZERO, first_line, bars(TWO_BARS as i128)));
}

#[test]
fn each_pass_says_the_next_line_and_the_lines_start_over() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let played = Played { clip_repeat: FOUR_TIMES, ..Played::once(&degrees, &COUNTDOWN) };
    let said: Vec<(Rational, u16)> =
        lines_said(&played.set()).iter().map(|(start, line, ..)| (*start, *line)).collect();
    let expected: Vec<(Rational, u16)> = (0..FOUR_TIMES as usize)
        .map(|pass| (bars(pass as i128), (pass % COUNTDOWN.len()) as u16))
        .collect();
    assert_eq!(said, expected);
}

#[test]
fn a_scenes_repeat_says_the_next_line() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let played =
        Played { clip_repeat: TWICE, scene_repeat: TWICE, ..Played::once(&degrees, &COUNTDOWN) };
    let (first_play, repeat) = (0, 2);
    assert_eq!(first_line_of_each_play(&played.set()), vec![Some(first_play), Some(repeat)]);
}

#[test]
fn a_scene_launched_afresh_says_the_first_line() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let two_scenes = 2;
    let played =
        Played { scene_repeat: TWICE, scenes: two_scenes, ..Played::once(&degrees, &COUNTDOWN) };
    let (first_play, repeat, next_scene) = (0, 1, 0);
    let expected = vec![Some(first_play), Some(repeat), Some(next_scene)];
    assert_eq!(first_line_of_each_play(&played.set()), expected);
}

/// A line too long for its pass is still given the pass alone, which the voice squeezes it into.
#[test]
fn a_long_line_is_given_its_pass_to_be_squeezed_into() {
    let degrees = first_beats(&[Some(ROOT); ONE_BAR]);
    let long = ["a line far too long to be said in the one bar the pattern lasts at any pace"];
    let said = lines_said(&Played::once(&degrees, &long).set());
    let lengths: Vec<Rational> = said.iter().map(|(.., length)| *length).collect();
    assert_eq!(lengths, vec![bars(ONE_BAR as i128)]);
}

#[test]
fn a_busy_melody_says_one_line_a_pass() {
    let every_step = vec![Some(ROOT); BAR_STEPS * TWO_BARS];
    let starts: Vec<Rational> = lines_said(&Played::once(&every_step, &COUNTDOWN).set())
        .iter()
        .map(|(start, ..)| *start)
        .collect();
    assert_eq!(starts, vec![Rational::ZERO]);
}

#[test]
fn a_line_takes_the_pitch_of_its_passes_first_note() {
    let pitch_of = |degree: i64| {
        let degrees = first_beats(&[Some(degree), None]);
        lines_said(&Played::once(&degrees, &COUNTDOWN).set()).first().map(|(_, _, pitch, _)| *pitch)
    };
    assert_ne!(pitch_of(FIFTH), pitch_of(ROOT), "a line takes its note's pitch");
}

#[test]
fn a_pattern_with_no_words_says_no_line() {
    let degrees = first_beats(&[Some(ROOT); TWO_BARS]);
    assert!(lines_said(&Played::once(&degrees, &[]).set()).is_empty());
}
