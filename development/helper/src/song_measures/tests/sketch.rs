// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads small songs written by hand as text, for the tests of the measures; sketched_songs.txt says how one is
//! written.

use std::fmt::Debug;
use std::str::{FromStr, SplitWhitespace};

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::objects::song::constants::genres::ROCK;
use llamatron_music_theory::numeral::{KeyScale, I};
use llamatron_music_theory::tune::{midi_of, TuneNote};
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::song_type::SongType;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

use super::constants::{
    CHORDS, HOOK, LATE, LEVEL, LIMITED, LOUD, OVER, PLAYER, ROLES, SOUND, STATES, STYLE,
};
use crate::song_measures::heard::{
    ClipSound, DeclaredStates, HeardClip, HeardSection, HeardSong, SongNote, SongPlan, StyleSongs,
    TrackRole,
};
use crate::sound_levels::levels::{BandLevels, SceneLevels};
use crate::sound_levels::limiter_use::LimiterUse;

/// How loud a section or a track is: over the whole of it, over its first two bars and over its last two.
fn levels(words: &mut SplitWhitespace<'_>) -> SceneLevels {
    SceneLevels {
        whole: next(words),
        opening: next(words),
        closing: next(words),
    }
}

/// What parts the songs of a sketch, a song's sections, and a section from what its tracks play.
const BETWEEN_SONGS: &str = ";;";
const BETWEEN_SECTIONS: &str = "//";
const BEFORE_TRACK: char = '|';
/// The signs inside a note.
const BEFORE_LENGTH: char = '+';
const BEFORE_COUNT: char = 'x';
const BEFORE_PITCH: char = '=';
const BEFORE_VELOCITY: char = '@';
/// What a sketch leaves unsaid: how loud a note is, a song's key, its tempo and a section's level.
const PLAIN_VELOCITY: i64 = 100;
const PLAIN_KEY: &str = "C major";
const PLAIN_TEMPO: f64 = 120.0;
const PLAIN_LEVEL: i64 = 5;

/// A note of a sketch: its start and length in ticks, its pitch or its step of the scale, and how loud it is.
struct SketchedNote {
    start: usize,
    length: usize,
    pitch: i64,
    velocity: i64,
}

/// The value a table gives a word.
fn named_in<T: Copy>(table: &[(&str, T)], word: &str) -> T {
    let entry = table.iter().find(|(each, _)| *each == word);
    entry
        .map(|(_, value)| *value)
        .unwrap_or_else(|| panic!("a sketch says {word}"))
}

fn value<T: FromStr<Err: Debug>>(word: &str) -> T {
    word.parse()
        .unwrap_or_else(|error| panic!("a sketch says {word}: {error:?}"))
}

/// The next word of a sketch as a value.
fn next<T: FromStr<Err: Debug>>(words: &mut SplitWhitespace<'_>) -> T {
    value(words.next().unwrap_or_default())
}

/// A word parted at a sign, the second part where the sign is there.
fn parted(word: &str, sign: char) -> (&str, Option<&str>) {
    word.split_once(sign)
        .map_or((word, None), |(before, after)| (before, Some(after)))
}

/// The notes a word says: one, or some in a row.
fn notes_in(word: &str) -> Vec<SketchedNote> {
    let (times, sounds) = parted(word, BEFORE_PITCH);
    let (start, lengths) = parted(times, BEFORE_LENGTH);
    let (length, count) = parted(lengths.unwrap_or_default(), BEFORE_COUNT);
    let (pitch, velocity) = parted(sounds.unwrap_or_default(), BEFORE_VELOCITY);
    let (start, length): (usize, usize) = (value(start), value(length));
    let note = |place| SketchedNote {
        start: start + place * length,
        length,
        pitch: value(pitch),
        velocity: velocity.map_or(PLAIN_VELOCITY, value),
    };
    (0..count.map_or(1, value)).map(note).collect()
}

fn tune_note(note: &SketchedNote) -> TuneNote {
    TuneNote {
        start: note.start,
        length: note.length,
        step: note.pitch,
    }
}

