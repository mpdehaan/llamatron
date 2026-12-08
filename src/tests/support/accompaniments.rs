// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Songs whose clip plays through Accompaniments, built through the model's own operations as the tracker's pages
//! build them: in keys/band mode over the chords another track plays or over the chords the clip writes itself, in
//! any chain of Accompaniments over the clip's own chords, and built into the clip ahead of the track's Musician.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::accompaniment::{
    AccompanimentMode, AccompanimentSettings,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::named::{Chain, NamedScale};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::{NewTrack, Song};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::defaults::DEFAULT_TEMPO;
use llamatron_model::values::tables::note::NoteName;
use llamatron_names::file_format::{Quality, Row, Section};
use llamatron_names::generator_names::{ACCOMPANIMENT, ACCOMPANIMENTS, MUSICIAN};
use llamatron_names::spec;

use crate::test_names;

/// The track that plays the chords, and the track whose clip plays through the Accompaniment.
pub const CHORDS_TRACK: &str = test_names::GUIDE;
pub const PLAYER_TRACK: &str = test_names::KEYS;
/// The degrees of the two bars' chords, I and IV, and the notes of each chord.
const CHORD_DEGREES: [i64; 2] = [1, 4];
const TRIAD_NOTES: i64 = 3;
/// The place of the scenario's one scene.
const FIRST_SCENE: usize = 0;

/// What the player's clip writes: one note held for both bars under another track's chords, or the chords
/// themselves.
#[derive(Clone, Copy, Debug)]
pub enum Written {
    /// The key's root held for two bars, the Accompaniment's Chords from naming the chords track.
    HeldRootUnderChordsTrack,
    /// A triad on I for a bar and then on IV, the Accompaniment reading them as its chords.
    OwnChords,
}

/// An Accompaniment in the player's chain: the name the set holds it by, and its settings.
pub struct AccompanimentStep {
    pub name: &'static str,
    pub settings: GeneratorSettings,
}

/// An Accompaniment in keys/band mode with a style.
pub fn keys_band(style: &str) -> GeneratorSettings {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    accompaniment
        .set_mode(Some(AccompanimentMode::KeysBand))
        .expect("keys/band mode");
    accompaniment
        .set_style_word(Some(style.to_string()))
        .expect("a style");
    accompaniment
}

/// An Accompaniment in strum mode whose strum takes a number of milliseconds from its first string to its last.
pub fn strum(spread: i64) -> GeneratorSettings {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    accompaniment
        .set_mode(Some(AccompanimentMode::Strum))
        .expect("strum mode");
    accompaniment.set_spread(Some(spread)).expect("a spread");
    accompaniment
}

/// A song in C major whose player's clip, written in an octave, plays through an Accompaniment in keys/band mode
/// with a style; a chords track plays a bar of C and then a bar of F.
pub fn keys_band_over_c_then_f(style: &str, written: Written, octave: i64) -> Setlist {
    let mut accompaniment = keys_band(style);
    if let Written::HeldRootUnderChordsTrack = written {
        accompaniment
            .set_chords_from(Some(CHORDS_TRACK.to_string()))
            .expect("the chords track");
    }
    let step = AccompanimentStep {
        name: PLAYER_TRACK,
        settings: accompaniment,
    };
    accompanied_c_then_f(vec![step], written, octave)
}

/// A song in C major whose player's clip, written in an octave, plays through a chain of Accompaniments in order;
/// a chords track plays a bar of C and then a bar of F.
pub fn accompanied_c_then_f(
    steps: Vec<AccompanimentStep>,
    written: Written,
    octave: i64,
) -> Setlist {
    let mut set = song_of_two_tracks(written, octave);
    let mut chain = Chain::default();
    for step in steps {
        set.add_item(ACCOMPANIMENTS, step.name, Item::Generator(step.settings))
            .expect("the Accompaniment");
        chain.add_step(ACCOMPANIMENT, step.name);
    }
    set.add_item(Section::CHAINS, PLAYER_TRACK, Item::Chain(chain))
        .expect("the chain");
    let song = the_song(&mut set);
    song.add_scene(FIRST_SCENE, test_names::ONE);
    song.replace_or_add_clip(FIRST_SCENE, CHORDS_TRACK, played_once(CHORDS_TRACK));
    let mut played = played_once(PLAYER_TRACK);
    played
        .set_chains(Some(vec![PLAYER_TRACK.to_string()]))
        .expect("the player's chain");
    song.replace_or_add_clip(FIRST_SCENE, PLAYER_TRACK, played);
    set.check_references().expect("the song reads");
    set
}

