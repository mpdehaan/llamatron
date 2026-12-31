// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set's sound as the WAV export plays it, and a synth and its presets heard so: each plays the tune and the chord
//! of the loudness match's set, a kit its groove.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_math::constants::units::PAIR;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::settings::SOUND;
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::note::DEFAULT_OCTAVE;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry, Suitability};
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::SynthSound;

use crate::scenarios::rendered;
use crate::test_names::{CHORD, SYNTH, TUNE};
use crate::{set_text, track_id, with_replaced};

/// The set: the piano's tune and chord then a Basic's; and what is written over in it.
pub const ENGINES: &str = "playing/loudness_match.yml";
const ENGINE_TYPE: &str = "type: basic";
const TRACK_TYPE: &str = "track_type: normal";
/// The piano's track, and the same muted, so that an engine plays alone where it is in the set.
const PIANO: &str = "name: piano,";
const PIANO_MUTED: &str = "name: piano, mute: true,";
/// The synth's clips, on its track 2 in the scenes 3 and 4, and the same clips playing the groove.
const SYNTH_TUNE: &str = "[3, 2, { patterns: [{ pattern: tune }] }]";
const SYNTH_CHORD: &str = "[4, 2, { patterns: [{ pattern: chord }] }]";
const SYNTH_GROOVES: (&str, &str) =
    ("[3, 2, { patterns: [{ pattern: groove }] }]", "[4, 2, { patterns: [{ pattern: groove }] }]");
/// The set's patterns of pitches.
const PITCHED_PATTERNS: [&str; 2] = [TUNE, CHORD];
/// Each scene's seconds, and how many scenes the piano plays before an engine plays as many.
const SCENE_SECONDS: f64 = 4.0;
pub const PIANO_SCENES: usize = 2;

/// A set's song played offline as the WAV export plays it, before the export writes it: its rate, and its samples
/// from -1 to 1, two to a frame.
pub fn exported_set(setlist: &Setlist) -> (u32, Vec<f64>) {
    let grid = rendered(setlist);
    let document = Document::new(setlist.clone(), None);
    let sound =
        render_song(&SongToRender::new(&document, &grid, TEST_SEED), &ExportProgress::default())
            .expect("the song plays offline");
    (sound.rate, sound.samples)
}

/// A set exported: its rate, its first scenes, and as many scenes after them.
pub fn exported_halves(setlist: &Setlist, scenes: usize) -> (f64, [Vec<f64>; PAIR]) {
    let (rate, mut samples) = exported_set(setlist);
    let rate = f64::from(rate);
    let half = (SCENE_SECONDS * rate) as usize * PAIR * scenes;
    samples.truncate(half * 2);
    let after = samples.split_off(half);
    (rate, [samples, after])
}

/// The set's text with its piano muted and its synth an engine at its defaults, on a track that takes it: the tune
/// and the chord, a kit its groove, after as many scenes of silence.
pub fn engine_set_text(entry: &OscillatorEntry) -> String {
    let kind = TrackType::ALL.iter().find(|kind| oscillators::is_taken(entry.name, kind.takes()));
    let (tune, chord) =
        if entry.range == Suitability::Kit { SYNTH_GROOVES } else { (SYNTH_TUNE, SYNTH_CHORD) };
    let kind = kind.expect("a track takes every type").word();
    let replacements = [
        (PIANO, PIANO_MUTED),
        (ENGINE_TYPE, &format!("type: {}", entry.name)),
        (TRACK_TYPE, &format!("track_type: {kind}")),
        (SYNTH_TUNE, tune),
        (SYNTH_CHORD, chord),
    ];
    with_replaced(set_text(ENGINES), &replacements)
}

/// A preset of a type exported as `exported_sound` exports its sound.
pub fn exported_preset(entry: &OscillatorEntry, preset: &SoundPreset) -> (f64, Vec<f64>) {
    exported_sound(entry, &preset.sound())
}

/// A sound of a type on the synth's track of the loudness match, the tune and the chord moved to the register its type
/// is played in, exported: its rate, and the scenes the synth plays, left and right in turn.
pub fn exported_sound(entry: &OscillatorEntry, sound: &SynthSound) -> (f64, Vec<f64>) {
    let mut set = Setlist::read_text(&engine_set_text(entry)).expect("the set is valid");
    let track = track_id(set.song(SONG).expect("the set's song"), SYNTH);
    let octave = DEFAULT_OCTAVE + (entry.register_octaves)(&sound.part(OSCILLATORS));
    for name in PITCHED_PATTERNS {
        let pattern = set.pattern_mut(name).expect("a pattern of the set");
        for step in note_steps(pattern) {
            pattern
                .set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(octave)))
                .expect("an octave of a type's register");
        }
    }
    let loaded = set.change_instrument(&InstrumentOwner { song: SONG, track }.key(), |held| {
        held.set(&SOUND, Some(sound.clone()))
    });
    loaded.expect("the track plays the sound");
    let (rate, [_, synth]) = exported_halves(&set, PIANO_SCENES);
    (rate, synth)
}
