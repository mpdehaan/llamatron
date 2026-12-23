// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How hard the whole band plays each section, as its scene's Velocity, so that a song's loudness changes only some
//! while its players come and go: how loud a section would be is worked out from who plays in it and in which state,
//! and a section under the song's loudest is played harder by a share of what it lacks.

use std::ops::RangeInclusive;

use llamatron_model::file::constants::file_format::StrokeWords;
use llamatron_model::objects::choices::musician::{GivingWay, SectionForm};

use crate::band::{Intensity, PlayerRole, RhythmPlayer};
use crate::chart::{Chart, Section, SectionKind};
use crate::loudness::state_loudness;
use crate::traits::rhythm::Rhythm;
use crate::writing::section_drums::DrumShape;
use crate::writing::section_levels::form_in;

/// The share of what a section lacks of the loudest one that it is played harder by.
const MADE_UP: f64 = 0.8;
/// The hardest a section is played, beside its players' own velocities: harder, and its strongest strokes would reach
/// MIDI's highest velocity and gain nothing.
const HARDEST_PLAYED: f64 = 1.15;
/// How loud each player of the mixed band is alone under the whole of it, in decibels: measured in songs of every style.
const TUNE_LOUDNESS: f64 = -7.0;
const DRUMS_LOUDNESS: f64 = -8.0;
const BASS_LOUDNESS: f64 = -5.5;
const CHORDS_LOUDNESS: f64 = -8.0;
const TEXTURE_LOUDNESS: f64 = -10.0;
const ANSWERS_LOUDNESS: f64 = -12.0;
/// How much louder the drums are by each doubling of the tempo, in decibels: twice the strokes in the same time.
const DRUMS_BY_DOUBLED_TEMPO: f64 = 3.0;
/// How far drums that build through a section are under the same drums played plainly, in decibels: they start soft.
const BUILDING_DRUMS: f64 = -3.0;
const SOLO_LOUDNESS: f64 = -6.5;
/// How loud a lead's long last note is beside the band's last chord.
const LAST_NOTE_LOUDNESS: f64 = -5.5;
/// How far a last chord, struck once and left to ring, is under the same players playing on at a middling tempo, in
/// decibels; how much further for a sound that dies away as it rings, as a plucked string's does; and how much further
/// by each doubling of the tempo, at which they strike twice as often.
const RINGING: f64 = 0.0;
const DYING_AWAY: f64 = -2.5;
const RINGING_BY_DOUBLED_TEMPO: f64 = -2.5;
const MIDDLING_TEMPO: f64 = 120.0;
/// The General MIDI sounds that die away as they ring, counted from 1: the pianos and the struck bars, the plucked
/// guitars, the basses, and the plucked strings.
const DYING_SOUNDS: [RangeInclusive<i64>; 4] = [1..=16, 25..=29, 33..=40, 46..=47];
/// How a sound goes on once it is struck.
#[derive(Clone, Copy)]
enum Ringing {
    DiesAway,
    Sustained,
}

impl Ringing {
    /// How a General MIDI sound goes on.
    fn of(sound: i64) -> Ringing {
        match DYING_SOUNDS.iter().any(|sounds| sounds.contains(&sound)) {
            true => Ringing::DiesAway,
            false => Ringing::Sustained,
        }
    }
}

/// The power of a muted stroke beside an open one's: struck softer, and stopped at once.
const MUTED_POWER: f64 = 0.08;
/// The decibels a stroke gains by a velocity ten times as high, in the General MIDI sounds.
const STROKE_DECIBELS: f64 = 40.0;
/// The decibels of a power ten times as high.
const POWER_DECIBELS: f64 = 10.0;
const TEN_TIMES: f64 = 10.0;
/// The velocity a player's plain strokes have, over which its states add theirs.
const PLAIN_VELOCITY: f64 = 90.0;
/// How far a player who plays softer, or who gives way to the tune, is under itself, in decibels, its velocity then six
/// tenths.
const SOFTER: f64 = -8.9;
const WHOLE_PERCENT: f64 = 100.0;

