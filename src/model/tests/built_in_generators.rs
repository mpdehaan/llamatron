// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators built into a track or a clip are read from a set file as the set's own generators are.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::chords::{HIGHEST_OCTAVE, LOWEST_OCTAVE};
use llamatron_model::objects::generators::constants::generators::CHORDS;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::setlist::Setlist;

use crate::list_operations::{add_pattern, drop_on, first_cell};
use crate::operations::{one_song_set, RIFF, SONG};

/// A Chords whose lowest octave stands above its highest, as only a file can write it.
fn crossed_chords() -> Option<GeneratorSettings> {
    let (lowest, highest) = (6, 2);
    let mut chords = GeneratorSettings::of_kind(CHORDS)?;
    chords.set(&LOWEST_OCTAVE, Some(lowest)).ok()?;
    chords.set(&HIGHEST_OCTAVE, Some(highest)).ok()?;
    Some(chords)
}

/// The octaves a Chords voices its chords between.
fn octaves(chords: &GeneratorSettings) -> (i64, i64) {
    (chords.get(&LOWEST_OCTAVE), chords.get(&HIGHEST_OCTAVE))
}

#[test]
fn chords_built_into_a_track_or_a_clip_with_crossed_octaves_voice_between_the_defaults() {
    let mut set = one_song_set().expect("a set of one song");
    add_pattern(&mut set, RIFF).expect("a riff");
    let (scene, track) = first_cell(&set).expect("the first cell");
    assert!(drop_on(&mut set, scene, track, RIFF), "a clip");
    let song = set.song_mut(SONG).expect("the song");
    let row = song.scene_index(scene).expect("the scene");
    let crossed = crossed_chords().expect("a Chords with crossed octaves");
    let of_song = song.track_mut(track).expect("the track");
    of_song.set_built_in(CHORDS, Some(&crossed)).expect("built into the track");
    let mut clip = song.scenes()[row].clip_slot(track).cloned().expect("the clip");
    clip.set_built_in(CHORDS, Some(&crossed)).expect("built into the clip");
    song.replace_or_add_clip(row, track, clip);
    let opened = Setlist::from_data(&set.to_data()).expect("the saved set opens");
    let song = opened.song(SONG).expect("the song");
    let of_track = song.track(track).and_then(|track| track.built_in(CHORDS));
    let of_clip = song.scenes()[row].clip_slot(track).and_then(|clip| clip.built_in(CHORDS));
    let defaults = octaves(&GeneratorSettings::of_kind(CHORDS).expect("a Chords"));
    assert_eq!(of_track.as_ref().map(octaves), Some(defaults), "the track's");
    assert_eq!(of_clip.as_ref().map(octaves), Some(defaults), "the clip's");
}
