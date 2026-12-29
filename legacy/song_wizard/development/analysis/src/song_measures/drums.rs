// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of the drummer: how much each bar repeats the one before, what a fill is made of, the very soft snare
//! strokes, the hand that marks the time, and how far the players are ahead of one another.

use std::collections::BTreeSet;

use llamatron_math::constants::units::PAIR;
use llamatron_song_writing::drums::DrumTrack;

use super::heard::{
    mean, one_if, share_of, share_where, BarNotes, HeardClip, HeardSection, HeardSong, SongNote,
    TrackRole, BEAT_TICKS,
};
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};

/// The tracks a drummer marks the time on: the cymbals and the hand percussion.
const TIME_TRACKS: [DrumTrack; 5] = [
    DrumTrack::Hats,
    DrumTrack::Ride,
    DrumTrack::Crash,
    DrumTrack::Tambourine,
    DrumTrack::Cowbell,
];
/// A ghost note is under this share of the section's loudest snare stroke.
const GHOST_LOUDNESS: f64 = 0.6;
/// The most milliseconds one player is ahead of another.
const MOST_MILLISECONDS_AHEAD: f64 = 5.0;
const MILLISECONDS_IN_A_SECOND: f64 = 1000.0;
/// The most one stroke more or less a bar counts as the same.
const SAME_PACE: f64 = 0.5;

pub(super) static DRUMS: MeasureGroup = MeasureGroup {
    heading: "The drums and the time",
    measures: &[
        Measure::of_each_song(
            "Drum bars that repeat the bar before",
            "The bars of a section, after its first, whose drums play exactly the bar before.",
            (InAHundred, Goal::Unset),
            |song| bars_that_repeat(song, drum_bar),
        ),
        Measure::of_each_song(
            "Kick bars that repeat the bar before",
            "The bars of a section, after its first, whose kick plays exactly the bar before.",
            (InAHundred, Goal::Unset),
            |song| bars_that_repeat(song, kick_bar),
        ),
        Measure::of_each_song(
            "Fills: snare strokes",
            "The strokes of a song's fills that are on the snare. In recorded playing four to five in ten are.",
            (InAHundred, Goal::Between(0.4, 0.5)),
            |song| fill_share(song, DrumTrack::Snare),
        ),
        Measure::of_each_song(
            "Fills: tom strokes",
            "The strokes of a song's fills that are on the toms. In recorded playing a quarter to three in ten are.",
            (InAHundred, Goal::Between(0.25, 0.3)),
            |song| fill_share(song, DrumTrack::Toms),
        ),
        Measure::of_each_song(
            "Fills: kick strokes",
            "The strokes of a song's fills that are on the kick. In recorded playing one in ten is, two in punk.",
            (InAHundred, Goal::Between(0.1, 0.2)),
            |song| fill_share(song, DrumTrack::Kick),
        ),
        Measure::of_each_song(
            "Very soft snare strokes",
            "The snare strokes much softer than the section's loudest. In recorded playing six in ten are in blues, \
half in funk, a third in rock, a quarter in punk and pop.",
            (InAHundred, Goal::Unset),
            soft_snare_strokes,
        ),
        Measure::of_each_song(
            "Time hand no busier when loud",
            "The songs whose drummer's hand that marks the time strikes no more often in the loudest section than in \
the quietest that has it.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| time_hand_stays(song).map(one_if),
        ),
        Measure::of_each_song(
            "Players ahead of one another, in ms",
            "The milliseconds between the player most ahead of the beat and the one most behind, by their notes on the \
beat.",
            (Amount, Goal::AtMost(MOST_MILLISECONDS_AHEAD)),
            milliseconds_apart,
        ),
    ],
};

/// What the drums play in a bar: each stroke's track and place.
type DrumBarStrokes = BTreeSet<(String, usize)>;

fn strokes_in(section: &HeardSection, bar: usize, picks: fn(DrumTrack) -> bool) -> DrumBarStrokes {
    let mut strokes = DrumBarStrokes::new();
    for clip in &section.clips {
        if matches!(clip.role, TrackRole::Drum(drum) if picks(drum)) {
            let struck = clip.notes.iter().filter(|note| note.bar() == bar);
            strokes.extend(struck.map(|note| (clip.track.clone(), note.place())));
        }
    }
    strokes
}

/// What every drum plays in a bar.
pub(super) fn drum_bar(section: &HeardSection, bar: usize) -> DrumBarStrokes {
    strokes_in(section, bar, |_| true)
}