/// How loud a player of the mixed band is alone by its role, in decibels under the whole of it, where the tune sounds.
fn role_loudness(role: PlayerRole) -> f64 {
    match role {
        PlayerRole::Bass => BASS_LOUDNESS,
        PlayerRole::Chords => CHORDS_LOUDNESS,
        PlayerRole::Texture => TEXTURE_LOUDNESS,
        PlayerRole::BackingHarmony | PlayerRole::LeadFills => ANSWERS_LOUDNESS,
    }
}

/// The velocity the band plays each section of a song at, in percent of the players' own. Where the quietest would be
/// played harder than strokes can be, every section is played that much softer, so that they stay as far apart.
pub(super) fn section_velocities(chart: &Chart) -> Vec<i64> {
    let levels: Vec<f64> = chart.sections.iter().map(|section| level_of(chart, section)).collect();
    let loudest = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let harder: Vec<f64> =
        levels.iter().map(|level| to_velocity((loudest - level) * MADE_UP)).collect();
    let hardest = harder.iter().copied().fold(1.0, f64::max);
    let softer = (HARDEST_PLAYED / hardest).min(1.0);
    harder.iter().map(|times| (WHOLE_PERCENT * times * softer).round() as i64).collect()
}

/// How loud a section would be with its players at their own velocities, in decibels: the mean of its start, before the
/// players who come in later, and of its end.
fn level_of(chart: &Chart, section: &Section) -> f64 {
    let players = powers(chart, section);
    let whole: f64 = players.iter().map(|(power, _)| power).sum();
    let is_in_at_the_start = |player: &&(f64, usize)| player.1 == 0;
    let at_start: f64 = players.iter().filter(is_in_at_the_start).map(|(power, _)| power).sum();
    to_decibels((whole + at_start) / 2.0)
}

/// Every player of a section and its tune, each by its power and the bar it comes in at.
fn powers(chart: &Chart, section: &Section) -> Vec<(f64, usize)> {
    let members = (0..chart.band.len()).map(RhythmPlayer::Member);
    let playing = members.chain([RhythmPlayer::Drummer]).filter_map(|player| {
        let entry = section.entries.of(player)?;
        let is_late = player == RhythmPlayer::Drummer && chart.drum_shape(section).opens_silent();
        let from_bar = entry.from_bar.max(usize::from(is_late));
        Some((to_power(player_level(chart, section, player, entry.state)), from_bar))
    });
    let tune_level =
        TUNE_LOUDNESS + ringing_in(chart, section, Ringing::of(chart.subgenre.tune_sound));
    let tune = (!section.tune.is_empty()).then_some((to_power(tune_level), 0));
    playing.chain(tune).collect()
}

/// Whether a player plays softer all through a tune: one who gives way to it with long notes, which start as it sounds,
/// where short strokes also fall between its notes.
fn is_softer_under_a_tune(chart: &Chart, player: RhythmPlayer) -> bool {
    let RhythmPlayer::Member(place) = player else {
        return false;
    };
    let member = &chart.band[place];
    let gives_way = matches!(member.giving_way(), Some(GivingWay::Some | GivingWay::Often));
    gives_way && member.holds_its_notes()
}

/// How loud a player is alone in a section, in decibels: by what it plays there, its state, how it plays the section's
/// kind, and whether a tune it gives way to sounds there.
fn player_level(chart: &Chart, section: &Section, player: RhythmPlayer, state: Intensity) -> f64 {
    let own = match player {
        RhythmPlayer::Drummer => drums_loudness(chart, section),
        RhythmPlayer::Member(place) => member_loudness(chart, section, place, state),
    };
    let harder = 1.0 + state_loudness(state) as f64 / PLAIN_VELOCITY;
    let is_softer = form_in(chart, player, section.part) == SectionForm::Softer;
    let softer = if is_softer { SOFTER } else { 0.0 };
    let is_freed = section.tune.is_empty() && is_softer_under_a_tune(chart, player);
    let louder = if is_freed { -SOFTER } else { 0.0 };
    own + STROKE_DECIBELS * harder.log10() + softer + louder
}

