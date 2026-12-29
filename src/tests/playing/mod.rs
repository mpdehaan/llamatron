// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Sets played into clips: every set and every demo, every setting, and songs made to hold one thing each.

mod a_clip_plays_in_its_scale;
mod a_clip_runs_through_its_generators;
mod a_pattern_played_again;
mod a_wandering_pattern_with_an_ending;
mod accompaniment_guitar;
mod accompaniment_keys_band;
mod accompaniment_strum;
mod arranged_length;
#[cfg(target_os = "macos")]
mod buffer_sizes;
mod chosen_grooves;
mod default_velocity;
mod draws_at_a_scenes_end;
mod empty_scene;
mod every_set;
mod every_setting;
mod fades;
mod fluidsynth_tracks;
pub(crate) mod fluidsynth_wav;
mod glides;
mod guitar_bass_places;
mod guitar_clip_tunings;
mod guitar_places;
mod guitar_single_notes;
mod guitar_strokes;
mod guitar_strum_accents;
mod guitar_strums;
mod imported_names;
mod keyswitches;
mod kits;
mod long_wav;
mod looping;
pub(crate) mod loudness;
mod mixers;
mod musician;
mod musician_over_accompaniment;
mod musician_touch;
mod note_marks;
mod outside_volumes;
#[cfg(target_os = "macos")]
mod plugin_effects;
#[cfg(target_os = "macos")]
mod plugin_tracks;
mod ramp_lengths;
mod repeated_notes;
mod route_from_an_lfo_left_out;
mod shared_names;
#[cfg(target_os = "macos")]
mod song_starts;
mod step_size;
#[cfg(target_os = "macos")]
mod use_from_other_track;
mod wav_levels;
mod wav_seeds;
mod words_lines;

use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::constants::spec;
use llamatron_tests::scenarios::rendered;

/// The scenario's song exported as a MIDI file of a kind, played with the tests' seed.
fn midi_file(set: &Setlist, kind: SongFileKind) -> Vec<u8> {
    let (_, bytes) = song_file(&rendered(set), spec::SONG, kind).expect("the file writes");
    bytes
}
