// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The signs that a program made a song: the faults a program can find in its own song, and one sign of each family of
//! styles.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::song::constants::genres::{BLUES, FUNK_GENRE, POP, ROCK};
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::chart::SectionKind;

use super::growth::ends_fuller;
use super::harmony::has_an_unresolved_note;
use super::heard::{
    one_if, share_where, BarNotes, HeardClip, HeardSection, TrackRole, BEATS_A_BAR, BEAT_TICKS,
    OCTAVE, STRONG_BARS,
};
use super::hook::is_hook;
use super::measure::NumberFormat::InAHundred;
use super::measure::{Goal, Measure, MeasureGroup};

/// Notes sounding at once that crowd one octave.
const CROWDED_NOTES: usize = 6;
/// The half steps of an octave and a fifth, the widest a singer is asked to go.
const WIDEST_SUNG: i64 = OCTAVE + 7;
/// The share of the bars of a part that is complete alone, with a note on every beat.
const COMPLETE_ALONE: f64 = 0.9;
/// The strikes a bar of a busy beat.
const BUSY_BEAT: usize = 16;
/// The share of the bass's notes on the root that makes it a bass on the roots.
const ON_THE_ROOTS: f64 = 0.9;

pub(super) static SIGNS: MeasureGroup = MeasureGroup {
    heading: "Signs that a program made it",
    measures: &[
        Measure::of_each_song(
            "A long note that never resolves",
            "The songs with a long note of the tune, off its chord on beat 1 or 3, that does not step to a note of the \
chord.",
            (InAHundred, Goal::Unset),
            |song| Some(one_if(song.sections.iter().any(has_an_unresolved_note))),
        ),
        Measure::of_each_song(
            "A section that never arrives",
            "The songs with a section of four bars or more, no pre-chorus and no bridge, that has the home chord on none \
of the first and third bars of its fours.",
            (InAHundred, Goal::Unset),
            |song| Some(one_if(song.sections.iter().any(never_arrives))),
        ),
        Measure::of_each_song(
            "Voices crowd one octave",
            "The songs with a place where six notes or more of the players sound inside one octave.",
            (InAHundred, Goal::Unset),
            |song| Some(one_if(song.sections.iter().any(is_crowded))),
        ),
        Measure::of_each_song(
            "Nothing changes across sections",
            "The songs with a section whose players and drums play the section before again, bar for bar.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| {
                let same = song.sections.windows(PAIR).any(|pair| plays_the_same(&pair[0], &pair[1]));
                Some(one_if(same))
            },
        ),
        Measure::of_each_song(
            "A hook never repeated",
            "The songs whose hook is stated once or not at all.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| {
                let lines = song.sections.iter().flat_map(HeardSection::lines);
                let stated = lines.filter(|line| is_hook(line, &song.hook)).count();
                (!song.hook.is_empty()).then(|| one_if(stated <= 1))
            },
        ),
        Measure::of_each_song(
            "A tune too wide to sing",
            "The songs whose tune spans more than an octave and a fifth.",
            (InAHundred, Goal::Unset),
            |song| {
                let pitches: Vec<i64> =
                    song.sections.iter().flat_map(HeardSection::tune_pitches).collect();
                let widest = pitches.iter().max()? - pitches.iter().min()?;
                Some(one_if(widest > WIDEST_SUNG))
            },
        ),
        Measure::of_each_song(
            "A last chorus no bigger than the first",
            "The songs whose last main section has under 1.1 times the first's notes a bar.",
            (InAHundred, Goal::Unset),
            |song| ends_fuller(song).map(|is_so| one_if(!is_so)),
        ),
        Measure::of_each_song(
            "Rock: no player enters or stops inside a section",
            "The songs in which every player that enters or stops does so on a section's first bar.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| Some(one_if(!song.sections.iter().any(has_an_entry_inside))),
        )
        .of_genre(ROCK),
        Measure::of_each_song(
            "Pop: a busy beat and a bass on the roots",
            "The songs whose first main section has 16 drum strokes a bar or more and a bass on the roots.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| song.main_sections().first().map(|section| one_if(is_busy_on_the_roots(section))),
        )
        .of_genre(POP),
        Measure::of_each_song(
            "Soul and funk: every part complete alone",
            "The songs in whose first main section every chord player and the bass strike on every beat of almost every \
bar, so that none needs the others.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| song.main_sections().first().map(|section| one_if(is_complete_alone(section))),
        )
        .of_genre(FUNK_GENRE),
        Measure::of_each_song(
            "Blues: a lead through every bar",
            "The songs whose first chorus of twelve bars has a lead or a tune sounding in every bar, with no room for \
an answer.",
            (InAHundred, Goal::AtMost(0.0)),
            |song| song.main_sections().first().map(|section| one_if(sings_through(section))),
        )
        .of_genre(BLUES),
    ],
};

