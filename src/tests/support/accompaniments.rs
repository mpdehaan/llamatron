// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Songs whose clip plays through Accompaniments, built through the model's own operations as the window's pages
//! build them: in keys/band mode over the chords another track plays or over the chords the clip writes itself, in
//! any list of Accompaniments over the clip's own chords, and built into the clip ahead of the track's Musician.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{
    ChordQualityWords, PatternRowWords, SetSectionWords,
};
use llamatron_model::objects::clip::{ClipSlot, GENERATORS};
use llamatron_model::objects::generators::accompaniment::{AccompanimentMode, MODE, SPREAD, STYLE};
use llamatron_model::objects::generators::constants::generators::{
    ACCOMPANIMENT, ACCOMPANIMENTS, MUSICIAN,
};
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM, ENABLED};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::{self, NewTrack, Song};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;

use crate::{test_names, track_id};

/// The track that plays the chords, and the track whose clip plays through the Accompaniment.
pub const CHORDS_TRACK: &str = test_names::GUIDE;
pub const PLAYER_TRACK: &str = test_names::KEYS;

/// The id of the chords track, which a generator's Chords from names before the song is made: the song's first track,
/// it takes the lowest id.
pub fn chords_track() -> TrackId {
    TrackId::first_free(std::iter::empty())
}
/// The degrees of the two bars' chords, I and IV, and the notes of each chord.
const CHORD_DEGREES: [i64; 2] = [1, 4];
const TRIAD_NOTES: i64 = 3;
/// The place of the scenario's one scene.
const FIRST_SCENE: usize = 0;

/// What the player's clip writes: one note held for both bars under another track's chords, or the chords
/// themselves.
#[derive(Clone, Copy, Debug)]
pub enum ClipContent {
    /// The key's root held for two bars, the Accompaniment's Chords from naming the chords track.
    HeldRootUnderChordsTrack,
    /// A triad on I for a bar and then on IV, the Accompaniment reading them as its chords.
    OwnChords,
    /// Two bars with no note, the Accompaniment's Chords from naming the chords track (3545 A).
    NothingUnderChordsTrack,
}

impl ClipContent {
    /// Whether the Accompaniment follows the chords track's chords, its Chords from naming it.
    pub fn follows_chords_track(self) -> bool {
        !matches!(self, ClipContent::OwnChords)
    }
}

/// An Accompaniment the player's clip lists: the name the set holds it by, and its settings.
pub struct AccompanimentStep {
    pub name: &'static str,
    pub settings: GeneratorSettings,
}

/// An Accompaniment in keys/band mode with a style.
pub fn keys_band(style: &str) -> GeneratorSettings {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    accompaniment.set(&MODE, Some(AccompanimentMode::KeysBand)).expect("keys/band mode");
    accompaniment.store(STYLE.id(), &PlainValue::Text(style.to_string())).expect("a style");
    accompaniment
}

/// An Accompaniment in strum mode whose strum takes a number of milliseconds from its first string to its last.
pub fn strum(spread: i64) -> GeneratorSettings {
    let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    accompaniment.set(&MODE, Some(AccompanimentMode::Strum)).expect("strum mode");
    accompaniment.set(&SPREAD, Some(spread)).expect("a spread");
    accompaniment
}

/// A song in C major whose player's clip, written in an octave, plays through an Accompaniment in keys/band mode
/// with a style; a chords track plays a bar of C and then a bar of F.
pub fn keys_band_over_c_then_f(style: &str, written: ClipContent, octave: i64) -> Setlist {
    let mut accompaniment = keys_band(style);
    if written.follows_chords_track() {
        accompaniment.set(&CHORDS_FROM, Some(chords_track())).expect("the chords track");
    }
    let step = AccompanimentStep { name: PLAYER_TRACK, settings: accompaniment };
    accompanied_c_then_f(vec![step], written, octave)
}

/// A song in C major whose player's track has an Accompaniment built into it, switched on, as the track's page sets
/// one; its clip, written in an octave, plays through it, and a chords track plays a bar of C and then a bar of F.
pub fn built_into_the_track_over_c_then_f(
    mut accompaniment: GeneratorSettings,
    written: ClipContent,
    octave: i64,
) -> Setlist {
    accompaniment.set(&ENABLED, Some(true)).expect("switched on");
    let mut set = accompanied_c_then_f(Vec::new(), written, octave);
    let song = the_song(&mut set);
    let player = track_id(song, PLAYER_TRACK);
    let track = song.track_mut(player).expect("the player's track");
    track.set_built_in(ACCOMPANIMENT, Some(&accompaniment)).expect("the track's Accompaniment");
    set
}

