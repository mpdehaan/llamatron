// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's choice of whether one player plays in one section, a switch under the player's name; and those choices of
//! every player of a section, the drummer after the band.

use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use crate::band::RhythmPlayer;
use crate::chart::Chart;
use crate::choices::WizardChoicesContext;
use crate::constants::tabs::FORM_TAB;
use crate::constants::wizard::ChoiceWord;

/// Whether the player plays in the section; as the section's Energy says where it is left out.
pub static PLAYS: Setting<FlagKind> =
    Setting::optional(ChoiceWord::PLAYS, synths::MSG_PLAYS_LABEL, FlagKind);

/// A person's choice for one player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionPlayer {
    settings: Settings,
}

impl HasSettings for SectionPlayer {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for SectionPlayer {
    fn of(settings: Settings) -> SectionPlayer {
        SectionPlayer { settings }
    }

    fn layout() -> ObjectLayout<SectionPlayer, WizardChoicesContext<'a>> {
        let plays = ObjectSetting::of(&PLAYS)
            .labeled_by(player_name)
            .inherited_from(InheritedFrom::Energy, is_in_by_energy);
        ObjectLayout::column(FORM_TAB, vec![plays])
    }
}

/// The name of the player the switch is of.
fn player_name(_: &SectionPlayer, at: &WizardChoicesContext<'_>) -> &'static str {
    at.playing.map_or("", |playing| at.chart.player_name(playing))
}

/// Whether the player plays in the section where a person chooses nothing for it.
fn is_in_by_energy(_: &SectionPlayer, at: &WizardChoicesContext<'_>) -> PlainValue {
    let section = at.chart.sections.get(at.place).zip(at.playing);
    section.map_or(PlainValue::Nothing, |(section, playing)| {
        PlainValue::Flag(section.is_in_by_energy(playing))
    })
}

/// The choices of a section's players, each at its place in the band, the drummer's after them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SectionPlayers {
    chosen: Vec<SectionPlayer>,
}

impl SectionPlayers {
    /// The choices of players who are switched on, off, or left to the Energy.
    pub(crate) fn new(plays: &[Option<bool>]) -> SectionPlayers {
        let player = |plays: &Option<bool>| {
            let mut player = SectionPlayer::default();
            player.put(&PLAYS, *plays);
            player
        };
        SectionPlayers { chosen: plays.iter().map(player).collect() }
    }

    /// The choice for the player at a place; one that chooses nothing where a person chose none.
    pub(crate) fn at(&self, place: usize) -> SectionPlayer {
        self.chosen.get(place).cloned().unwrap_or_default()
    }

    /// The choice for the player at a place, to change.
    pub(crate) fn at_mut(&mut self, place: usize) -> &mut SectionPlayer {
        if place >= self.chosen.len() {
            self.chosen.resize(place + 1, SectionPlayer::default());
        }
        &mut self.chosen[place]
    }

    /// Whether each player is switched on or off.
    pub(crate) fn plays(&self) -> Vec<Option<bool>> {
        self.chosen.iter().map(|player| player.own(&PLAYS)).collect()
    }
}

impl Chart {
    /// The player at a place among a section's switches: one of the band, else the drummer.
    pub(crate) fn section_player(&self, place: usize) -> RhythmPlayer {
        match place < self.band.len() {
            true => RhythmPlayer::Member(place),
            false => RhythmPlayer::Drummer,
        }
    }
}