/// A song in C major whose player's clip writes a bar of C and a bar of F in an octave and plays them through an
/// Accompaniment built into the clip, then the Musician on the player's track's Musician tab.
pub fn played_by_musician_c_then_f(
    accompaniment: &GeneratorSettings,
    musician: &GeneratorSettings,
    octave: i64,
) -> Setlist {
    let mut set = song_of_two_tracks(Written::OwnChords, octave);
    let song = the_song(&mut set);
    song.track_mut(PLAYER_TRACK)
        .expect("the player's track")
        .set_built_in(MUSICIAN, Some(&switched_on(musician)))
        .expect("the player's Musician");
    song.add_scene(FIRST_SCENE, test_names::ONE);
    let mut played = played_once(PLAYER_TRACK);
    played
        .set_built_in(ACCOMPANIMENT, Some(&switched_on(accompaniment)))
        .expect("the clip's Accompaniment");
    song.replace_or_add_clip(FIRST_SCENE, PLAYER_TRACK, played);
    set.check_references().expect("the song reads");
    set
}

/// A song in C major with a chords track playing a bar of C and then a bar of F, and the player's track and its
/// pattern as the clip writes it, in an octave.
fn song_of_two_tracks(written: Written, octave: i64) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let scale = NamedScale::of(NoteName::C, Quality::MAJOR).expect("C major");
    set.add_item(Section::SCALES, test_names::C_MAJOR, Item::Scale(scale))
        .expect("the scale");
    let song = the_song(&mut set);
    song.set_scale(Some(test_names::C_MAJOR.to_string()))
        .expect("the scale just added");
    for track in [CHORDS_TRACK, PLAYER_TRACK] {
        let new_track = NewTrack {
            name: track,
            place: None,
            kind: TrackKind::Normal,
        };
        song.add_track(&new_track, Instrument::general_midi(None));
    }
    let chords = Item::Pattern(chords_pattern(octave));
    set.add_item(Section::PATTERNS, CHORDS_TRACK, chords)
        .expect("the chords");
    let part = match written {
        Written::HeldRootUnderChordsTrack => held_root(octave),
        Written::OwnChords => chords_pattern(octave),
    };
    set.add_item(Section::PATTERNS, PLAYER_TRACK, Item::Pattern(part))
        .expect("the part");
    set
}

/// The scenario's song.
fn the_song(set: &mut Setlist) -> &mut Song {
    set.song_mut(spec::SONG).expect("the scenario's song")
}

/// A clip playing a pattern once.
fn played_once(pattern: &str) -> ClipSlot {
    let mut clip = ClipSlot::playing(pattern);
    clip.set_repeat(Some(1)).expect("played once");
    clip
}

/// A built-in generator's settings switched on, as a track or a clip holds them.
fn switched_on(settings: &GeneratorSettings) -> GeneratorSettings {
    let mut on = settings.clone();
    on.set_switched_on(Some(true)).expect("switched on");
    on
}

/// A triad on each of the chord degrees in an octave, a bar each.
fn chords_pattern(octave: i64) -> Pattern {
    let bar = Rational::whole(1);
    let steps = CHORD_DEGREES.len() as i64;
    let mut pattern = Pattern::blank(steps, None, TrackKind::Normal, bar).expect("a pattern");
    for (step, degree) in CHORD_DEGREES.iter().enumerate() {
        pattern
            .set_value(Row::DEGREE, step, Some(Data::whole(*degree)))
            .expect("the degree");
        pattern
            .set_value(Row::OCTAVE, step, Some(Data::whole(octave)))
            .expect("the octave");
        pattern
            .set_value(Row::CHORD, step, Some(Data::whole(TRIAD_NOTES)))
            .expect("the chord");
    }
    pattern
}

/// The key's root in an octave, held for two bars.
fn held_root(octave: i64) -> Pattern {
    let bar = Rational::whole(1);
    let steps = CHORD_DEGREES.len() as i64;
    let mut pattern = Pattern::blank(steps, None, TrackKind::Normal, bar).expect("a pattern");
    let (first, second) = (0, 1);
    pattern
        .set_value(Row::DEGREE, first, Some(Data::whole(1)))
        .expect("the degree");
    pattern
        .set_value(Row::OCTAVE, first, Some(Data::whole(octave)))
        .expect("the octave");
    pattern
        .set_value(Row::TIE, second, Some(Data::Bool(true)))
        .expect("the tie");
    pattern
}
