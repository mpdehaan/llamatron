// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's band (WIZ-21): each melodic player's role, track, sound, how it gives way to the tune and joins its
//! notes, and its four states, light, medium, strong and full, each a different way of playing drawn from the style,
//! never one figure played louder (WIZ-21.2). A player enters each state at an Energy of its own, so that the band
//! never changes all at once (WIZ-21.3), and is out below the first.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::generators::musician::{GIVES_WAY, NOTES};
use llamatron_strings::labels;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_MAIN_STATE, MSG_WIZARD_PEAK_STATE, MSG_WIZARD_QUIET_STATE, MSG_WIZARD_STRONG_STATE,
};

use crate::band_choices::{word_of, TouchSetting};
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::Touch;
use crate::traits::rhythm::{ByLevel, Rhythm, Strum};
use crate::traits::TraitRow;

/// A player's states, from the quietest to the peak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intensity {
    Quiet,
    Main,
    Strong,
    Peak,
}

/// The states in order, each at its index in a player's ways and entries.
pub const STATES: [Intensity; 4] =
    [Intensity::Quiet, Intensity::Main, Intensity::Strong, Intensity::Peak];
pub(crate) const STATE_COUNT: usize = STATES.len();

impl Intensity {
    /// The state's index among a player's ways and entries.
    pub fn index(self) -> usize {
        STATES.iter().position(|state| *state == self).unwrap_or(0)
    }

    /// The state's word, in a pattern's name and on the wizard's Band tab.
    pub fn word(self) -> &'static str {
        match self {
            Intensity::Quiet => MSG_WIZARD_QUIET_STATE,
            Intensity::Main => MSG_WIZARD_MAIN_STATE,
            Intensity::Strong => MSG_WIZARD_STRONG_STATE,
            Intensity::Peak => MSG_WIZARD_PEAK_STATE,
        }
    }
}

/// Who plays a rhythm: a player of the band, by its place in it, or the drummer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RhythmPlayer {
    Member(usize),
    Drummer,
}

/// A player's one role in the band (WIZ-21.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerRole {
    /// Plays the chords: a guitar, a piano.
    Chords,
    /// A second chord part, or a texture held under the band: an organ, a pad.
    Texture,
    /// Answers the tune in its gaps and takes the solo.
    LeadFills,
    /// Backing voices in harmony.
    BackingHarmony,
    Bass,
}

/// Each role, by the name a person sees on the wizard's Band tab.
impl ClosedSet for PlayerRole {
    const ALL: &'static [PlayerRole] = &[
        PlayerRole::Chords,
        PlayerRole::Texture,
        PlayerRole::LeadFills,
        PlayerRole::BackingHarmony,
        PlayerRole::Bass,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_PLAYER_ROLE_CHORDS,
        labels::MSG_WIZARD_PLAYER_ROLE_TEXTURE,
        labels::MSG_WIZARD_PLAYER_ROLE_LEAD_FILLS,
        labels::MSG_WIZARD_PLAYER_ROLE_BACKING_HARMONY,
        labels::MSG_WIZARD_PLAYER_ROLE_BASS,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// What a guitarist has beside its strokes: which notes of the chord it strikes at each level, and how wide and how
/// loose its strums are.
#[derive(Clone, Debug)]
pub struct GuitarMarks {
    pub(crate) voicing: ByLevel<&'static Rhythm>,
    pub(crate) strum: &'static Rhythm,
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
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// One melodic player of a subgenre's band.
#[derive(Clone, Debug)]
pub struct MemberStyle {
    pub role: PlayerRole,
    /// The player's track's name, a text of the strings crate.
    pub track: &'static str,
    /// The General MIDI sound, counted from 1.
    pub(crate) sound: i64,
    /// How the player's Musician gives way to the tune, where neither its type nor a person says.
    pub(crate) gives_way: GivingWay,
    /// How the player's Musician joins its notes, where neither its type nor a person says.
    pub(crate) notes: NoteLength,
    pub(crate) player_type: MemberType,
    /// The octave the ways are written in, as llamatron counts octaves.
    pub(crate) octave: i64,
    /// The rhythm the player plays in each state, quiet to peak.
    pub(crate) part: ByLevel<&'static Rhythm>,
    /// What a guitarist has beside; None for any other player.
    pub guitar: Option<GuitarMarks>,
    /// The Energy, 1 to 10, at which the player enters each state.
    pub enters: [i64; STATE_COUNT],
}

impl MemberStyle {
    /// The Musician settings the subgenre states for the player.
    pub(crate) fn touch(&self) -> Vec<TouchSetting> {
        vec![word_of(GIVES_WAY.id(), self.gives_way.word()), word_of(NOTES.id(), self.notes.word())]
    }

    /// The state the player is in at an Energy, or None where the player is out.
    pub fn state_at(&self, energy: i64) -> Option<Intensity> {
        STATES.iter().rev().find(|state| energy >= self.enters[state.index()]).copied()
    }

    /// The rhythm the player plays in a state.
    pub fn part_in(&self, state: Intensity) -> &'static Rhythm {
        self.part[state.index()]
    }

    /// The row of the catalog the player's part is chosen from: the one its rhythms are ways of.
    pub fn part_row(&self) -> Option<TraitRow> {
        self.part_in(Intensity::Main).of.row()
    }

    /// The bar the player's clip writes in a state: the chord a guitar's strokes strike, or the part itself; None where
    /// the state plays nothing.
    pub fn way_in(&self, state: Intensity) -> Option<Way> {
        let part = self.part_in(state);
        let strums = part.strokes().and(self.guitar.as_ref());
        strums.map_or(part, |guitar| guitar.voicing[state.index()]).way()
    }

    /// Whether an Accompaniment plays any of the player's parts: a guitar's strokes, or a Style.
    pub(crate) fn has_accompaniment(&self) -> bool {
        self.part.iter().any(|rhythm| rhythm.strokes().is_some() || rhythm.style().is_some())
    }

    /// How wide and how loose a guitarist's strums are; None for any other player.
    pub(crate) fn strum(&self) -> Option<Strum> {
        self.guitar.as_ref()?.strum.strum()
    }
}
