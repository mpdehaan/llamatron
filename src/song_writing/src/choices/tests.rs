// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The wizard's choices as their objects hold them: a value past a setting's limits is refused and the choice stays as
//! it was; a choice left out again gives the song back to the subgenre; another subgenre or genre starts every choice
//! again; and a section of a form holds its kind and bars.

use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::schema::tables::constants::genres::{ARENA_ROCK, ROCK};

use super::*;
use crate::chart::Chart;
use crate::form::section;
use crate::genres::presets_of;

const SEED: i64 = 3;
const CHOSEN_TEMPO: i64 = 100;
const VERSE_BARS: usize = 8;

fn arena_rock() -> WizardChoices {
    WizardChoices::new(presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock"), SEED)
}

#[test]
fn a_tempo_past_its_limits_is_refused_and_the_tempo_chosen_stays() {
    let mut choices = arena_rock();
    assert!(choices.set(&TEMPO, Some(CHOSEN_TEMPO)).is_ok());
    assert!(choices.set(&TEMPO, Some(MAX_TEMPO + 1)).is_err());
    assert!(choices.set(&TEMPO, Some(MIN_TEMPO - 1)).is_err());
    assert_eq!(choices.own(&TEMPO), Some(CHOSEN_TEMPO));
    assert_eq!(Chart::write(&choices).frame.tempo, CHOSEN_TEMPO);
}

#[test]
fn a_choice_left_out_again_gives_the_song_back_to_the_subgenre() {
    let drawn = Chart::write(&arena_rock()).frame.tempo;
    let mut choices = arena_rock();
    assert!(choices.set(&TEMPO, Some(CHOSEN_TEMPO)).is_ok());
    assert!(choices.set(&TEMPO, None).is_ok());
    assert_eq!(choices.own(&TEMPO), None);
    assert_eq!(Chart::write(&choices).frame.tempo, drawn);
}

/// Stores a value through the song's row of a setting, as a page does.
fn stored_through_row(choices: &mut WizardChoices, setting: SettingId, value: &PlainValue) {
    let layout = <WizardChoices as HasLayout<WizardChoicesContext<'_>>>::layout();
    let row = layout.row(setting).expect("the song's row of the setting");
    row.value.store(choices, value).expect("a value the row takes");
}

#[test]
fn choosing_another_subgenre_starts_every_other_choice_again_under_the_same_seed() {
    let mut choices = arena_rock();
    assert!(choices.set(&TEMPO, Some(CHOSEN_TEMPO)).is_ok());
    let other = SUBGENRES.iter().find(|each| each.genre == ROCK && each.name != ARENA_ROCK);
    let other = other.expect("rock has another subgenre");
    stored_through_row(&mut choices, SUBGENRE.id(), &PlainValue::Text(other.name.to_string()));
    assert_eq!(choices.subgenre().name, other.name);
    assert_eq!(choices.own(&TEMPO), None);
    assert_eq!(choices.seed(), SEED);
}

#[test]
fn the_genre_left_out_gives_the_first_genres_first_subgenre() {
    let mut choices = arena_rock();
    stored_through_row(&mut choices, GENRE.id(), &PlainValue::Nothing);
    assert_eq!(choices.subgenre().name, SUBGENRES[0].name);
}

#[test]
fn a_section_of_a_form_holds_its_kind_and_bars() {
    let verse = section(SectionKind::Verse, VERSE_BARS);
    let own = ChosenSection::of_form(verse);
    assert_eq!(own.section(), verse);
}
