// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose for one row of a player's or the drummer's traits: the trait and the exact rhythm that plays it,
//! each left out where the row it follows, or the subgenre, gives it; and those choices of every row of a player.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::naming::name_order;
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::choices::WizardChoicesContext;
use crate::constants::tabs::BAND_TAB;
use crate::constants::wizard::ChoiceWord;
use crate::grid::RhythmGrid;
use crate::traits::lists::{RHYTHMS, TRAITS};
use crate::traits::rhythm::Rhythm;
use crate::traits::{Trait, TraitRow};

/// The trait the row plays, by its key.
pub static TRAIT: Setting<TypedTextKind> =
    Setting::optional(ChoiceWord::TRAIT, labels::MSG_WIZARD_PART_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// The exact rhythm that plays the trait, by its key.
pub static RHYTHM: Setting<TypedTextKind> =
    Setting::optional(ChoiceWord::RHYTHM, labels::MSG_WIZARD_RHYTHM_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);

/// A person's choice for one row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraitChoice {
    settings: Settings,
}

impl HasSettings for TraitChoice {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for TraitChoice {
    fn of(settings: Settings) -> TraitChoice {
        TraitChoice { settings }
    }

    /// The trait's field under the row's own label, its rhythm's beside it where some trait of the row has several.
    fn layout() -> ObjectLayout<TraitChoice, WizardChoicesContext<'a>> {
        let mut entries = trait_entries();
        entries.extend(rhythm_entries());
        ObjectLayout::filed(entries).tab(BAND_TAB, vec![(None, vec![TRAIT.id()])])
    }
}

/// The trait: the followed row's where left out, else the subgenre's.
fn trait_entries<'a>() -> Vec<ObjectSetting<TraitChoice, WizardChoicesContext<'a>>> {
    let entry = ObjectSetting::with_access(&TRAIT, trait_access)
        .labeled_by(row_label)
        .offering(row_traits)
        .in_offered_order()
        .unavailable(traits_of_another_grid)
        .refusing(trait_refusal)
        .inherited_from_row(|_, at| at.followed_word(at.unchosen()?.of.key))
        .inherited_from(InheritedFrom::Subgenre, |_, at| {
            at.unchosen().map_or(PlainValue::Nothing, |rhythm| word(rhythm.of.key))
        })
        .list_titled_by(trait_list_title)
        .footnoted_by(heard_text)
        .remarked_by(|_, at| at.sections_played())
        .beside(second_field);
    vec![entry]
}

/// What a trait sounds like, under the list of traits.
fn heard_text(_: &TraitChoice, _: &WizardChoicesContext<'_>, key: &str) -> String {
    trait_of(key).map(Trait::heard_text).unwrap_or_default()
}

/// How loud a rhythm's strokes are, beside it in the list of rhythms.
fn loudness_text(_: &TraitChoice, _: &WizardChoicesContext<'_>, key: &str) -> String {
    rhythm_of(key).map(Rhythm::loudness).unwrap_or_default()
}

/// A guitar's strokes, under the list of rhythms.
fn strokes_text(_: &TraitChoice, _: &WizardChoicesContext<'_>, key: &str) -> String {
    rhythm_of(key).map(Rhythm::stroke_marks).unwrap_or_default()
}

/// The rhythm: the followed row's or the subgenre's where it is of the trait the row plays; giving it back gives back
/// the trait too, so what plays then is what the row plays where a person chooses nothing.
fn rhythm_entries<'a>() -> Vec<ObjectSetting<TraitChoice, WizardChoicesContext<'a>>> {
    let entry = ObjectSetting::with_access(&RHYTHM, rhythm_access)
        .when_in(has_rhythm_to_pick)
        .offering(trait_rhythms)
        .in_offered_order()
        .unavailable(rhythms_of_another_grid)
        .refusing(rhythm_refusal)
        .inherited_from_row(|_, at| at.followed_word(at.unchosen_of_trait()?.key))
        .inherited_from(InheritedFrom::Subgenre, |_, at| {
            at.unchosen_of_trait().map_or(PlainValue::Nothing, |rhythm| word(rhythm.key))
        })
        .defaulting_by(|_, at| at.unchosen().map_or(PlainValue::Nothing, |rhythm| word(rhythm.key)))
        .detailed_by(loudness_text)
        .list_titled_by(rhythm_list_title)
        .footnoted_by(strokes_text);
    vec![entry]
}

fn word(key: &str) -> PlainValue {
    PlainValue::Text(key.to_string())
}

/// Whether the trait the row plays has more than one rhythm.
fn has_rhythm_to_pick(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> bool {
    at.played_trait().is_some_and(Trait::has_several_rhythms)
}

/// The trait of a key.
fn trait_of(key: &str) -> Option<&'static Trait> {
    TRAITS.iter().copied().find(|each| each.key == key)
}

