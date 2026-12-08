// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose about the band (WIZ-59.5), each choice left to the subgenre until made: whether each player
//! plays, the player's type, its sound, and any of its Musician's touch settings, which come over what the type sets.
//! The band as played is the subgenre's players with these choices laid over them.

use llamatron_description::plain::Plain;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_names::generator_names::{
    AS_WRITTEN, BUSY, DOWNBEAT, HIGH, LIGHT, OFFBEATS, OFTEN, VERY_BUSY,
};

use crate::band::{PlayerStyle, PlayerType};
use crate::last_chorus::LeadDouble;

/// How loose the player who shows off plays, on the Musician's Looseness.
const SHOWING_OFF_LOOSENESS: i64 = 2;

/// A Musician's setting, by its field, and the value it is set to.
pub type TouchSetting = (GeneratorField, Plain);

/// A person's choices about one player, each None until made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerChoice {
    pub is_in: Option<bool>,
    pub player_type: Option<PlayerType>,
    pub sound: Option<i64>,
    /// The Musician's settings a person set, each over what the type sets.
    pub touch: Vec<TouchSetting>,
    /// How a person chose that the lead doubles the last chorus, where chosen.
    pub double: Option<LeadDouble>,
}

impl PlayerChoice {
    /// The touch setting a person set, by the setting's field.
    pub fn touch_of(&self, setting: GeneratorField) -> Option<&Plain> {
        self.touch
            .iter()
            .find(|(field, _)| *field == setting)
            .map(|(_, value)| value)
    }

    /// The choice with one touch setting set, or given back to the type with None.
    pub fn set_touch(&mut self, setting: GeneratorField, value: Option<Plain>) {
        self.touch.retain(|(field, _)| *field != setting);
        if let Some(value) = value {
            self.touch.push((setting, value));
        }
    }
}

/// One player as the song plays it: the subgenre's player with a person's choices laid over it.
#[derive(Clone, Debug)]
pub struct BandMember {
    pub style: &'static PlayerStyle,
    pub is_in: bool,
    pub player_type: PlayerType,
    pub sound: i64,
    /// Every Musician setting the player's type and a person set, the person's last.
    pub touch: Vec<TouchSetting>,
    /// How a person chose that the lead doubles the last chorus, where chosen.
    pub double: Option<LeadDouble>,
}

impl BandMember {
    /// A subgenre's player as a person's choice leaves it.
    pub fn of(style: &'static PlayerStyle, choice: &PlayerChoice) -> BandMember {
        let player_type = choice.player_type.unwrap_or(style.player_type);
        let mut touch = player_type.touch();
        for (setting, value) in &choice.touch {
            touch.retain(|(field, _)| field != setting);
            touch.push((*setting, value.clone()));
        }
        BandMember {
            style,
            is_in: choice.is_in != Some(false),
            player_type,
            sound: choice.sound.unwrap_or(style.sound),
            touch,
            double: choice.double,
        }
    }
}

/// A Musician's setting that takes a word, set to a word.
fn word_of(setting: GeneratorField, word: &str) -> TouchSetting {
    (setting, Plain::Text(word.to_string()))
}

fn activity(word: &str) -> TouchSetting {
    word_of(GeneratorField::Activity, word)
}

fn accents(word: &str) -> TouchSetting {
    word_of(GeneratorField::MusicianAccents, word)
}

impl PlayerType {
    /// The Musician settings the type plays by.
    pub fn touch(self) -> Vec<TouchSetting> {
        match self {
            PlayerType::Anchors => vec![activity(AS_WRITTEN), accents(DOWNBEAT)],
            PlayerType::Busy => vec![activity(BUSY), accents(OFFBEATS)],
            PlayerType::Melodic => vec![
                word_of(GeneratorField::Range, HIGH),
                word_of(GeneratorField::MusicianNotes, AS_WRITTEN),
            ],
            PlayerType::LeavesMostOut => {
                vec![activity(LIGHT), word_of(GeneratorField::GivesWay, OFTEN)]
            }
            PlayerType::ShowsOff => vec![
                activity(VERY_BUSY),
                (
                    GeneratorField::Looseness,
                    Plain::Whole(SHOWING_OFF_LOOSENESS),
                ),
            ],
        }
    }
}