/// How loud the drums of a section are in decibels: by the tempo, whether they build, and how a last stroke rings.
fn drums_loudness(chart: &Chart, section: &Section) -> f64 {
    let building = match chart.drum_shape(section) {
        DrumShape::Build | DrumShape::DropThenBuild => BUILDING_DRUMS,
        DrumShape::Plain
        | DrumShape::HalfTime
        | DrumShape::StaggeredEntry
        | DrumShape::SoloStages => 0.0,
    };
    let struck = DRUMS_LOUDNESS + DRUMS_BY_DOUBLED_TEMPO * doublings_of(chart.frame.tempo);
    struck + building + ringing_in(chart, section, Ringing::DiesAway)
}

/// How loud what a member plays in a section is, in decibels: a lead's solo and its long last note, else a part by its
/// role, less where its strokes are muted; the last chord further down by how its sound rings.
fn member_loudness(chart: &Chart, section: &Section, place: usize, state: Intensity) -> f64 {
    let member = &chart.band[place];
    let is_last_chord = section.part == SectionKind::Ending;
    let has_solo = section.part == SectionKind::Solo && chart.lead_line(place, section).is_some();
    let playing = match member.style.role {
        PlayerRole::LeadFills if is_last_chord => LAST_NOTE_LOUDNESS,
        _ if has_solo => SOLO_LOUDNESS,
        role if is_last_chord => role_loudness(role),
        role => role_loudness(role) + muted_by(member.style.part_in(state)),
    };
    playing + ringing_in(chart, section, Ringing::of(member.sound))
}

/// How far a bar of a guitar's strokes is under the same bar struck open, in decibels; nothing for any other part.
fn muted_by(rhythm: &Rhythm) -> f64 {
    let strokes = rhythm.strokes().unwrap_or_default();
    let struck = strokes.iter().filter(|stroke| !matches!(**stroke, "" | StrokeWords::NOTHING));
    let (muted, open): (Vec<&str>, Vec<&str>) =
        struck.copied().partition(|stroke| *stroke == StrokeWords::MUTE);
    if muted.is_empty() {
        return 0.0;
    }
    let count = (muted.len() + open.len()) as f64;
    to_decibels((open.len() as f64 + muted.len() as f64 * MUTED_POWER) / count)
}

/// How far a sound is in a section's last chord under itself playing on, in decibels; nothing in any other section.
fn ringing_in(chart: &Chart, section: &Section, sound: Ringing) -> f64 {
    if section.part != SectionKind::Ending {
        return 0.0;
    }
    let further = match sound {
        Ringing::DiesAway => DYING_AWAY,
        Ringing::Sustained => 0.0,
    };
    ringing_at(chart.frame.tempo) + further
}

/// How far a last chord is under the same players playing on at a tempo, in decibels.
fn ringing_at(tempo: i64) -> f64 {
    RINGING + RINGING_BY_DOUBLED_TEMPO * doublings_of(tempo)
}

/// How many times a tempo is the double of a middling one; under zero for a slower one.
fn doublings_of(tempo: i64) -> f64 {
    (tempo as f64 / MIDDLING_TEMPO).log2()
}

/// How many times as high a velocity is that makes a stroke louder by some decibels.
fn to_velocity(decibels: f64) -> f64 {
    TEN_TIMES.powf(decibels / STROKE_DECIBELS)
}

fn to_power(decibels: f64) -> f64 {
    TEN_TIMES.powf(decibels / POWER_DECIBELS)
}

fn to_decibels(power: f64) -> f64 {
    POWER_DECIBELS * power.log10()
}
