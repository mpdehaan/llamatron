// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a song's moments: how it starts, when its hook and first chorus come, how one section leads into the
//! next, and how it ends.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_math::constants::units::PAIR;
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

use super::heard::{
    one_if, share_of, share_where, BarNotes, HeardClip, HeardSection, HeardSong, SongNote,
    TrackRole, BEAT_TICKS, LINE_BARS,
};
use super::hook::is_hook;
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};

/// The seconds by which the hook is heard, and the bar by which the first chorus starts (WIZ-57.5).
const HOOK_BY_SECONDS: f64 = 30.0;
const CHORUS_BY_BAR: usize = 24;
/// The degrees a section may end on that close it or hand it on: home, the fourth and the fifth.
const CLOSING_DEGREES: [i64; 3] = [1, 4, 5];
const HOME_DEGREE: i64 = 1;

pub(super) static MOMENTS: MeasureGroup = MeasureGroup {
    heading: "Starts, joins, stops and endings",
    measures: &[
        Measure::of_each_song(
            "Players in the first two bars",
            "How many players sound in a song's first two bars, the tune one of them and the drums together one.",
            (Amount, Goal::Unset),
            |song| song.sections.first().map(|first| players_at_the_start(first) as f64),
        ),
        Measure::of_each_song(
            "Hook heard within 30 seconds",
            "The songs whose hook starts within 30 seconds.",
            (InAHundred, Goal::AtLeast(1.0)),
            hook_heard_early,
        ),
        Measure::of_each_song(
            "First chorus by bar 24",
            "The songs whose first main section starts by bar 24.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| first_chorus_bar(song).map(|bar| one_if(bar <= CHORUS_BY_BAR)),
        ),
        Measure::of_each_song(
            "Length in seconds",
            "How long a song lasts, in seconds.",
            (Amount, Goal::Unset),
            |song| Some(song.seconds(song.bars_before(song.sections.len()) as f64)),
        ),
        Measure::of_each_song(
            "Sections that lead into the next",
            "The sections whose last bar leads on: the drums leave their usual bar, or everyone is silent for a beat.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| share_where(&sections_with_a_next(song), |section| join_of(section).is_some()),
        ),
        Measure::of_each_song(
            "Joins the same as the one before",
            "The joins that are the join before them again, stroke for stroke.",
            (InAHundred, Goal::AtMost(0.0)),
            joins_that_repeat,
        ),
        Measure::of_each_song(
            "Pre-choruses cleared or built",
            "The pre-choruses whose last bar the band clears or the drums fill.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| {
                let leading = song.sections_of(SectionKind::PreChorus);
                share_where(&leading, |section| join_of(section).is_some())
            },
        ),
        Measure::of_each_song(
            "Sections that close or hand on",
            "The sections that end on the home chord, the fourth or the fifth, or lead into the next.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| share_where(&sections_with_a_next(song), |section| closes_or_hands_on(section)),
        ),
        Measure::of_each_song(
            "A silent beat before the last chorus",
            "The songs in which everyone is silent for a beat or more in the bar before the last main section.",
            (InAHundred, Goal::Unset),
            silent_beat_before_the_last_chorus,
        ),
        Measure::of_each_song(
            "Verse's second half differs",
            "The bars of a verse's second half that differ from the same bars of its first half in some player.",
            (InAHundred, Goal::Unset),
            verse_halves_that_differ,
        ),
        Measure::of_each_song(
            "Verses that end as the one before",
            "The returning verses whose last two bars are the verse before's last two, note for note.",
            (InAHundred, Goal::AtMost(0.0)),
            verses_that_end_alike,
        ),
        Measure::of_each_song(
            "Songs that end on their main tune",
            "The songs whose last section before the ending carries the main tune.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| {
                let before = song.sections.iter().rev().find(|each| each.part != SectionKind::Ending);
                before.map(|section| one_if(section.part == song.main_part()))
            },
        ),
        Measure::of_each_song(
            "Last chord rung by every player",
            "The players of the last main section whose last note in the song rings for a bar or more.",
            (InAHundred, Goal::AtLeast(1.0)),
            players_that_ring_at_the_end,
        ),
        Measure::of_each_song(
            "Tune's last note is home",
            "The songs whose tune ends on the home note.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| {
                let last = song.sections.iter().rev().find_map(|section| section.tune.last())?;
                Some(one_if(last.degree() == HOME_DEGREE))
            },
        ),
    ],
};

fn is_heard(clip: &HeardClip) -> bool {
    clip.role != TrackRole::Guide
}

/// How many players sound in a section's first two bars.
fn players_at_the_start(section: &HeardSection) -> usize {
    let sounds = |clip: &&HeardClip| clip.notes.iter().any(|note| note.bar() < LINE_BARS);
    let sounding = || {
        section
            .clips
            .iter()
            .filter(|clip| is_heard(clip))
            .filter(sounds)
    };
    let drums = usize::from(sounding().any(HeardClip::is_drum));
    sounding().filter(|clip| !clip.is_drum()).count() + drums
}

fn hook_heard_early(song: &HeardSong) -> Option<f64> {
    let mut bars_before = 0;
    for section in &song.sections {
        if let Some(line) = section
            .lines()
            .iter()
            .position(|line| is_hook(line, &song.hook))
        {
            let bar = (bars_before + line * LINE_BARS) as f64;
            return Some(one_if(song.seconds(bar) <= HOOK_BY_SECONDS));
        }
        bars_before += section.bars;
    }
    (!song.hook.is_empty()).then_some(0.0)
}

