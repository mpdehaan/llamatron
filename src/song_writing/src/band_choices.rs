// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The band as played (WIZ-59.5): the subgenre's players and its drummer with a person's choices about each laid over
//! them, whether it plays, its type, its sound, the rhythms of its rows of traits, and its Musician's touch settings,
//! which come over what the type sets, which comes over what the subgenre states.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::musician::PlayingRange;
use llamatron_model::objects::generators::constants::generators::{
    AS_WRITTEN, BUSY, DOWNBEAT, HIGH, LIGHT, OFFBEATS, OFTEN, VERY_BUSY,
};
use llamatron_model::objects::generators::musician::{
    ACCENTS, ACTIVITY, GIVES_WAY, LOOSENESS, NOTES, RANGE,
};

use crate::band::{MemberStyle, MemberType};
use crate::choices::drummer::DrummerChoices;
use crate::choices::member::{self, MemberChoices};
use crate::choices::played_rows::{played_rows, player_with, PlayedRow};
use crate::drums::DrumStyle;
use crate::grid::RhythmGrid;
use crate::last_chorus::LeadDouble;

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
            style: player_with(style, &rows),
            rows,
            is_in: choice.own(&member::PLAYS) != Some(false),
            player_type,
            sound: choice.own(&member::SOUND).unwrap_or(style.sound),
            touch,
            double: choice.own(&member::DOUBLE),
        }
    }

    /// The octaves the player's Musician moves its part by, as its Range says.
    pub(crate) fn range_octaves(&self) -> i64 {
        let range = touch_value(&self.touch, RANGE.id()).choice_text();
        match range.and_then(|word| PlayingRange::from_word(&word)) {
            Some(PlayingRange::High) => 1,
            Some(PlayingRange::Low) => -1,
            Some(PlayingRange::AsWritten) | None => 0,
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
        BandDrummer { style: player_with(style, &rows), rows }
    }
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
