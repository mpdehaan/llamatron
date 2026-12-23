// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a song's solos: the room they leave, whether a later one differs from the first, and where each
//! peaks.

use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::chart::SectionKind;

use super::drums::bars_of;
use super::heard::{
    one_if, share_where, BarNotes, HeardClip, HeardSection, HeardSong, TrackRole, LINE_BARS,
};
use super::measure::NumberFormat::InAHundred;
use super::measure::{Goal, Measure, MeasureGroup};

pub(super) static SOLOS: MeasureGroup = MeasureGroup {
    heading: "The solos",
    measures: &[
        Measure::of_each_song(
            "Solo bars with no note",
            "The bars of the solos in which the solo does not start a note.",
            (InAHundred, Goal::Between(0.15, 0.3)),
            |song| {
                let bars: Vec<BarNotes> = solos(song).into_iter().flat_map(solo_bars).collect();
                share_where(&bars, BarNotes::is_empty)
            },
        ),
        Measure::of_each_song(
            "Later solos that differ",
            "The solos after a song's first that differ from it in more than one bar.",
            (InAHundred, Goal::AtLeast(1.0)),
            later_solos_that_differ,
        ),
        Measure::of_each_song(
            "Solos that peak at their end",
            "The solos whose highest note is in their last two bars.",
            (InAHundred, Goal::AtLeast(0.9)),
            |song| share_where(&solos(song), |section| peaks_at_its_end(section)),
        ),
        Measure::of_each_song(
            "Songs with a solo",
            "The songs that have a solo.",
            (InAHundred, Goal::Unset),
            |song| Some(one_if(!solos(song).is_empty())),
        ),
    ],
};

/// The song's solos that have a lead playing.
fn solos(song: &HeardSong) -> Vec<&HeardSection> {
    let sections = song.sections_of(SectionKind::Solo);
    sections
        .into_iter()
        .filter(|section| solo_clip(section).is_some())
        .collect()
}

/// What plays a section's solo: the lead, or the tune where the lead does not.
fn solo_clip(section: &HeardSection) -> Option<&HeardClip> {
    let sounding = |role| section.clip_of(role).filter(|clip| !clip.notes.is_empty());
    sounding(TrackRole::Player(PlayerRole::LeadFills)).or(sounding(TrackRole::Tune))
}

fn solo_bars(section: &HeardSection) -> Vec<BarNotes> {
    solo_clip(section).map_or(Vec::new(), |clip| bars_of(clip, section.bars))
}

fn later_solos_that_differ(song: &HeardSong) -> Option<f64> {
    let solos = solos(song);
    let (first, later) = solos.split_first()?;
    let first = solo_bars(first);
    share_where(later, |section| {
        let bars = solo_bars(section);
        let compared = bars.len().min(first.len());
        let same = bars
            .iter()
            .zip(&first)
            .filter(|(one, two)| one == two)
            .count();
        same + 1 < compared
    })
}

fn peaks_at_its_end(section: &HeardSection) -> bool {
    let Some(clip) = solo_clip(section) else {
        return false;
    };
    let highest = clip.notes.iter().map(|note| note.pitch).max();
    let end = clip
        .notes
        .iter()
        .filter(|note| note.bar() + LINE_BARS >= section.bars);
    end.map(|note| note.pitch).max() == highest
}
