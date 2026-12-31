// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators built into a track or a clip are read from a set file with every setting usable.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::accompaniment::{AccompanimentMode, MODE};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::voicing::{
    highest_note, lowest_note, HIGHEST_NOTE, LOWEST_NOTE,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::setlist::Setlist;

use crate::list_operations::{add_pattern, drop_on, first_cell};
use crate::operations::{one_song_set, RIFF, SONG};

/// A Style that voices its chords.
fn voice_leading() -> Option<GeneratorSettings> {
    let mut style = GeneratorSettings::of_kind(ACCOMPANIMENT)?;
    style.set(&MODE, Some(AccompanimentMode::VoiceLeading)).ok()?;
    Some(style)
}

/// The same Style with its lowest note above its highest, as only a file can write it.
fn crossed_voice_leading() -> Option<GeneratorSettings> {
    let (lowest, highest) = (72, 36);
    let mut style = voice_leading()?;
    style.set(&LOWEST_NOTE, Some(lowest)).ok()?;
    style.set(&HIGHEST_NOTE, Some(highest)).ok()?;
    Some(style)
}

fn limits(style: &GeneratorSettings) -> (i64, i64) {
    (lowest_note(style), highest_note(style))
}

#[test]
fn a_style_built_into_a_track_or_a_clip_with_crossed_limits_voices_between_the_defaults() {
    let mut set = one_song_set().expect("a set of one song");
    add_pattern(&mut set, RIFF).expect("a riff");
    let (scene, track) = first_cell(&set).expect("the first cell");
    assert!(drop_on(&mut set, scene, track, RIFF), "a clip");
    let song = set.song_mut(SONG).expect("the song");
    let row = song.scene_index(scene).expect("the scene");
    let crossed = crossed_voice_leading().expect("a Style with crossed limits");
    let of_song = song.track_mut(track).expect("the track");
    of_song.set_built_in(ACCOMPANIMENT, Some(&crossed)).expect("built into the track");
    let mut clip = song.scenes()[row].clip_slot(track).cloned().expect("the clip");
    clip.set_built_in(ACCOMPANIMENT, Some(&crossed)).expect("built into the clip");
    song.replace_or_add_clip(row, track, clip);
    let opened = Setlist::from_data(&set.to_data()).expect("the saved set opens");
    let song = opened.song(SONG).expect("the song");
    let of_track = song.track(track).and_then(|track| track.built_in(ACCOMPANIMENT));
    let of_clip = song.scenes()[row].clip_slot(track).and_then(|clip| clip.built_in(ACCOMPANIMENT));
    let defaults = limits(&voice_leading().expect("a Style"));
    assert_eq!(of_track.as_ref().map(limits), Some(defaults), "the track's");
    assert_eq!(of_clip.as_ref().map(limits), Some(defaults), "the clip's");
}
