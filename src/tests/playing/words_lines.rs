// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each note a pattern plays is marked with the line of its Words it says: the lines in order, looping, notes starting
//! together sharing one, the count starting again with each pass of the pattern; a pattern with no Words marks none.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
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
/// The notes of a triad, which a chord step plays.
const TRIAD_NOTES: i64 = 3;
const DEGREE: i64 = 1;
/// A quarter note, each step's length.
const STEP_SIZE: (i128, i128) = (1, 4);
/// The countdown the tests' patterns say, three lines.
const COUNTDOWN: [&str; 3] = ["Count from three", "Then two", "Then one"];
/// Each line of the countdown by its place in the Words.
const FIRST_LINE: Option<u16> = Some(0);
const SECOND_LINE: Option<u16> = Some(1);
const THIRD_LINE: Option<u16> = Some(2);

/// What a step of the tests' patterns plays: one note, or a triad.
#[derive(Clone, Copy)]
enum StepContent {
    Note,
    Triad,
}

/// A song whose one track plays, a number of times over in one clip, a pattern of steps with Words.
fn played(steps: &[StepContent], words: &[&str], repeat: i64) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let scale = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
    set.add_item(SetSectionWords::SCALES, test_names::C_MAJOR, Item::Scale(scale))
        .expect("the scale");
    let pattern = Item::Pattern(pattern_of(steps, words));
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

/// A pattern whose steps each play a note or a triad on the key's root, and which says some Words.
fn pattern_of(steps: &[StepContent], words: &[&str]) -> Pattern {
    let step_size = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let mut pattern =
        Pattern::blank(steps.len() as i64, None, TrackType::Normal, step_size).expect("a pattern");
    for (step, sound) in steps.iter().enumerate() {
        pattern
            .set_value(PatternRowWords::DEGREE, step, Some(Data::whole(DEGREE)))
            .expect("the degree");
        if let StepContent::Triad = sound {
            pattern
                .set_value(PatternRowWords::CHORD, step, Some(Data::whole(TRIAD_NOTES)))
                .expect("the chord");
        }
    }
    let lines: Vec<String> = words.iter().map(|line| line.to_string()).collect();
    pattern.set(&WORDS, Some(lines)).expect("the words");
    pattern
}

/// The line each note of the track's clip says, in the order the notes are sent.
fn lines_said(set: &Setlist) -> Vec<Option<u16>> {
    let (notes, _) = timed_events(&first_clip(set, TRACK)).expect("the clip's notes");
    notes.iter().map(|note| note.words_line).collect()
}

#[test]
fn each_note_says_the_next_line_and_the_lines_loop() {
    let note = StepContent::Note;
    let steps = [note, note, note, note];
    let once = 1;
    let said = lines_said(&played(&steps, &COUNTDOWN, once));
    assert_eq!(said, vec![FIRST_LINE, SECOND_LINE, THIRD_LINE, FIRST_LINE]);
}

#[test]
fn the_notes_of_a_chord_share_one_line() {
    let steps = [StepContent::Note, StepContent::Triad, StepContent::Note];
    let once = 1;
    let said = lines_said(&played(&steps, &COUNTDOWN, once));
    let triad = vec![SECOND_LINE; TRIAD_NOTES as usize];
    let expected: Vec<Option<u16>> = [vec![FIRST_LINE], triad, vec![THIRD_LINE]].concat();
    assert_eq!(said, expected);
}

#[test]
fn the_lines_start_again_with_each_pass_of_the_pattern() {
    let note = StepContent::Note;
    let steps = [note, note];
    let twice = 2;
    let said = lines_said(&played(&steps, &COUNTDOWN, twice));
    assert_eq!(said, vec![FIRST_LINE, SECOND_LINE, FIRST_LINE, SECOND_LINE]);
}

#[test]
fn a_pattern_with_no_words_marks_no_note() {
    let note = StepContent::Note;
    let steps = [note, note, note];
    let once = 1;
    let said = lines_said(&played(&steps, &[], once));
    assert_eq!(said, vec![None; steps.len()]);
}

#[test]
fn a_blank_line_is_said_by_its_note_as_nothing() {
    let (ready, go) = ("Ready now", "Go");
    let words = [ready, "", go];
    let note = StepContent::Note;
    let steps = [note, note, note];
    let once = 1;
    let said = lines_said(&played(&steps, &words, once));
    let texts: Vec<Option<&str>> =
        said.iter().map(|line| line.map(|line| words[usize::from(line)])).collect();
    assert_eq!(texts, vec![Some(ready), Some(""), Some(go)]);
}
