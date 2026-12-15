// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's band (WIZ-21): each melodic player's job, track, sound and kind of Musician, and its four states,
//! light, medium, strong and full, each a different way of playing drawn from the style, never one figure played
//! louder (WIZ-21.2). A player enters each state at an Energy of its own, so that the band never changes all at once
//! (WIZ-21.3), and is out below the first.

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::BandPlayer;
use llamatron_strings::labels;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_FULL_STATE, MSG_WIZARD_LIGHT_STATE, MSG_WIZARD_MEDIUM_STATE, MSG_WIZARD_STRONG_STATE,
};

use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::Touch;

/// A player's states, from the lightest to the fullest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intensity {
    Light,
    Medium,
    Strong,
    Full,
}

/// The states in order, each at its index in a player's ways and entries.
pub const STATES: [Intensity; 4] =
    [Intensity::Light, Intensity::Medium, Intensity::Strong, Intensity::Full];
pub(crate) const STATE_COUNT: usize = STATES.len();

impl Intensity {
    /// The state's index among a player's ways and entries.
    pub fn index(self) -> usize {
        STATES.iter().position(|state| *state == self).unwrap_or(0)
    }

    /// The state's word, in a pattern's name and on the wizard's Band tab.
    pub fn word(self) -> &'static str {
        match self {
            Intensity::Light => MSG_WIZARD_LIGHT_STATE,
            Intensity::Medium => MSG_WIZARD_MEDIUM_STATE,
            Intensity::Strong => MSG_WIZARD_STRONG_STATE,
            Intensity::Full => MSG_WIZARD_FULL_STATE,
        }
    }
}

/// A player's one job in the band (WIZ-21.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Plays the chords: a guitar, a piano.
    Chords,
    /// A second chord part, or a color held under the band: an organ, a pad.
    Color,
    /// Answers the tune in its gaps and takes the solo.
    Lead,
    /// Backing voices in harmony.
    Voices,
    Bass,
}

/// Each job, by the name a person sees on the wizard's Band tab.
impl ClosedSet for Job {
    const ALL: &'static [Job] = &[Job::Chords, Job::Color, Job::Lead, Job::Voices, Job::Bass];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_JOB_CHORDS,
        labels::MSG_WIZARD_JOB_COLOR,
        labels::MSG_WIZARD_JOB_LEAD,
        labels::MSG_WIZARD_JOB_VOICES,
        labels::MSG_WIZARD_JOB_BASS,
    ];
}

/// What a hit sounds over the chord a Musician moves it onto: the root, its third, fifth, sixth, seventh or octave
/// alone, the root and fifth together as a power chord, or the whole triad, low or an octave up. The third, sixth and
/// seventh are the scale's steps above the chord's root, as a boogie, a walking bass or a falling line plays them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitTone {
    Root,
    Third,
    Fifth,
    Sixth,
    Seventh,
    Octave,
    Power,
    Triad,
    HighTriad,
}

/// One stroke of a player's bar: the eighth it starts on, the eighths it lasts, what it sounds and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub at: usize,
    pub(crate) eighths: usize,
    pub tone: HitTone,
    pub touch: Touch,
}

/// A hit as a subgenre's file writes it: the eighth it starts on, the eighths it lasts, its tone and its touch.
pub(crate) const fn hit(at: usize, eighths: usize, tone: HitTone, touch: Touch) -> Hit {
    Hit { at, eighths, tone, touch }
}

/// A way of playing: a bar of hits over the home chord, which a Musician moves onto each bar's chord.
#[derive(Debug, PartialEq, Eq)]
pub struct Way {
    pub(crate) hits: &'static [Hit],
}

/// The kind of player a band member is, which sets how the player's Musician plays the ways (WIZ-21.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberType {
    Anchors,
    Busy,
    Melodic,
    LeavesMostOut,
    ShowsOff,
}

/// A bar of a guitarist's strokes, an eighth each, each a stroke word that an Accompaniment in guitar mode plays (down, up, mute, nothing
/// and the rest of file_format::StrokeWords).
pub(crate) type StrokeBar = [&'static str; EIGHTHS_IN_A_BAR];

/// How a guitarist plays a held chord through an Accompaniment in guitar mode: a bar of strokes for each state, or None where the state's
/// way is played as written, and how wide and how loose each strum is.
#[derive(Debug)]
pub struct GuitarStyle {
    pub(crate) bars: [Option<StrokeBar>; STATE_COUNT],
    pub(crate) spread: i64,
    pub(crate) loose_timing: i64,
}

impl GuitarStyle {
    /// The strokes of a state, where it has them.
    pub(crate) fn bar_in(&self, state: Intensity) -> Option<&StrokeBar> {
        self.bars[state.index()].as_ref()
    }
}

/// How a keyboard, a bass or another band player turns the held chord its way writes into a figure, through an
/// Accompaniment in keys/band mode: a style for each state, or None where the state's way is played as written.
#[derive(Debug)]
pub struct KeysBandStyle {
    pub(crate) styles: [Option<AccompanimentStyle>; STATE_COUNT],
}

impl KeysBandStyle {
    /// The style of a state, where it has one.
    pub fn style_in(&self, state: Intensity) -> Option<AccompanimentStyle> {
        self.styles[state.index()]
    }
}

/// How a player's ways reach the song: played as written, strummed or picked through an Accompaniment in guitar
/// mode, or turned into a style's figure through an Accompaniment in keys/band mode.
#[derive(Clone, Copy, Debug)]
pub enum BarRouting {
    AsWritten,
    Guitar(&'static GuitarStyle),
    KeysBand(&'static KeysBandStyle),
}

/// The kinds of player, in the order a person is offered them, each by the name a person sees.
impl ClosedSet for MemberType {
    const ALL: &'static [MemberType] = &[
        MemberType::Anchors,
        MemberType::Busy,
        MemberType::Melodic,
        MemberType::LeavesMostOut,
        MemberType::ShowsOff,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_TYPE_ANCHORS,
        labels::MSG_WIZARD_TYPE_BUSY,
        labels::MSG_WIZARD_TYPE_MELODIC,
        labels::MSG_WIZARD_TYPE_LEAVES_MOST_OUT,
        labels::MSG_WIZARD_TYPE_SHOWS_OFF,
    ];
}

/// One melodic player of a subgenre's band.
#[derive(Debug)]
pub struct MemberStyle {
    pub job: Job,
    /// The player's track's name, a text of the strings crate.
    pub track: &'static str,
    /// The General MIDI sound, counted from 1.
    pub(crate) sound: i64,
    /// The kind of Musician that plays the ways over the chords.
    pub(crate) musician: BandPlayer,
    pub(crate) player_type: MemberType,
    /// The octave the ways are written in, as llamatron counts octaves.
    pub(crate) octave: i64,
    /// The way of each state, light to full; None where the state plays nothing.
    pub(crate) ways: [Option<&'static Way>; STATE_COUNT],
    /// The Energy, 1 to 10, at which the player enters each state.
    pub enters: [i64; STATE_COUNT],
    /// How the ways reach the song: as written, through a guitar's strokes, or through a keys/band style.
    pub accompaniment: BarRouting,
}

impl MemberStyle {
    /// The state the player is in at an Energy, or None where the player is out.
    pub fn state_at(&self, energy: i64) -> Option<Intensity> {
        STATES.iter().rev().find(|state| energy >= self.enters[state.index()]).copied()
    }

    /// The way the player plays in a state, or None where the state plays nothing.
    pub fn way_in(&self, state: Intensity) -> Option<&'static Way> {
        self.ways[state.index()]
    }
}
