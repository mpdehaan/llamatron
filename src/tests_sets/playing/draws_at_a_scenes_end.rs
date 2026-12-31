// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Draw goes on from scene to scene by the steps that are heard: a step of a looping clip that would start as its
//! scene ends takes no number.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{DrawUse, DRAW_NOTE_ROWS};
use llamatron_model::objects::clip::LOOP;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::draw_settings::SLOTS;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_tests_sets::scenarios::{
    add_playing_track, heard_chords, pattern_of, played_once, rendered, song_of_pattern,
};
use llamatron_tests_sets::{test_names, track_id};

const STEPS_IN_A_BAR: usize = 4;
/// The bars of the pattern that draws, and of the scene it loops in.
const PATTERN_BARS: usize = 4;
const SCENE_BARS: usize = 2;
/// The degree a bar starts with, to which the Draw adds its number.
const DEGREE: i64 = 1;
const DRAWN: [i64; 4] = [1, 2, 3, 4];
/// The notes of the degrees 2 to 5 in C major, which the four numbers make of the first degree.
const FIRST: i64 = 62;
const SECOND: i64 = 64;
const THIRD: i64 = 65;
const FOURTH: i64 = 67;

#[test]
fn a_looping_clips_step_at_the_end_of_its_scene_takes_no_number_from_a_draw() {
    let mut degrees = [None; PATTERN_BARS * STEPS_IN_A_BAR];
    let bar_starts = (0..degrees.len()).step_by(STEPS_IN_A_BAR);
    bar_starts.clone().for_each(|step| degrees[step] = Some(DEGREE));
    let (draw, row) = DRAW_NOTE_ROWS[0];
    let mut drawing = pattern_of(&degrees, &[]);
    for step in bar_starts {
        let adds = Some(Data::whole(DrawUse::ADD));
        drawing.set_value(row, step, adds).expect("the step uses the Draw");
    }
    let mut set = song_of_pattern(drawing, TrackType::Normal, Instrument::off());
    let scene = pattern_of(&[Some(DEGREE); SCENE_BARS * STEPS_IN_A_BAR], &[]);
    add_playing_track(&mut set, test_names::BASS, scene);
    let song = set.song_mut(spec::SONG).expect("the song");
    let numbers = DRAWN.map(Some).to_vec();
    song.change_draw(draw, |draw| draw.set(&SLOTS, Some(numbers))).expect("the Draw");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scene_mut(0).and_then(|scene| scene.clip_slot_mut(lead)).expect("the clip");
    clip.set(&LOOP, Some(true)).expect("it loops");
    song.add_scene(1, test_names::AFTER);
    song.replace_or_add_clip(1, lead, played_once(test_names::LEAD));

    let played = rendered(&set);
    let notes = |scene: usize| -> Vec<i64> {
        let clip = played.rows[scene].clip_of(lead).expect("the lead's clip");
        heard_chords(clip).into_iter().flat_map(|(_, pitches)| pitches).collect()
    };
    assert_eq!(notes(0), [FIRST, SECOND]);
    assert_eq!(notes(1), [THIRD, FOURTH, FIRST, SECOND]);
}
