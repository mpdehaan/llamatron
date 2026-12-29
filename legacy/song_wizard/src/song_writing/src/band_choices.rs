// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The band as played (WIZ-59.5): the subgenre's players and its drummer with a person's choices about each laid over
//! them, whether it plays, its type, its sound, the rhythms of its rows of traits, the Energy each of its states starts
//! at, and its Musician's touch settings, which come over what the type sets, which comes over what the subgenre states.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::musician::{Activity, GivingWay, NoteLength, PlayingRange};
use llamatron_model::objects::generators::constants::generators::{
    AS_WRITTEN, BUSY, DOWNBEAT, HIGH, LIGHT, OFFBEATS, OFTEN, VERY_BUSY,
};
use llamatron_model::objects::generators::musician::{
    ACCENTS, ACTIVITY, GIVES_WAY, LOOSENESS, NOTES, RANGE,
};
use llamatron_music_theory::tune::{eighths, TuneNote};

use crate::band::{Intensity, MemberStyle, MemberType};
use crate::choices::drummer::DrummerChoices;
use crate::choices::level_starts::starts_over;
use crate::choices::member::{self, MemberChoices};
use crate::choices::played_rows::{played_rows, player_with, PlayedRow};
use crate::drums::DrumStyle;
use crate::grid::{RhythmGrid, EIGHTHS_IN_A_BEAT};
use crate::last_chorus::LeadDouble;
use crate::subgenre::TICKS_IN_A_BAR;

/// How loose the player who shows off plays, on the Musician's Looseness.
const SHOWING_OFF_LOOSENESS: i64 = 2;

/// A Musician's setting, by its declaration's id, and the value it is set to.
pub(crate) type TouchSetting = (SettingId, PlainValue);

/// One player as the song plays it: the subgenre's player with a person's choices laid over it.
#[derive(Clone, Debug)]
pub struct BandMember {
    /// The subgenre's player, playing the rhythms its rows have.
    pub style: MemberStyle,
    /// What each of its rows of traits plays, at the row's place in the player's table of rows.
    pub(crate) rows: Vec<Option<PlayedRow>>,
    pub(crate) is_in: bool,
    pub player_type: MemberType,
    pub sound: i64,
    /// Every Musician setting the subgenre, the player's type and a person set, each setting once.
    pub touch: Vec<TouchSetting>,
    /// How a person chose that the lead doubles the last chorus, where chosen.
    pub(crate) double: Option<LeadDouble>,
}

impl BandMember {
    /// A subgenre's player as a person's choice leaves it, on the Grid the song is played on.
    pub(crate) fn of(style: &MemberStyle, choice: &MemberChoices, grid: RhythmGrid) -> BandMember {
        let player_type = choice.own(&member::TYPE).unwrap_or(style.player_type);
        let mut touch = style.touch();
        for (setting, value) in player_type.touch().into_iter().chain(choice.touch()) {
            touch.retain(|(each, _)| *each != setting);
            touch.push((setting, value));
        }
        let rows = played_rows(style, choice.traits(), grid);
        BandMember {
            style: MemberStyle {
                enters: starts_over(choice, style.enters),
                ..player_with(style, &rows)
            },
            rows,
            is_in: choice.own(&member::PLAYS) != Some(false),
            player_type,
            sound: choice.own(&member::SOUND).unwrap_or(style.sound),
            touch,
            double: choice.own(&member::DOUBLE),
        }
    }

    /// What the player's Musician plays by in one of its settings.
    fn musician_choice<T: ClosedSet>(&self, setting: SettingId) -> Option<T> {
        let word = touch_value(&self.touch, setting).choice_text()?;
        T::from_word(&word)
    }

    /// The octaves the player's Musician moves its part by, as its Range says.
    pub(crate) fn range_octaves(&self) -> i64 {
        match self.musician_choice(RANGE.id()) {
            Some(PlayingRange::High) => 1,
            Some(PlayingRange::Low) => -1,
            Some(PlayingRange::AsWritten) | None => 0,
        }
    }

    /// Whether each of the player's notes sounds until its next.
    pub(crate) fn holds_its_notes(&self) -> bool {
        self.musician_choice(NOTES.id()) == Some(NoteLength::Held)
    }

