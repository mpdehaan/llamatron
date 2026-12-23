// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of the band's players: whether each stays in its instrument's range, leaves room for the tune, and
//! differs from the others in what it strikes.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::sound_ranges::is_in_range;
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

use super::heard::{
    mean, share_of, share_where, HeardClip, HeardSection, HeardSong, SongNote, StyleSongs,
    TrackRole, BEAT_TICKS, OCTAVE,
};
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};
use super::phrases::breathes_in_two_sizes;

/// The most the lowest note of a chord moves between two chords: a fifth.
const FIFTH: i64 = 7;
/// How near the tune a band note is in its way, in half steps.
const NEAR_THE_TUNE: i64 = 2;
/// The half steps that clash with a long note: a half step, and a ninth of either size.
const CLASHES: [i64; 3] = [1, OCTAVE + 1, OCTAVE + 2];
/// A busy part has more strikes a bar than this, and a busy tune more notes a bar.
const BUSY_STRIKES: f64 = 4.0;
/// The lowest note under which two notes a third apart or closer sound muddy: B flat 1, MIDI 46.
const LOWEST_CLOSE_NOTE: i64 = 46;
const THIRD: i64 = 4;
/// The General MIDI sounds of voices and of breathy pads no band player is given.
const VOICE_SOUNDS: [i64; 5] = [53, 54, 55, 86, 92];
/// How much louder than the chord players the tune is, and the spread of loudness inside a line of it.
const TUNE_LOUDER_BY: f64 = 10.0;
const LINE_SPREAD: i64 = 8;
/// How many players make a band for the question of whether all strike together.
const FEWEST_TOGETHER: usize = 3;

pub(super) static BAND: MeasureGroup = MeasureGroup {
    heading: "The band and the tune",
    measures: &[
        Measure::of_each_song(
            "Bass notes under its range",
            "The bass's notes under E1, the lowest open string of a bass guitar, or under its instrument's lowest.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| notes_out_of_range(song, |clip| clip.role == TrackRole::Player(PlayerRole::Bass)),
        ),
        Measure::of_each_song(
            "Notes out of an instrument's range",
            "The notes of the players and the tune that their instrument cannot play.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| notes_out_of_range(song, |clip| clip.is_player() || clip.role == TrackRole::Tune),
        ),
        Measure::of_each_song(
            "Chords that move a fifth at most",
            "The changes of chord in which the lowest note of a chord player's part moves a fifth or less.",
            (InAHundred, Goal::AtLeast(0.95)),
            chords_that_move_little,
        ),
        Measure::of_each_song(
            "Tune notes with a band note near or above",
            "The tune's notes that start while a chord player or the lead sounds two half steps under them or higher.",
            (InAHundred, Goal::AtMost(0.15)),
            tune_notes_covered,
        ),
        Measure::of_each_song(
            "Long tune notes that clash",
            "The tune's notes of a beat or longer that a player sounds a half step or a ninth from.",
            (InAHundred, Goal::Unset),
            |song| long_tune_notes_where(song, |tune, band| CLASHES.contains(&(tune.pitch - band.pitch).abs())),
        ),
        Measure::of_each_song(
            "Long tune notes struck again under them",
            "The tune's notes of a beat or longer whose own pitch a player strikes while they sound.",
            (InAHundred, Goal::Unset),
            |song| long_tune_notes_where(song, |tune, band| tune.pitch == band.pitch && band.start > tune.start),
        ),
        Measure::of_each_song(
            "Busy part in the tune's octave",
            "The sections with a busy tune in which a chord player strikes more than four times a bar inside the \
octave the tune is in.",
            (InAHundred, Goal::Unset),
            busy_parts_in_the_tune_octave,
        ),
        Measure::of_each_song(
            "Tune louder than the chords by",
            "The tune's mean loudness less the chord players', of 127.",
            (Amount, Goal::AtLeast(TUNE_LOUDER_BY)),
            tune_louder_by,
        ),
        Measure::of_all_songs(
            "Players on voice sounds",
            "The players on General MIDI sounds 53, 54, 55, 86 and 92, the voices and the breathy pads.",
            (Amount, Goal::AtMost(0.0)),
            players_on_voice_sounds,
        ),
        Measure::of_each_song(
            "Close notes low down",
            "The chords in which two notes a third apart or closer sound under B flat 1.",
            (InAHundred, Goal::AtMost(0.0)),
            close_notes_low,
        ),
        Measure::of_each_song(
            "Everyone strikes together",
            "The places a player strikes at which every player that sounds strikes.",
            (InAHundred, Goal::Unset),
            strikes_all_together,
        ),
        Measure::of_each_song(
            "Chord players' strikes a bar",
            "How many places in a bar a chord player strikes at, the chord players of a section taken together.",
            (Amount, Goal::Unset),
            |song| {
                let sections = song.sections.iter().map(|section| (section, HeardClip::is_chord_player));
                mean(sections.filter_map(|(section, picks)| strikes_a_bar(section, picks)))
            },
        ),
        Measure::of_each_song(
            "Bass notes not the root",
            "The bass's notes that are not the root of the chord they start over.",
            (InAHundred, Goal::Unset),
            bass_off_the_root,
        ),
        Measure::of_each_song(
            "Lines of the tune that rise and fall in loudness",
            "The tune's two-bar lines whose loudest note is 8 or more over their softest.",
            (InAHundred, Goal::AtLeast(1.0)),
            lines_of_two_loudnesses,
        ),
        Measure::of_each_song(
            "Sections whose tune breathes in two sizes",
            "The sections whose tune has rests of two sizes or more after its lines.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| {
                let sung: Vec<_> = song.sections.iter().filter(|each| !each.tune.is_empty()).collect();
                share_where(&sung, |section| breathes_in_two_sizes(section))
            },
        ),
        Measure::of_each_song(
            "Answers that repeat note for note",
            "The lead's parts under a returning section that are the ones it played there before.",
            (InAHundred, Goal::Unset),
            answers_that_repeat,
        ),
    ],
};