/// A song in C major whose player's clip, written in an octave, plays through Accompaniments in order;
/// a chords track plays a bar of C and then a bar of F.
pub fn accompanied_c_then_f(
    steps: Vec<AccompanimentStep>,
    written: ClipContent,
    octave: i64,
) -> Setlist {
    let mut set = song_of_two_tracks(written, octave);
    let mut names = Vec::new();
    for step in steps {
        set.add_item(ACCOMPANIMENTS, step.name, Item::Generator(step.settings))
            .expect("the Accompaniment");
        names.push(step.name.to_string());
    }
    let song = the_song(&mut set);
    song.add_scene(FIRST_SCENE, test_names::ONE);
    let (chords, player) = (track_id(song, CHORDS_TRACK), track_id(song, PLAYER_TRACK));
    song.replace_or_add_clip(FIRST_SCENE, chords, played_once(CHORDS_TRACK));
    let mut played = played_once(PLAYER_TRACK);
    played.set(&GENERATORS, Some(names)).expect("the player's Accompaniments");
    song.replace_or_add_clip(FIRST_SCENE, player, played);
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
    let mut set = song_of_two_tracks(ClipContent::OwnChords, octave);
    let song = the_song(&mut set);
    let player = track_id(song, PLAYER_TRACK);
    song.track_mut(player)
        .expect("the player's track")
        .set_built_in(MUSICIAN, Some(&switched_on(musician)))
        .expect("the player's Musician");
    song.add_scene(FIRST_SCENE, test_names::ONE);
    let mut played = played_once(PLAYER_TRACK);
    played
        .set_built_in(ACCOMPANIMENT, Some(&switched_on(accompaniment)))
        .expect("the clip's Accompaniment");
    song.replace_or_add_clip(FIRST_SCENE, player, played);
    set.check_references().expect("the song reads");
    set
}

/// A song in C major with a chords track playing a bar of C and then a bar of F, and the player's track and its
/// pattern as the clip writes it, in an octave.
fn song_of_two_tracks(written: ClipContent, octave: i64) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let scale = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
    set.add_item(SetSectionWords::SCALES, test_names::C_MAJOR, Item::Scale(scale))
        .expect("the scale");
    let song = the_song(&mut set);
    song.set(&song::SCALE, Some(test_names::C_MAJOR.to_string())).expect("the scale just added");
    for track in [CHORDS_TRACK, PLAYER_TRACK] {
        let new_track = NewTrack { name: track, place: None, kind: TrackType::Normal };
        song.add_track(&new_track, Instrument::general_midi(None).expect("the drum kit"));
    }
    let chords = Item::Pattern(chords_pattern(octave));
    set.add_item(SetSectionWords::PATTERNS, CHORDS_TRACK, chords).expect("the chords");
    let part = match written {
        ClipContent::HeldRootUnderChordsTrack => held_root(octave),
        ClipContent::OwnChords => chords_pattern(octave),
        ClipContent::NothingUnderChordsTrack => nothing(),
    };
    set.add_item(SetSectionWords::PATTERNS, PLAYER_TRACK, Item::Pattern(part)).expect("the part");
    set
}

/// The scenario's song.
fn the_song(set: &mut Setlist) -> &mut Song {
    set.song_mut(spec::SONG).expect("the scenario's song")
}

/// A clip playing a pattern once.
fn played_once(pattern: &str) -> ClipSlot {
    let mut clip = ClipSlot::playing(pattern).expect("a clip plays a pattern");
    clip.set_repeat(Some(1)).expect("played once");
    clip
}

/// A built-in generator's settings switched on, as a track or a clip holds them.
fn switched_on(settings: &GeneratorSettings) -> GeneratorSettings {
    let mut on = settings.clone();
    on.set(&ENABLED, Some(true)).expect("switched on");
    on
}

/// A triad on each of the chord degrees in an octave, a bar each.
fn chords_pattern(octave: i64) -> Pattern {
    let bar = Rational::whole(1);
    let steps = CHORD_DEGREES.len() as i64;
    let mut pattern = Pattern::blank(steps, None, TrackType::Normal, bar).expect("a pattern");
    for (step, degree) in CHORD_DEGREES.iter().enumerate() {
        pattern
            .set_value(PatternRowWords::DEGREE, step, Some(Data::whole(*degree)))
            .expect("the degree");
        pattern
            .set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(octave)))
            .expect("the octave");
        pattern
            .set_value(PatternRowWords::CHORD, step, Some(Data::whole(TRIAD_NOTES)))
            .expect("the chord");
    }
    pattern
}

/// The key's root in an octave, held for two bars.
/// Two bars with no note.
fn nothing() -> Pattern {
    let steps = CHORD_DEGREES.len() as i64;
    Pattern::blank(steps, None, TrackType::Normal, Rational::whole(1)).expect("a pattern")
}

fn held_root(octave: i64) -> Pattern {
    let bar = Rational::whole(1);
    let steps = CHORD_DEGREES.len() as i64;
    let mut pattern = Pattern::blank(steps, None, TrackType::Normal, bar).expect("a pattern");
    let (first, second) = (0, 1);
    pattern.set_value(PatternRowWords::DEGREE, first, Some(Data::whole(1))).expect("the degree");
    pattern
        .set_value(PatternRowWords::OCTAVE, first, Some(Data::whole(octave)))
        .expect("the octave");
    pattern.set_value(PatternRowWords::TIE, second, Some(Data::Bool(true))).expect("the tie");
    pattern
}
