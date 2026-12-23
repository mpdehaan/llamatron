// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The wizard's choices as their objects hold them: a value past a setting's limits is refused and the choice stays as
//! it was; a choice left out again gives the song back to the subgenre; another subgenre or genre starts every choice
//! again; and a section of a form holds its kind and bars.

use std::collections::BTreeSet;

use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_music_theory::numeral::{Numeral, FLAT_VII};

use super::*;
use crate::chart::{Chart, Section};
use crate::form::section;
use crate::genres::presets_of;

const SEED: i64 = 3;
const CHOSEN_TEMPO: i64 = 100;
const VERSE_BARS: usize = 8;
/// The openings of the wizard compared with each other.
const OPENINGS: i64 = 20;
/// The chord a person picks for each bar of the chorus.
const PICKED: Numeral = FLAT_VII;
/// The text of a tune of no notes.
const NO_NOTES: &str = "[]";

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
    let row = layout.into_setting(setting).expect("the song's row of the setting");
    row.value().store(choices, value).expect("a value the row takes");
}

#[test]
fn choosing_another_subgenre_starts_every_other_choice_again_with_other_tunes() {
    let mut choices = arena_rock();
    assert!(choices.set(&TEMPO, Some(CHOSEN_TEMPO)).is_ok());
    let other = SUBGENRES.iter().find(|each| each.genre == ROCK && each.name != ARENA_ROCK);
    let other = other.expect("rock has another subgenre");
    stored_through_row(&mut choices, SUBGENRE.id(), &PlainValue::Text(other.name.to_string()));
    assert_eq!(choices.subgenre().name, other.name);
    assert_eq!(choices.own(&TEMPO), None);
    assert_eq!(choices.seeds().settings, SEED);
    assert_ne!(choices.seeds().tunes, SEED);
}

#[test]
fn the_genre_left_out_gives_the_first_genres_first_subgenre() {
    let mut choices = arena_rock();
    stored_through_row(&mut choices, GENRE.id(), &PlainValue::Nothing);
    assert_eq!(choices.subgenre().name, SUBGENRES[0].name);
}

/// The songs of a subgenre at the first openings of the wizard on one set: the same settings, other tunes.
fn opened(subgenre: &'static Subgenre) -> impl Iterator<Item = Chart> {
    (1..=OPENINGS).map(move |tunes| {
        Chart::write(&WizardChoices::from_seeds(subgenre, SongSeeds { settings: SEED, tunes }))
    })
}

/// What a kind of section first plays in a song, as text; none where the song has no such section.
fn first_of(chart: &Chart, part: SectionKind, read: fn(&Section) -> String) -> Option<String> {
    chart.sections.iter().find(|section| section.part == part).map(read)
}

/// How many different texts there are.
fn count_different(texts: impl Iterator<Item = Option<String>>) -> usize {
    texts.flatten().collect::<BTreeSet<_>>().len()
}

/// Whether the subgenre's file states several chord progressions for the chorus in each scale of its songs.
fn has_several_chorus_chords(subgenre: &'static Subgenre) -> bool {
    subgenre.harmony.entries().iter().all(|scale| scale.value.chorus.entries().len() > 1)
}

#[test]
fn the_openings_of_a_subgenre_have_other_hooks_verses_and_chorus_chords_and_the_same_settings() {
    for subgenre in SUBGENRES {
        let name = subgenre.name;
        let songs: Vec<Chart> = opened(subgenre).collect();
        let tune = |section: &Section| format!("{:?}", section.tune);
        let chords = |section: &Section| format!("{:?}", section.chords);
        let hooks = count_different(songs.iter().map(|song| Some(format!("{:?}", song.hook))));
        assert!(hooks > 1, "{name}: one hook in every song");
        let verses = songs.iter().map(|song| first_of(song, SectionKind::Verse, tune));
        assert_ne!(count_different(verses), 1, "{name}: one verse in every song");
        let choruses = songs.iter().map(|song| first_of(song, SectionKind::Chorus, chords));
        let is_one = has_several_chorus_chords(subgenre) && count_different(choruses) == 1;
        assert!(!is_one, "{name}: one progression in every chorus");
        let settings = songs.iter().map(|song| {
            let parts: Vec<_> = song.sections.iter().map(|each| (each.part, each.bars())).collect();
            Some(format!(
                "{:?} {:?} {:?} {parts:?}",
                song.frame, song.song_type, song.subgenre_draws
            ))
        });
        assert_eq!(count_different(settings), 1, "{name}: other settings at another opening");
    }
}

#[test]
fn no_two_subgenres_chosen_in_turn_have_the_same_hook_or_chorus() {
    let mut choices = arena_rock();
    let mut heard: Vec<(&str, String)> = Vec::new();
    for subgenre in SUBGENRES {
        choices.set_genre(Some(subgenre.genre)).expect("the genre is offered");
        choices.set_subgenre(Some(subgenre.name.to_string())).expect("the subgenre is offered");
        let chart = Chart::write(&choices);
        let hook = format!("{:?}", chart.hook.notes);
        let chorus = first_of(&chart, SectionKind::Chorus, |section| format!("{:?}", section.tune));
        for tune in chorus.into_iter().chain([hook]).filter(|tune| tune != NO_NOTES) {
            let other = heard.iter().find(|(name, had)| *name != subgenre.name && *had == tune);
            assert!(other.is_none(), "{} has a tune of {other:?}", subgenre.name);
            heard.push((subgenre.name, tune));
        }
    }
}

#[test]
fn chords_a_person_picked_stay_at_another_take_and_under_other_tunes() {
    let mut choices = arena_rock();
    for bar in 0..VERSE_BARS {
        choices.set_chord(SectionKind::Chorus, bar, BarChord::of(PICKED)).expect("a bar's chord");
    }
    for tunes in 1..=OPENINGS {
        choices.seeds = SongSeeds { tunes, ..choices.seeds };
        choices.composition_mut().draw_another_take(TuneNode::Chorus);
        let chart = Chart::write(&choices);
        let chorus = chart.sections.iter().find(|section| section.part == SectionKind::Chorus);
        assert!(chorus.is_some_and(|section| section.chords.iter().all(|chord| *chord == PICKED)));
    }
}

#[test]
fn a_section_of_a_form_holds_its_kind_and_bars() {
    let verse = section(SectionKind::Verse, VERSE_BARS);
    let own = ChosenSection::of_form(verse);
    assert_eq!(own.section(), verse);
}
