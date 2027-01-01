// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a Draw stands as the next scene starts: after the last number that was heard, a step of a looping clip that
//! would start as its scene ends taking none, or at its first number again where the scene resets the draws.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{DrawUse, DRAW_NOTE_ROWS};
use llamatron_model::objects::clip::LOOP;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::scene::RESET_DRAWS;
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

/// The notes of the scene after the looping one, by its Reset draws.
const AFTER: [(bool, [i64; PATTERN_BARS]); 2] =
    [(false, [THIRD, FOURTH, FIRST, SECOND]), (true, [FIRST, SECOND, THIRD, FOURTH])];

#[test]
fn a_draw_goes_on_into_the_next_scene_or_starts_again_where_that_scene_resets_the_draws() {
    for (resets, expected) in AFTER {
        let (looping, after) = notes_of_both_scenes(resets);
        assert_eq!(looping, [FIRST, SECOND]);
        assert_eq!(after, expected, "Reset draws {resets}");
    }
}

/// The notes of a looping clip that draws and is cut off by its scene's end, and those of the same pattern in the next
/// scene, which resets the draws or not.
fn notes_of_both_scenes(resets: bool) -> (Vec<i64>, Vec<i64>) {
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
    let next = song.scene_mut(1).expect("the next scene");
    next.set(&RESET_DRAWS, Some(resets)).expect("the switch");

    let played = rendered(&set);
    let notes = |scene: usize| -> Vec<i64> {
        let clip = played.rows[scene].clip_of(lead).expect("the lead's clip");
        heard_chords(clip).into_iter().flat_map(|(_, pitches)| pitches).collect()
    };
    (notes(0), notes(1))
}