    /// How the player's Musician gives way to the tune.
    pub(crate) fn giving_way(&self) -> Option<GivingWay> {
        self.musician_choice(GIVES_WAY.id())
    }

    /// Whether the player's part in a state has room beside a section's tune: any part, unless its Musician drops every
    /// stroke of it in every bar, the bar's first alone being sure of a place in the part of one who plays few.
    pub(crate) fn has_room(&self, state: Intensity, tune: &[TuneNote], bars: usize) -> bool {
        let Some(way) = self.style.way_in(state) else {
            return true;
        };
        let is_heard = |bar: usize, at: usize| {
            !self.is_dropped_under_a_tune(at)
                || !sounds_at(tune, bar * TICKS_IN_A_BAR + eighths(at))
        };
        let plays_few =
            matches!(self.musician_choice(ACTIVITY.id()), Some(Activity::Sparse | Activity::Light));
        let sure = if plays_few { 1 } else { way.hits.len() };
        let strokes = way.hits.iter().take(sure);
        way.hits.is_empty() || (0..bars).any(|bar| strokes.clone().any(|hit| is_heard(bar, hit.at)))
    }

    /// Whether the player's Musician leaves out a stroke at an eighth of the bar while a tune sounds: every stroke of one
    /// who plays in its gaps alone, and those off the beat of one who gives way to it often.
    fn is_dropped_under_a_tune(&self, at: usize) -> bool {
        match self.giving_way() {
            Some(GivingWay::PlaysInTheGaps) => true,
            Some(GivingWay::Often) => !at.is_multiple_of(EIGHTHS_IN_A_BEAT),
            _ => false,
        }
    }
}

/// The drummer as the song plays it: the subgenre's with a person's choices laid over it.
#[derive(Clone)]
pub struct BandDrummer {
    /// The subgenre's drummer, playing the rhythms its rows have.
    pub style: DrumStyle,
    /// What each of its rows of traits plays, at the row's place in the drummer's table of rows.
    pub(crate) rows: Vec<Option<PlayedRow>>,
}

impl BandDrummer {
    /// A subgenre's drummer as a person's choice leaves it, on the Grid the song is played on.
    pub(crate) fn of(style: &DrumStyle, choice: &DrummerChoices, grid: RhythmGrid) -> BandDrummer {
        let rows = played_rows(style, choice.traits(), grid);
        let enters = starts_over(choice, style.enters);
        BandDrummer { style: DrumStyle { enters, ..player_with(style, &rows) }, rows }
    }
}

/// Whether a note of a tune sounds at a time.
fn sounds_at(tune: &[TuneNote], time: usize) -> bool {
    tune.iter().any(|note| (note.start..note.end()).contains(&time))
}

/// The value some touch settings give one of them; nothing where they do not hold it.
pub(crate) fn touch_value(touch: &[TouchSetting], setting: SettingId) -> PlainValue {
    let given = touch.iter().find(|(each, _)| *each == setting);
    given.map_or(PlainValue::Nothing, |(_, value)| value.clone())
}

/// A Musician's setting that takes a word, set to a word.
pub(crate) fn word_of(setting: SettingId, word: &str) -> TouchSetting {
    (setting, PlainValue::Text(word.to_string()))
}

fn activity(word: &str) -> TouchSetting {
    word_of(ACTIVITY.id(), word)
}

fn accents(word: &str) -> TouchSetting {
    word_of(ACCENTS.id(), word)
}

impl MemberType {
    /// The Musician settings the type plays by.
    pub(crate) fn touch(self) -> Vec<TouchSetting> {
        match self {
            MemberType::Anchors => vec![activity(AS_WRITTEN), accents(DOWNBEAT)],
            MemberType::Busy => vec![activity(BUSY), accents(OFFBEATS)],
            MemberType::Melodic => vec![word_of(RANGE.id(), HIGH), word_of(NOTES.id(), AS_WRITTEN)],
            MemberType::LeavesMostOut => {
                vec![activity(LIGHT), word_of(GIVES_WAY.id(), OFTEN)]
            }
            MemberType::ShowsOff => vec![
                activity(VERY_BUSY),
                (LOOSENESS.id(), PlainValue::Whole(SHOWING_OFF_LOOSENESS)),
            ],
        }
    }
}