/// Adds to a section what one of its tracks plays, the tune's steps as pitches of the section's scale.
fn add_track(section: &mut HeardSection, text: &str) {
    let mut words = text.split_whitespace();
    let track: String = next(&mut words);
    let role = named_in(ROLES, &track);
    let (mut sound, mut lean, mut notes) = (None, Rational::whole(0), Vec::new());
    let mut played = None;
    while let Some(word) = words.next() {
        match word {
            SOUND => sound = Some(next(&mut words)),
            LOUD => {
                let levels = levels(&mut words);
                played = Some(ClipSound {
                    sound: track.clone(),
                    levels,
                    hits: Vec::new(),
                });
            }
            LATE => lean = Rational::parse(&next::<String>(&mut words)).expect("a share of a bar"),
            word => notes.extend(notes_in(word)),
        }
    }
    let (home, scale) = (section.home, section.scale);
    let at = |tick: usize| Rational::new(tick as i128, TICKS_IN_A_BAR as i128) + lean;
    let heard = notes.iter().map(|note| SongNote {
        start: at(note.start),
        end: at(note.start + note.length),
        lean,
        pitch: match role {
            TrackRole::Tune => midi_of(note.pitch, home, scale),
            _ => note.pitch,
        },
        velocity: note.velocity,
    });
    section.clips.push(HeardClip {
        track,
        role,
        sound,
        notes: heard.collect(),
        played,
    });
    if role == TrackRole::Tune {
        section.tune = notes.iter().map(tune_note).collect();
    }
}

/// A section, on the home chord where its sketch names no other.
fn sketched_section(text: &str) -> HeardSection {
    let mut parts = text.split(BEFORE_TRACK);
    let mut words = parts.next().unwrap_or_default().split_whitespace();
    let kind: String = next(&mut words);
    let part = SectionKind::ALL.iter().find(|part| part.word() == kind);
    let bars = next(&mut words);
    let (mut energy, mut chords, mut band) = (PLAIN_LEVEL, Vec::new(), None);
    while let Some(word) = words.next() {
        match word {
            LEVEL => energy = next(&mut words),
            LOUD => band = Some(levels(&mut words)),
            OVER => {}
            chord => chords.push(named_in(CHORDS, chord)),
        }
    }
    if chords.is_empty() {
        chords.push(I);
    }
    let mut section = HeardSection {
        part: *part.unwrap_or_else(|| panic!("no section is called {kind}")),
        bars,
        energy,
        chords: chords.into_iter().cycle().take(bars).collect(),
        home: 0,
        scale: KeyScale::Major.shape(),
        tune: Vec::new(),
        clips: Vec::new(),
        levels: band.map(|heard| BandLevels {
            heard,
            unguarded: heard,
            at_one_velocity: heard,
        }),
        states: Vec::new(),
    };
    parts.for_each(|text| add_track(&mut section, text));
    section
}

/// The state the player is in at an Energy: the last it enters at it or under it.
fn states_at(enters: Option<&[i64]>, energy: i64) -> Vec<(String, usize)> {
    let state = enters.and_then(|enters| enters.iter().rposition(|level| energy >= *level));
    state
        .map(|place| (PLAYER.to_string(), place))
        .into_iter()
        .collect()
}

/// A song a text sketches, from seed 1, and the levels its player enters its states at, where it says them.
fn sketched_song(text: &str) -> (HeardSong, Option<Vec<i64>>) {
    let (mut hook, mut states, mut sections) = (Vec::new(), None, Vec::new());
    let mut limiter = None;
    for part in text.split(BETWEEN_SECTIONS) {
        let mut words = part.split_whitespace();
        match words.next() {
            Some(HOOK) => {
                hook = words
                    .flat_map(notes_in)
                    .map(|note| tune_note(&note))
                    .collect();
            }
            Some(STATES) => states = Some(words.map(value).collect()),
            Some(LIMITED) => {
                let (share, most) = (next(&mut words), next(&mut words));
                limiter = Some(LimiterUse { share, most });
            }
            _ => sections.push(sketched_section(part)),
        }
    }
    for section in &mut sections {
        section.states = states_at(states.as_deref(), section.energy);
    }
    let song = HeardSong {
        seed: 1,
        tempo: PLAIN_TEMPO,
        plan: SongPlan {
            key: PLAIN_KEY.to_string(),
            raised_key: None,
            song_type: SongType::VerseAndRefrain,
        },
        hook,
        sections,
        low_end: None,
        limiter,
    };
    (song, states)
}

/// The songs a text sketches, of a rock style.
pub(super) fn sketched_songs(text: &str) -> StyleSongs {
    let sketched = text.split(BETWEEN_SONGS).map(sketched_song);
    let (songs, states): (Vec<_>, Vec<_>) = sketched.unzip();
    let declared = states.into_iter().flatten().map(|enters| DeclaredStates {
        player: PLAYER.to_string(),
        enters,
        resting: Vec::new(),
    });
    StyleSongs {
        genre: ROCK,
        name: STYLE,
        states: declared.collect(),
        songs,
    }
}