/// The bar, counted from 1, a song's first main section starts on.
fn first_chorus_bar(song: &HeardSong) -> Option<usize> {
    let place = song
        .sections
        .iter()
        .position(|section| section.part == song.main_part())?;
    Some(song.bars_before(place) + 1)
}

/// Every section but the last.
fn sections_with_a_next(song: &HeardSong) -> Vec<&HeardSection> {
    song.sections
        .iter()
        .take(song.sections.len().saturating_sub(1))
        .collect()
}

/// What a section's drums strike in a bar: each stroke's track and place.
type DrumStrokes = BTreeSet<(String, usize)>;

fn drum_strokes(section: &HeardSection, bar: usize) -> DrumStrokes {
    let drums = section.clips.iter().filter(|clip| clip.is_drum());
    drums
        .flat_map(|clip| {
            let struck = clip.notes.iter().filter(move |note| note.bar() == bar);
            struck.map(|note| (clip.track.clone(), note.place()))
        })
        .collect()
}

/// The bar the drums play most often in a section before its last bar.
fn usual_drum_bar(section: &HeardSection) -> Option<DrumStrokes> {
    let mut counts: BTreeMap<DrumStrokes, usize> = BTreeMap::new();
    for bar in 0..section.bars.saturating_sub(1) {
        *counts.entry(drum_strokes(section, bar)).or_default() += 1;
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(strokes, _)| strokes)
}

/// How a section's last bar leads into the next: the strokes the drums play in place of their usual bar, or none at all
/// where everyone stops for a beat; None where the bar is like the others.
pub(super) fn join_of(section: &HeardSection) -> Option<DrumStrokes> {
    let last = drum_strokes(section, section.bars.saturating_sub(1));
    let is_changed = usual_drum_bar(section).is_some_and(|usual| usual != last);
    (is_changed || has_a_silent_beat_at_its_end(section)).then_some(last)
}

/// Whether nothing sounds for a beat somewhere in a section's last bar.
fn has_a_silent_beat_at_its_end(section: &HeardSection) -> bool {
    let end = section.bars * TICKS_IN_A_BAR;
    let mut sung: Vec<&SongNote> = section.notes_of(is_heard);
    sung.sort_by_key(|note| note.tick());
    let mut silent_from = end.saturating_sub(TICKS_IN_A_BAR);
    for note in sung {
        if note.tick() >= silent_from + BEAT_TICKS {
            return true;
        }
        silent_from = silent_from.max(note.end_tick());
    }
    silent_from + BEAT_TICKS <= end
}

fn joins_that_repeat(song: &HeardSong) -> Option<f64> {
    let joins: Vec<_> = sections_with_a_next(song)
        .into_iter()
        .map(join_of)
        .collect();
    let pairs: Vec<_> = joins
        .windows(PAIR)
        .filter(|pair| pair[1].is_some())
        .collect();
    share_where(&pairs, |pair| pair[0] == pair[1])
}

fn closes_or_hands_on(section: &HeardSection) -> bool {
    let last = section.chords.last();
    last.is_some_and(|chord| CLOSING_DEGREES.contains(&chord.degree()))
        || join_of(section).is_some()
}

fn silent_beat_before_the_last_chorus(song: &HeardSong) -> Option<f64> {
    let last = song
        .sections
        .iter()
        .rposition(|section| section.part == song.main_part())?;
    let before = song.sections.get(last.checked_sub(1)?)?;
    Some(one_if(has_a_silent_beat_at_its_end(before)))
}

/// What every track but the muted chords plays in a bar, by the track's name.
fn whole_bar(section: &HeardSection, bar: usize) -> BTreeMap<&str, BarNotes> {
    let clips = section.clips.iter().filter(|clip| is_heard(clip));
    let played = clips.map(|clip| (clip.track.as_str(), clip.bar_notes(bar)));
    played.filter(|(_, notes)| !notes.is_empty()).collect()
}

fn verse_halves_that_differ(song: &HeardSong) -> Option<f64> {
    let (mut differ, mut whole) = (0, 0);
    for verse in song.sections_of(SectionKind::Verse) {
        let half = verse.bars / 2;
        whole += half;
        differ += (0..half)
            .filter(|bar| whole_bar(verse, *bar) != whole_bar(verse, bar + half))
            .count();
    }
    share_of(differ, whole)
}

fn verses_that_end_alike(song: &HeardSong) -> Option<f64> {
    let verses = song.sections_of(SectionKind::Verse);
    let returns: Vec<_> = verses.windows(PAIR).collect();
    let end = |section: &HeardSection, back: usize| section.bars.saturating_sub(back);
    share_where(&returns, |pair| {
        (1..=LINE_BARS).all(|back| {
            whole_bar(pair[0], end(pair[0], back)) == whole_bar(pair[1], end(pair[1], back))
        })
    })
}

fn players_that_ring_at_the_end(song: &HeardSong) -> Option<f64> {
    let last_chorus = song.main_sections().last().copied()?;
    let ending = song.sections.last()?;
    let sounding = last_chorus
        .clips
        .iter()
        .filter(|clip| clip.is_player() && !clip.notes.is_empty());
    let players: Vec<&HeardClip> = sounding.collect();
    share_where(&players, |player| {
        let clip = ending.clips.iter().find(|clip| clip.track == player.track);
        let last = clip.and_then(|clip| clip.notes.last());
        last.is_some_and(|note| note.end_tick() - note.tick() >= TICKS_IN_A_BAR)
    })
}