/// The fewest bars in which a section is asked to arrive at home.
const FULL_LENGTH: usize = 4;

fn never_arrives(section: &HeardSection) -> bool {
    let mut strong = section.chords.iter().step_by(STRONG_BARS);
    let leads_away = matches!(section.part, SectionKind::PreChorus | SectionKind::Bridge);
    section.bars >= FULL_LENGTH && !leads_away && !strong.any(|chord| chord.is_home())
}

/// Whether six notes or more of the players, the bass apart, sound inside one octave at some strike.
fn is_crowded(section: &HeardSection) -> bool {
    let notes = section
        .notes_of(|clip| clip.is_player() && clip.role != TrackRole::Player(PlayerRole::Bass));
    let ticks: BTreeSet<usize> = notes.iter().map(|note| note.tick()).collect();
    ticks.into_iter().any(|tick| {
        let sounding = notes
            .iter()
            .filter(|note| (note.tick()..note.end_tick()).contains(&tick));
        let mut pitches: Vec<i64> = sounding.map(|note| note.pitch).collect();
        pitches.sort_unstable();
        pitches
            .windows(CROWDED_NOTES)
            .any(|crowd| crowd[CROWDED_NOTES - 1] - crowd[0] < OCTAVE)
    })
}

/// What the band plays in a section, bar by bar and track by track.
fn whole_part(section: &HeardSection) -> BTreeMap<&str, Vec<BarNotes>> {
    let band = section
        .clips
        .iter()
        .filter(|clip| clip.is_of_the_band() && !clip.notes.is_empty());
    band.map(|clip| {
        (
            clip.track.as_str(),
            (0..section.bars).map(|bar| clip.bar_notes(bar)).collect(),
        )
    })
    .collect()
}

fn plays_the_same(one: &HeardSection, two: &HeardSection) -> bool {
    one.part != two.part && one.bars == two.bars && whole_part(one) == whole_part(two)
}

fn has_an_entry_inside(section: &HeardSection) -> bool {
    let players = section.clips.iter().filter(|clip| clip.is_player());
    players
        .filter_map(|clip| clip.notes.first())
        .any(|note| note.bar() > 0)
}

fn is_busy_on_the_roots(section: &HeardSection) -> bool {
    let strokes = section.notes_of(HeardClip::is_drum).len();
    let bass = section.played_by(TrackRole::Player(PlayerRole::Bass));
    let roots = share_where(bass, |note| {
        section
            .chord_at(note.tick())
            .is_some_and(|chord| section.is_root(note.pitch, chord))
    });
    strokes >= BUSY_BEAT * section.bars && roots.is_some_and(|share| share >= ON_THE_ROOTS)
}

/// Whether a clip strikes on every beat of almost every bar of a section.
fn strikes_every_beat(clip: &HeardClip, bars: usize) -> bool {
    let beats: BTreeSet<usize> = clip
        .notes
        .iter()
        .filter(|note| note.tick() % BEAT_TICKS == 0)
        .map(|note| note.tick())
        .collect();
    beats.len() as f64 >= (bars * BEATS_A_BAR) as f64 * COMPLETE_ALONE
}

fn is_complete_alone(section: &HeardSection) -> bool {
    let players: Vec<&HeardClip> = section
        .clips
        .iter()
        .filter(|clip| clip.is_chord_player() || clip.role == TrackRole::Player(PlayerRole::Bass))
        .filter(|clip| !clip.notes.is_empty())
        .collect();
    !players.is_empty()
        && players
            .iter()
            .all(|clip| strikes_every_beat(clip, section.bars))
}

fn sings_through(section: &HeardSection) -> bool {
    let voices = section.notes_of(|clip| {
        matches!(
            clip.role,
            TrackRole::Tune | TrackRole::Player(PlayerRole::LeadFills)
        )
    });
    let bars: BTreeSet<usize> = voices.iter().map(|note| note.bar()).collect();
    bars.len() == section.bars
}
