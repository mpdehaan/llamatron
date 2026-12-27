// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes the averages of a style's songs as text: their tempo, their keys, their forms, and what each track plays in
//! each kind of section.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::pattern::keyswitches::note_name;
use llamatron_song_writing::chart::SectionKind;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::heard::{mean, share_of, HeardClip, HeardSection, HeardSong, SongNote, StyleSongs};
use super::measure::NumberFormat;
use super::report::shown;
use super::text::{
    MSG_AVERAGES_COUNT, MSG_AVERAGES_DRUM, MSG_AVERAGES_FORM, MSG_AVERAGES_FORMS,
    MSG_AVERAGES_KEYS, MSG_AVERAGES_PITCHES, MSG_AVERAGES_PLAYERS, MSG_AVERAGES_RISING,
    MSG_AVERAGES_SECTIONS, MSG_AVERAGES_TEMPO, MSG_STYLE,
};

const BETWEEN_SECTIONS: &str = ", ";

/// A track's clips that sound in the sections of a kind, each with its section's bars.
type SoundingClips<'s> = Vec<(&'s HeardClip, usize)>;

/// The whole text of a style's averages.
pub(super) fn style_averages(style: &StyleSongs) -> String {
    let title = [
        (fill::NAME, style.name.into()),
        (fill::KIND, style.genre.into()),
        (fill::COUNT, style.songs.len().into()),
    ];
    let tempos: Vec<f64> = style.songs.iter().map(|song| song.tempo).collect();
    let tempo = [
        (fill::LOWEST, least(&tempos).into()),
        (fill::HIGHEST, greatest(&tempos).into()),
        (fill::MIDDLE, mean(tempos).unwrap_or_default().into()),
    ];
    let rising = style
        .songs
        .iter()
        .filter(|song| song.plan.raised_key.is_some());
    let mut lines = vec![
        named(MSG_STYLE, &title),
        named(MSG_AVERAGES_TEMPO, &tempo),
        MSG_AVERAGES_KEYS.to_string(),
    ];
    lines.extend(counted(&style.songs, |song| song.plan.key.clone()));
    let rising = [(fill::COUNT, rising.count().into())];
    lines.push(named(MSG_AVERAGES_RISING, &rising));
    lines.push(MSG_AVERAGES_FORMS.to_string());
    lines.extend(counted(&style.songs, form));
    lines.push(MSG_AVERAGES_PLAYERS.to_string());
    for part in SectionKind::ALL {
        let sections: Vec<&HeardSection> = style
            .songs
            .iter()
            .flat_map(|song| song.sections_of(*part))
            .collect();
        lines.extend(players_of(*part, &sections));
    }
    lines.join("\n")
}

/// How many songs give each answer to a question, the most frequent first.
fn counted(songs: &[HeardSong], answer: impl Fn(&HeardSong) -> String) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for song in songs {
        *counts.entry(answer(song)).or_default() += 1;
    }
    let mut counts: Vec<(String, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|(_, count)| Reverse(*count));
    let line = |(text, count): (String, usize)| {
        named(
            MSG_AVERAGES_COUNT,
            &[(fill::COUNT, count.into()), (fill::TEXT, text.into())],
        )
    };
    counts.into_iter().map(line).collect()
}

/// A song's type and its sections in order.
fn form(song: &HeardSong) -> String {
    let sections: Vec<&str> = song
        .sections
        .iter()
        .map(|section| section.part.word())
        .collect();
    let form = [
        (fill::KIND, song.plan.song_type.word().into()),
        (fill::TEXT, sections.join(BETWEEN_SECTIONS).into()),
    ];
    named(MSG_AVERAGES_FORM, &form)
}

/// The kind of section with how many there are and their mean Energy, then a line for each track that sounds in any of
/// them, in the song's order; nothing where there are none.
fn players_of(part: SectionKind, sections: &[&HeardSection]) -> Vec<String> {
    let Some(energy) = mean(sections.iter().map(|section| section.energy as f64)) else {
        return Vec::new();
    };
    let heading = [
        (fill::PART, part.word().into()),
        (fill::COUNT, sections.len().into()),
        (fill::VALUE, energy.into()),
    ];
    let mut tracks: Vec<(&str, SoundingClips<'_>)> = Vec::new();
    for section in sections {
        for clip in section.sounding_clips() {
            match tracks.iter_mut().find(|(name, _)| *name == clip.track) {
                Some((_, clips)) => clips.push((clip, section.bars)),
                None => tracks.push((&clip.track, vec![(clip, section.bars)])),
            }
        }
    }
    let lines = tracks
        .iter()
        .map(|(name, clips)| track_averages(name, clips, sections.len()));
    std::iter::once(named(MSG_AVERAGES_SECTIONS, &heading))
        .chain(lines)
        .collect()
}

/// The share of the sections of a kind that a track sounds in, and the means of those: its strikes a bar and its
/// notes' velocity; and, for a track that is no drum's, their pitch and length, with its lowest and highest note.
fn track_averages(name: &str, clips: &SoundingClips<'_>, sections: usize) -> String {
    let mean_of = |each: &dyn Fn(&HeardClip, usize) -> f64| {
        mean(clips.iter().map(|(clip, bars)| each(clip, *bars))).unwrap_or_default()
    };
    let mean_note = |clip: &HeardClip, number: fn(&SongNote) -> f64| {
        mean(clip.notes.iter().map(number)).unwrap_or_default()
    };
    let strikes = mean_of(&|clip, bars| clip.strikes().len() as f64 / bars as f64);
    let velocity = mean_of(&|clip, _| mean_note(clip, |note| note.velocity as f64));
    let share = share_of(clips.len(), sections).unwrap_or_default();
    let plays = [
        (fill::NAME, name.into()),
        (fill::VALUE, shown(share, NumberFormat::InAHundred).into()),
        (fill::AMOUNT, strikes.into()),
        (fill::VELOCITY, velocity.into()),
    ];
    let plays = named(MSG_AVERAGES_DRUM, &plays);
    if clips.iter().any(|(clip, _)| clip.is_drum()) {
        return plays;
    }
    let pitch = mean_of(&|clip, _| mean_note(clip, |note| note.pitch as f64));
    let length = mean_of(&|clip, _| mean_note(clip, SongNote::beats));
    let pitches: Vec<f64> = clips
        .iter()
        .flat_map(|(clip, _)| clip.notes.iter().map(|note| note.pitch as f64))
        .collect();
    let [middle, lowest, highest] =
        [pitch, least(&pitches), greatest(&pitches)].map(|pitch| note_name(pitch.round() as i64));
    let pitches = [
        (fill::TEXT, plays.into()),
        (fill::MIDDLE, middle.into()),
        (fill::LOWEST, lowest.into()),
        (fill::HIGHEST, highest.into()),
        (fill::VALUE, length.into()),
    ];
    named(MSG_AVERAGES_PITCHES, &pitches)
}

fn least(numbers: &[f64]) -> f64 {
    numbers.iter().copied().fold(f64::INFINITY, f64::min)
}

fn greatest(numbers: &[f64]) -> f64 {
    numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}