fn notes_out_of_range(song: &HeardSong, picks: fn(&HeardClip) -> bool) -> Option<f64> {
    let clips = song
        .sections
        .iter()
        .flat_map(|section| &section.clips)
        .filter(|clip| picks(clip));
    let notes: Vec<(i64, i64)> = clips
        .filter_map(|clip| clip.sound.map(|sound| (clip, sound)))
        .flat_map(|(clip, sound)| clip.notes.iter().map(move |note| (sound, note.pitch)))
        .collect();
    share_where(&notes, |(sound, pitch)| !is_in_range(*sound, *pitch))
}

fn chords_that_move_little(song: &HeardSong) -> Option<f64> {
    let mut moves = Vec::new();
    for section in &song.sections {
        for clip in section.clips.iter().filter(|clip| clip.is_chord_player()) {
            let lowest: Vec<Option<i64>> = (0..section.bars)
                .map(|bar| {
                    clip.notes
                        .iter()
                        .filter(|note| note.bar() == bar)
                        .map(|note| note.pitch)
                        .min()
                })
                .collect();
            let changed = section.chords.windows(PAIR).zip(lowest.windows(PAIR));
            let changed = changed.filter(|(chords, _)| chords[0] != chords[1]);
            moves.extend(changed.filter_map(|(_, low)| low[0].zip(low[1])));
        }
    }
    share_where(&moves, |(before, after)| (after - before).abs() <= FIFTH)
}

/// The notes of the players over the bass, the lead among them, in a section.
fn upper_players(section: &HeardSection) -> Vec<&SongNote> {
    section.notes_of(|clip| clip.is_player() && clip.role != TrackRole::Player(PlayerRole::Bass))
}

fn is_sounding_at(note: &SongNote, tick: usize) -> bool {
    (note.tick()..note.end_tick()).contains(&tick)
}

fn tune_notes_covered(song: &HeardSong) -> Option<f64> {
    let mut covered = Vec::new();
    for section in &song.sections {
        let band = upper_players(section);
        covered.extend(section.played_by(TrackRole::Tune).iter().map(|tune| {
            let is_over = |note: &&&SongNote| note.pitch >= tune.pitch - NEAR_THE_TUNE;
            band.iter()
                .filter(is_over)
                .any(|note| is_sounding_at(note, tune.tick()))
        }));
    }
    share_where(&covered, |is_covered| *is_covered)
}

/// The share of the tune's notes of a beat or longer against which some player's note, sounding with it, is so.
fn long_tune_notes_where(song: &HeardSong, is_so: fn(&SongNote, &SongNote) -> bool) -> Option<f64> {
    let mut long = Vec::new();
    for section in &song.sections {
        let band = upper_players(section);
        let tune = section.played_by(TrackRole::Tune);
        let is_long = |note: &&SongNote| note.end_tick() - note.tick() >= BEAT_TICKS;
        long.extend(tune.iter().filter(is_long).map(|tune| {
            let together =
                |note: &&&SongNote| note.tick() < tune.end_tick() && tune.tick() < note.end_tick();
            band.iter().filter(together).any(|note| is_so(tune, note))
        }));
    }
    share_where(&long, |is_troubled| *is_troubled)
}

/// How many places a bar the clips a question picks strike at.
fn strikes_a_bar(section: &HeardSection, picks: fn(&HeardClip) -> bool) -> Option<f64> {
    let places: BTreeSet<usize> = section
        .notes_of(picks)
        .iter()
        .map(|note| note.tick())
        .collect();
    share_of(places.len(), section.bars).filter(|strikes| *strikes > 0.0)
}

fn busy_parts_in_the_tune_octave(song: &HeardSong) -> Option<f64> {
    let is_busy = |section: &&HeardSection| {
        share_of(section.tune.len(), section.bars).is_some_and(|pace| pace > BUSY_STRIKES)
    };
    let busy: Vec<&HeardSection> = song.sections.iter().filter(is_busy).collect();
    share_where(&busy, |section| {
        let lowest = section.tune_pitches().into_iter().min().unwrap_or(0);
        section
            .clips
            .iter()
            .filter(|clip| clip.is_chord_player())
            .any(|clip| {
                let near: BTreeSet<usize> = clip
                    .notes
                    .iter()
                    .filter(|note| (lowest..=lowest + OCTAVE).contains(&note.pitch))
                    .map(SongNote::tick)
                    .collect();
                share_of(near.len(), section.bars).is_some_and(|pace| pace > BUSY_STRIKES)
            })
    })
}