/// The rhythm of a key.
fn rhythm_of(key: &str) -> Option<&'static Rhythm> {
    RHYTHMS.iter().copied().find(|each| each.key == key)
}

/// The trait, a stored rhythm's where none is stored, so that a row a person changed in either reads as theirs;
/// storing one, or none, gives the rhythm up.
fn trait_access() -> ValueAccess<TraitChoice> {
    let own = |choice: &TraitChoice| {
        let of_rhythm = choice.chosen_rhythm().map(|rhythm| rhythm.of);
        choice.chosen_trait().or(of_rhythm).map_or(PlainValue::Nothing, |chosen| word(chosen.key))
    };
    let store = |choice: &mut TraitChoice, value: &PlainValue| {
        choice.unset(&RHYTHM);
        choice.set(&TRAIT, value.choice_text())
    };
    ValueAccess::plain(own, store, own)
}

/// The rhythm; storing none gives the whole row back.
fn rhythm_access() -> ValueAccess<TraitChoice> {
    let own =
        |choice: &TraitChoice| choice.own(&RHYTHM).map_or(PlainValue::Nothing, PlainValue::Text);
    let store = |choice: &mut TraitChoice, value: &PlainValue| {
        if *value == PlainValue::Nothing {
            choice.unset(&TRAIT);
        }
        choice.set(&RHYTHM, value.choice_text())
    };
    ValueAccess::plain(own, store, own)
}

/// The label of the row at its level.
fn row_label(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> &'static str {
    at.row.map_or(labels::MSG_WIZARD_PART_LABEL, |row| row.played.level.label)
}

/// Every trait of the row that some rhythm plays, by name.
fn row_traits(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let mut traits = at.row_traits();
    traits.sort_by_key(|each| name_order(each.label()));
    traits.into_iter().map(|each| LabeledChoice::word(each.key, each.label().to_string())).collect()
}

/// Every rhythm of the trait the row plays: a drum's in the order of its hits, any other by name.
fn trait_rhythms(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let mut rhythms: Vec<&Rhythm> =
        at.played_trait().into_iter().flat_map(Trait::rhythms).collect();
    rhythms.sort_by_key(|each| (each.struck_steps(), name_order(&each.text()), each.loudness()));
    rhythms.into_iter().map(|each| LabeledChoice::word(each.key, each.text())).collect()
}

fn traits_of_another_grid(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> Vec<PlainValue> {
    let traits = at.row_traits().into_iter().filter(|each| !each.fits(at.grid()));
    traits.map(|each| word(each.key)).collect()
}

fn rhythms_of_another_grid(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> Vec<PlainValue> {
    let rhythms = at.played_trait().into_iter().flat_map(Trait::rhythms);
    rhythms.filter(|each| !each.fits(at.grid())).map(|each| word(each.key)).collect()
}

/// Why a trait cannot be chosen: it is none of the row's, or only another Grid plays it.
fn trait_refusal(
    _: &TraitChoice,
    at: &WizardChoicesContext<'_>,
    value: &PlainValue,
) -> Option<Refused> {
    let key = value.choice_text()?;
    match at.row_traits().into_iter().find(|each| each.key == key) {
        Some(each) => {
            each.rhythms().next().and_then(|rhythm| at.grid_refusal(each.fits(at.grid()), rhythm))
        }
        None => Some(ValueError::wrong_kind().into()),
    }
}

/// Why a rhythm cannot be chosen: it is none of the trait's, or only another Grid plays it.
fn rhythm_refusal(
    _: &TraitChoice,
    at: &WizardChoicesContext<'_>,
    value: &PlainValue,
) -> Option<Refused> {
    let key = value.choice_text()?;
    match at.played_trait().and_then(|of| of.rhythms().find(|each| each.key == key)) {
        Some(rhythm) => at.grid_refusal(rhythm.fits(at.grid()), rhythm),
        None => Some(ValueError::wrong_kind().into()),
    }
}

/// A list's title: what is chosen, and of what.
fn list_title(label: &str, name: &str) -> String {
    named(labels::MSG_WIZARD_LIST_TITLE, &[(fill::LABEL, label.into()), (fill::NAME, name.into())])
}

fn trait_list_title(choice: &TraitChoice, at: &WizardChoicesContext<'_>) -> String {
    list_title(row_label(choice, at), at.row.map_or("", |row| at.chart.player_name(row.playing)))
}

fn rhythm_list_title(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> String {
    list_title(labels::MSG_WIZARD_RHYTHM_LABEL, at.played_trait().map_or("", Trait::label))
}

/// The rhythm's field, on the lines of a row that has a trait of several rhythms.
fn second_field(_: &TraitChoice, at: &WizardChoicesContext<'_>) -> Option<SettingId> {
    at.row_traits().into_iter().any(Trait::has_several_rhythms).then(|| RHYTHM.id())
}

impl TraitChoice {
    /// The trait a person chose; None where they chose none, or its rhythm alone.
    pub(crate) fn chosen_trait(&self) -> Option<&'static Trait> {
        trait_of(&self.own(&TRAIT)?)
    }

    /// The rhythm a person chose.
    pub(crate) fn chosen_rhythm(&self) -> Option<&'static Rhythm> {
        rhythm_of(&self.own(&RHYTHM)?)
    }

    /// The choice with the rhythm its row plays, where a person chose the trait alone.
    pub(crate) fn playing(mut self, rhythm: &'static Rhythm) -> TraitChoice {
        if self.chosen_trait().is_some() {
            // A key of the catalog is a text the setting takes, so storing it never fails.
            let _ = self.set(&RHYTHM, Some(rhythm.key.to_string()));
        }
        self
    }

    /// The choice as far as a Grid can play it: a rhythm it cannot play left out, and a trait it can play no rhythm of.
    pub(crate) fn on_grid(&self, grid: RhythmGrid) -> TraitChoice {
        let mut playable = self.clone();
        if self.chosen_rhythm().is_some_and(|rhythm| !rhythm.fits(grid)) {
            playable.unset(&RHYTHM);
        }
        if self.chosen_trait().is_some_and(|chosen| !chosen.fits(grid)) {
            playable.unset(&TRAIT);
        }
        playable
    }
}

/// A person's choices for the rows of one player, each at its row's place in the player's table of rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraitChoices {
    chosen: Vec<TraitChoice>,
}