fn kick_bar(section: &HeardSection, bar: usize) -> DrumBarStrokes {
    strokes_in(section, bar, |drum| drum == DrumTrack::Kick)
}

fn bars_that_repeat(
    song: &HeardSong,
    bar_of: fn(&HeardSection, usize) -> DrumBarStrokes,
) -> Option<f64> {
    let mut pairs = Vec::new();
    for section in &song.sections {
        let bars: Vec<_> = (0..section.bars).map(|bar| bar_of(section, bar)).collect();
        pairs.extend(
            bars.windows(PAIR)
                .map(|pair| !pair[1].is_empty() && pair[0] == pair[1]),
        );
    }
    share_where(&pairs, |is_same| *is_same)
}

/// The strokes of a section's fill: those of its last bar from the first that the bar before does not have.
fn fill_strokes(section: &HeardSection) -> DrumBarStrokes {
    let Some(last) = section.bars.checked_sub(1).filter(|last| *last > 0) else {
        return DrumBarStrokes::new();
    };
    let (usual, last) = (drum_bar(section, last - 1), drum_bar(section, last));
    let start = last.difference(&usual).map(|(_, place)| *place).min();
    last.into_iter()
        .filter(|(_, place)| start.is_some_and(|start| *place >= start))
        .collect()
}

fn fill_share(song: &HeardSong, drum: DrumTrack) -> Option<f64> {
    let strokes: Vec<_> = song.sections.iter().flat_map(fill_strokes).collect();
    share_where(&strokes, |(track, _)| track.as_str() == drum.track_name())
}

fn soft_snare_strokes(song: &HeardSong) -> Option<f64> {
    let mut soft = Vec::new();
    for section in &song.sections {
        let struck = section.played_by(TrackRole::Drum(DrumTrack::Snare));
        let loudest = struck.iter().map(|note| note.velocity).max().unwrap_or(0) as f64;
        soft.extend(
            struck
                .iter()
                .map(|note| (note.velocity as f64) < loudest * GHOST_LOUDNESS),
        );
    }
    share_where(&soft, |is_soft| *is_soft)
}

/// The drum a drummer marks a section's time on: the busiest of the cymbals and the hand percussion.
pub(super) fn time_surface(section: &HeardSection) -> Option<DrumTrack> {
    let strokes = |drum: &DrumTrack| section.played_by(TrackRole::Drum(*drum)).len();
    TIME_TRACKS
        .into_iter()
        .filter(|drum| strokes(drum) > 0)
        .max_by_key(strokes)
}

/// The strokes a bar of the hand that marks a section's time.
fn time_pace(section: &HeardSection) -> Option<f64> {
    let drum = time_surface(section)?;
    share_of(section.played_by(TrackRole::Drum(drum)).len(), section.bars)
}

fn time_hand_stays(song: &HeardSong) -> Option<bool> {
    let with_time = || {
        song.sections
            .iter()
            .filter(|section| time_surface(section).is_some())
    };
    let quietest = with_time().min_by_key(|section| section.energy)?;
    let loudest = with_time().rev().max_by_key(|section| section.energy)?;
    Some(time_pace(loudest)? <= time_pace(quietest)? + SAME_PACE)
}

/// How far after the beat a track's notes on the beat sound, in milliseconds; none where it has none.
fn milliseconds_late(song: &HeardSong, track: &str) -> Option<f64> {
    let clips = song.sections.iter().flat_map(|section| &section.clips);
    let notes = clips
        .filter(|clip| clip.track == track)
        .flat_map(|clip| &clip.notes);
    let on_the_beat = notes.filter(|note| note.place() % BEAT_TICKS == 0);
    let late = mean(on_the_beat.map(SongNote::lateness))?;
    Some(song.seconds(late) * MILLISECONDS_IN_A_SECOND)
}

fn milliseconds_apart(song: &HeardSong) -> Option<f64> {
    let clips = song.sections.iter().flat_map(|section| &section.clips);
    let tracks: BTreeSet<&str> = clips
        .filter(|clip| clip.role != TrackRole::Guide)
        .map(|clip| clip.track.as_str())
        .collect();
    let late: Vec<f64> = tracks
        .into_iter()
        .filter_map(|track| milliseconds_late(song, track))
        .collect();
    let latest = late.iter().copied().max_by(f64::total_cmp)?;
    Some(latest - late.iter().copied().min_by(f64::total_cmp)?)
}

/// The notes a clip plays in each bar of a section, by their places in the bar.
pub(super) fn bars_of(clip: &HeardClip, bars: usize) -> Vec<BarNotes> {
    (0..bars).map(|bar| clip.bar_notes(bar)).collect()
}
