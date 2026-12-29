// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lines the lead of a song the wizard makes plays because of the tune, as they are heard, in every style: a clip
//! the lead is given sounds, the last chorus's double sounds with the tune, and no answer starts while a note of the
//! tune sounds.

use llamatron_document::testing::fixtures::wizard_song;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_playback::testing::rendered_song;
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::chart::{Chart, Section, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::last_chorus::{fitting_double, Pitches};
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::song_wizard::MSG_WIZARD_TUNE_TRACK;
use llamatron_tests::exported_track_id;

const SEEDS: std::ops::RangeInclusive<i64> = 1..=6;
/// How far a player's timing moves a note from where it is written, in whole notes, at the most: a thirty-second note.
const MOST_MOVED: (i128, i128) = (1, 32);

/// A note as it is heard: when it starts and when it ends.
type Heard = (Rational, Rational);

/// A section of a made song as its lead and its tune are heard: the lead's notes, None where the lead has no clip.
struct LeadAndTune {
    /// The song and the section, as a failing test names them.
    name: String,
    part: SectionKind,
    /// Whether it is the last chorus and an octave of its tune fits the lead's instrument.
    is_doubled: bool,
    lead: Option<Vec<Heard>>,
    tune: Vec<Heard>,
}

/// The notes a track sounds in the scene at a place; None where it has no clip there.
fn notes_of(song: &ExportedSong, track: &str, place: usize) -> Option<Vec<Heard>> {
    let clip = song.rows[place].clip_of(exported_track_id(song, track))?;
    let notes = timed_events(clip).expect("the track's notes").0;
    Some(notes.iter().map(|note| (note.start, note.end)).collect())
}

/// The place of a song's last chorus, where the chorus returns.
fn last_chorus(sections: &[Section]) -> Option<usize> {
    let is_chorus = |section: &&Section| section.part == SectionKind::Chorus;
    let returns = sections.iter().filter(is_chorus).count() > 1;
    let last = sections.iter().rposition(|section| section.part == SectionKind::Chorus);
    last.filter(|_| returns)
}

/// Every section of the song a style makes from a seed, where its band has a lead.
fn sections_of(style: &'static Subgenre, seed: i64) -> Vec<LeadAndTune> {
    let chart = Chart::write(&WizardChoices::new(style, seed));
    let is_lead = |role: PlayerRole| role == PlayerRole::LeadFills;
    let Some(lead) = chart.band.iter().find(|member| is_lead(member.style.role)) else {
        return Vec::new();
    };
    let song = rendered_song(&wizard_song(style, seed), Some(TEST_SEED)).expect("it plays");
    let last_chorus = last_chorus(&chart.sections);
    let key = chart.frame.raised_key.unwrap_or(chart.frame.key);
    let pitches = Pitches::of(key, chart.frame.shape());
    let fits = |section: &Section| {
        fitting_double(&section.tune, lead.sound, &pitches).line(&section.tune).is_some()
    };
    let heard = |(place, section): (usize, &Section)| LeadAndTune {
        name: format!("{}, seed {seed}, {:?} {}", style.name, section.part, section.number),
        part: section.part,
        is_doubled: last_chorus == Some(place) && fits(section),
        lead: notes_of(&song, lead.style.track, place),
        tune: notes_of(&song, MSG_WIZARD_TUNE_TRACK, place).unwrap_or_default(),
    };
    chart.sections.iter().enumerate().map(heard).collect()
}

/// Every section of songs of every style.
fn every_section() -> impl Iterator<Item = LeadAndTune> {
    SUBGENRES.iter().flat_map(|style| SEEDS.flat_map(|seed| sections_of(style, seed)))
}

#[test]
fn every_clip_a_lead_is_given_sounds() {
    let is_silent = |section: &LeadAndTune| section.lead.as_ref().is_some_and(Vec::is_empty);
    let silent: Vec<String> =
        every_section().filter(is_silent).map(|section| section.name).collect();
    assert!(silent.is_empty(), "{}: {silent:#?}", silent.len());
}

#[test]
fn a_leads_double_sounds_with_every_note_of_the_last_chorus() {
    let last_choruses = every_section().filter(|section| section.is_doubled);
    let uneven = last_choruses.filter_map(|section| {
        let (doubled, sung) = (section.lead?.len(), section.tune.len());
        (doubled != sung).then(|| format!("{}: {doubled} notes on {sung}", section.name))
    });
    let uneven: Vec<String> = uneven.collect();
    assert!(uneven.is_empty(), "{uneven:#?}");
}

#[test]
fn no_answer_of_a_lead_starts_while_a_note_of_the_tune_sounds() {
    let has_answers = |section: &LeadAndTune| {
        !section.is_doubled && !matches!(section.part, SectionKind::Ending | SectionKind::Solo)
    };
    let over_the_tune = every_section().filter(has_answers).filter_map(|section| {
        let moved = Rational::new(MOST_MOVED.0, MOST_MOVED.1);
        let sung = |time: Rational| {
            section.tune.iter().any(|(from, to)| *from + moved < time && time + moved < *to)
        };
        let over = section.lead.iter().flatten().find(|(start, _)| sung(*start))?;
        Some(format!("{}: at {:?}", section.name, over.0))
    });
    let over_the_tune: Vec<String> = over_the_tune.collect();
    assert!(over_the_tune.is_empty(), "{}: {over_the_tune:#?}", over_the_tune.len());
}