impl TraitChoices {
    /// The choice for the row at a place; one that chooses nothing where a person chose none.
    pub(crate) fn at(&self, place: usize) -> TraitChoice {
        self.chosen.get(place).cloned().unwrap_or_default()
    }

    /// The choice for the row at a place, to change.
    pub fn at_mut(&mut self, place: usize) -> &mut TraitChoice {
        if place >= self.chosen.len() {
            self.chosen.resize(place + 1, TraitChoice::default());
        }
        &mut self.chosen[place]
    }

    /// The choices as far as a Grid can play them.
    pub(crate) fn on_grid(&self, grid: RhythmGrid) -> TraitChoices {
        TraitChoices { chosen: self.chosen.iter().map(|choice| choice.on_grid(grid)).collect() }
    }
}

impl WizardChoicesContext<'_> {
    /// The grid the song is played on.
    pub(crate) fn grid(&self) -> RhythmGrid {
        self.chart.frame.drummer.grid
    }

    fn played_rhythm(&self) -> Option<&'static Rhythm> {
        Some(self.row?.played.rhythm)
    }

    /// The trait the row plays.
    fn played_trait(&self) -> Option<&'static Trait> {
        self.played_rhythm().map(|rhythm| rhythm.of)
    }

    /// The traits of the row that some rhythm plays, in the catalog's order.
    fn row_traits(&self) -> Vec<&'static Trait> {
        let row: Option<TraitRow> = self.row.map(|row| row.played.row);
        let of_row = |each: &&&'static Trait| each.offered.is_some() && each.row() == row;
        TRAITS.iter().filter(of_row).copied().collect()
    }

    /// What the row plays where a person chooses nothing for it.
    fn unchosen(&self) -> Option<&'static Rhythm> {
        Some(self.row?.played.unchosen)
    }

    /// What the row plays where a person chooses nothing for it, where that is a rhythm of the trait it plays now.
    fn unchosen_of_trait(&self) -> Option<&'static Rhythm> {
        self.unchosen().filter(|rhythm| Some(rhythm.of) == self.played_trait())
    }

    /// A key taken from the row this one follows, with that row's label; None where it follows none.
    fn followed_word(&self, key: &str) -> Option<(&'static str, PlainValue)> {
        Some((self.row?.played.followed?, word(key)))
    }

    /// The refusal of what only another Grid plays, by a rhythm of it; None for what this Grid can.
    fn grid_refusal(&self, fits: bool, rhythm: &Rhythm) -> Option<Refused> {
        let required = rhythm.required_grid().filter(|_| !fits)?;
        Some(Refused::said(required.requirement().to_string()))
    }

    /// The sections of the song that play the row's level, or that none does; empty for a row of no levels.
    fn sections_played(&self) -> String {
        let played = self.row.and_then(|row| Some((row.playing, row.played.level.level?)));
        let Some((playing, level)) = played else { return String::new() };
        match self.chart.sections_at(playing, level) {
            sections if sections.is_empty() => labels::MSG_WIZARD_LEVEL_NOT_USED.to_string(),
            sections => listed(&sections),
        }
    }
}