fn tune_louder_by(song: &HeardSong) -> Option<f64> {
    let loudness = |picks: fn(&HeardClip) -> bool| {
        let notes = song
            .sections
            .iter()
            .flat_map(|section| section.notes_of(picks));
        mean(notes.map(|note| note.velocity as f64))
    };
    Some(loudness(|clip| clip.role == TrackRole::Tune)? - loudness(HeardClip::is_chord_player)?)
}

fn players_on_voice_sounds(style: &StyleSongs) -> Option<f64> {
    let sections = style.songs.iter().flat_map(|song| &song.sections);
    let players = sections
        .flat_map(|section| &section.clips)
        .filter(|clip| clip.is_player());
    let voiced: BTreeSet<&str> = players
        .filter(|clip| {
            clip.sound
                .is_some_and(|sound| VOICE_SOUNDS.contains(&sound))
        })
        .map(|clip| clip.track.as_str())
        .collect();
    Some(voiced.len() as f64)
}

/// Whether two notes of a chord a third apart or closer both sound under the lowest note that suits them.
fn is_muddy(struck: &[&SongNote]) -> bool {
    let mut low: Vec<i64> = struck
        .iter()
        .map(|note| note.pitch)
        .filter(|pitch| *pitch < LOWEST_CLOSE_NOTE)
        .collect();
    low.sort_unstable();
    low.dedup();
    low.windows(PAIR).any(|pair| pair[1] - pair[0] <= THIRD)
}

fn close_notes_low(song: &HeardSong) -> Option<f64> {
    let clips = song.sections.iter().flat_map(|section| &section.clips);
    let strikes = clips
        .filter(|clip| clip.is_player())
        .flat_map(HeardClip::strikes);
    let chords: Vec<_> = strikes.filter(|(_, struck)| struck.len() > 1).collect();
    share_where(&chords, |(_, struck)| is_muddy(struck))
}

/// The share of the places a section's players strike at where all of them strike.
fn all_together(section: &HeardSection) -> Option<f64> {
    let players: Vec<BTreeSet<usize>> = section
        .clips
        .iter()
        .filter(|clip| clip.is_player() && !clip.notes.is_empty())
        .map(|clip| clip.notes.iter().map(SongNote::tick).collect())
        .collect();
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    for tick in players.iter().flatten() {
        *counts.entry(*tick).or_default() += 1;
    }
    let places: Vec<usize> = counts.into_values().collect();
    share_where(&places, |count| *count == players.len())
        .filter(|_| players.len() >= FEWEST_TOGETHER)
}

fn strikes_all_together(song: &HeardSong) -> Option<f64> {
    mean(song.sections.iter().filter_map(all_together))
}

fn bass_off_the_root(song: &HeardSong) -> Option<f64> {
    let mut roots = Vec::new();
    for section in &song.sections {
        let bass = section.played_by(TrackRole::Player(PlayerRole::Bass));
        roots.extend(bass.iter().filter_map(|note| {
            let chord = section.chord_at(note.bar() * TICKS_IN_A_BAR)?;
            Some(section.is_root(note.pitch, chord))
        }));
    }
    share_where(&roots, |is_root| !is_root)
}

fn lines_of_two_loudnesses(song: &HeardSong) -> Option<f64> {
    let mut spreads = Vec::new();
    for section in &song.sections {
        let mut lines: BTreeMap<usize, (i64, i64)> = BTreeMap::new();
        for note in section.played_by(TrackRole::Tune) {
            let line = lines
                .entry(note.bar() / 2)
                .or_insert((note.velocity, note.velocity));
            *line = (line.0.min(note.velocity), line.1.max(note.velocity));
        }
        spreads.extend(
            lines
                .into_values()
                .map(|(softest, loudest)| loudest - softest),
        );
    }
    share_where(&spreads, |spread| *spread >= LINE_SPREAD)
}

fn answers_that_repeat(song: &HeardSong) -> Option<f64> {
    let mut repeats = Vec::new();
    for part in [SectionKind::Verse, SectionKind::Chorus] {
        let sections = song.sections_of(part);
        let answers: Vec<_> = sections
            .iter()
            .filter_map(|section| section.clip_of(TrackRole::Player(PlayerRole::LeadFills)))
            .filter(|clip| !clip.notes.is_empty())
            .collect();
        repeats.extend(answers.windows(PAIR).map(|pair| {
            let notes = |clip: &HeardClip| -> Vec<(usize, i64)> {
                clip.notes
                    .iter()
                    .map(|note| (note.tick(), note.pitch))
                    .collect()
            };
            notes(pair[0]) == notes(pair[1])
        }));
    }
    share_where(&repeats, |is_same| *is_same)
}
