// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a style marks is played: each trait of the catalog that a style marks, and each rhythm at a level its songs
//! reach, is found in the songs the wizard makes in that style, and those that are not, with the traits no style marks,
//! are the known ones; and each rhythm of the catalog a person sets in a style of another trait is played in its place.

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::setlist::Setlist;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::style_traits::telling_traits;
use llamatron_song_writing::choices::trait_choice::{RHYTHM, TRAIT};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::testing::{asked_songs, AskedSong, MadeFrom};
use llamatron_song_writing::traits::given::{given_rhythms, GivenRhythm, RhythmPlayer};
use llamatron_song_writing::traits::lists::{RHYTHMS, TRAITS};
use llamatron_song_writing::traits::rhythm::Rhythm;
use llamatron_song_writing::traits::row_levels::{DRUMMER_ROWS, PLAYER_ROWS};
use llamatron_song_writing::traits::Trait;
use llamatron_strings::labels;
use llamatron_synthesis::dsp::threads::map_on_threads;

use super::known_faults::{assert_faults_are_known, StyleCheck};
use super::plain_traits::is_heard;

const SONG: &str = "made to hear";
/// The seed of the songs a person sets a rhythm in.
const SEED: i64 = 1;
/// What stands in the place of a style's name for a trait that no style marks.
const NO_STYLE: &str = "no style";

/// A song asked of a style, and the chart it is written from.
struct WrittenSong {
    chart: Chart,
    set: Setlist,
}

impl WrittenSong {
    fn from_asked(style: &'static Subgenre, asked: &AskedSong) -> WrittenSong {
        WrittenSong::new(&asked.choices(style).expect("a type of song the style lists"))
    }

    /// The song of some choices.
    fn new(choices: &WizardChoices) -> WrittenSong {
        let empty = Setlist::empty().expect("an empty set");
        let set = make_song(&empty, choices, SONG).expect("the made song");
        WrittenSong { chart: Chart::write(choices), set }
    }

    fn made(&self) -> MadeFrom<'_> {
        let song = self.set.song(SONG).expect("the made song in its set");
        MadeFrom { chart: &self.chart, set: &self.set, song }
    }
}

/// The songs asked of a style.
fn written_songs(style: &'static Subgenre) -> Vec<WrittenSong> {
    asked_songs(style).iter().map(|asked| WrittenSong::from_asked(style, asked)).collect()
}

/// The traits a style marks, those its rhythms play and its plain marks.
fn marked_traits(style: &'static Subgenre) -> Vec<&'static Trait> {
    let mut marked = style.traits.to_vec();
    for given in given_rhythms(style.players, &style.drums) {
        if !marked.contains(&given.rhythm.of) {
            marked.push(given.rhythm.of);
        }
    }
    marked
}

/// The traits a style marks that none of its songs plays, each with the style's name.
fn traits_not_played(style: &'static Subgenre) -> Vec<(String, String)> {
    let songs = written_songs(style);
    let given = given_rhythms(style.players, &style.drums);
    let is_played = |marked: &Trait| {
        let mut rhythms = given.iter().filter(|given| given.rhythm.of == marked);
        rhythms.any(|rhythm| songs.iter().any(|song| song.made().plays(rhythm)))
            || songs.iter().any(|song| is_heard(marked, &song.made()))
    };
    let not_played = marked_traits(style).into_iter().filter(|marked| !is_played(marked));
    not_played.map(|marked| (style.name.to_string(), marked.key.to_string())).collect()
}

/// What a rhythm a style marks is called in the table of the known faults: its player, its level and its key.
fn name_of(style: &Subgenre, given: &GivenRhythm) -> String {
    let player = match given.playing {
        RhythmPlayer::Member(place) => style.players[place].track,
        RhythmPlayer::Drummer => labels::MSG_WIZARD_DRUMS_NODE,
    };
    let level = given.level.map_or(String::new(), |level| format!(", {level:?}"));
    format!("{player}{level}, {}", given.rhythm.key)
}

/// The rhythms a style marks at a level its songs reach, that none of them plays there, each with the style's name.
fn rhythms_not_played(style: &'static Subgenre) -> Vec<(String, String)> {
    let songs = written_songs(style);
    let is_missing = |given: &GivenRhythm| {
        songs.iter().any(|song| song.made().reaches(given))
            && !songs.iter().any(|song| song.made().plays(given))
    };
    let missing = given_rhythms(style.players, &style.drums).into_iter().filter(is_missing);
    missing.map(|given| (style.name.to_string(), name_of(style, &given))).collect()
}

/// A song of a style with a rhythm set by hand in the row and at the level of one the style gives.
fn song_with(style: &'static Subgenre, given: &GivenRhythm, rhythm: &Rhythm) -> WrittenSong {
    let rows = match given.playing {
        RhythmPlayer::Member(_) => PLAYER_ROWS.as_slice(),
        RhythmPlayer::Drummer => DRUMMER_ROWS.as_slice(),
    };
    let is_its_row =
        |place: &usize| rows[*place].level == given.level && rows[*place].is_of(given.row);
    let place = (0..rows.len()).find(is_its_row).expect("the panel's row");
    let mut choices = WizardChoices::new(style, SEED);
    let choice = choices.traits_mut(given.playing).expect("the style's player").at_mut(place);
    for (setting, key) in [(&TRAIT, rhythm.of.key), (&RHYTHM, rhythm.key)] {
        choice.set(setting, Some(key.to_string())).expect("a choice of the row");
    }
    WrittenSong::new(&choices)
}

/// Whether a style's song plays a rhythm set by hand in the place of one of another trait, and that one no more.
fn is_played_instead(
    style: &'static Subgenre,
    given: &GivenRhythm,
    rhythm: &'static Rhythm,
) -> bool {
    let song = song_with(style, given, rhythm);
    let by_hand = GivenRhythm { rhythm, ..*given };
    song.made().plays(&by_hand) && !song.made().plays(given)
}

/// The key of a rhythm that a person can set in no style of another trait and hear in the place of that trait's: a
/// style whose song has no section at the level, or whose Grid cannot play the rhythm, does not count.
fn unheard_by_hand(rhythm: &'static Rhythm) -> Option<&'static str> {
    let is_of_another =
        |given: &&GivenRhythm| rhythm.of.row() == Some(given.row) && given.rhythm.of != rhythm.of;
    let is_heard_in = |style: &&'static Subgenre| {
        let given = given_rhythms(style.players, &style.drums);
        given.iter().filter(is_of_another).any(|each| is_played_instead(style, each, rhythm))
    };
    (!SUBGENRES.iter().any(is_heard_in)).then_some(rhythm.key)
}

#[test]
fn every_rhythm_set_by_hand_in_a_style_of_another_trait_is_played_there() {
    let unheard = map_on_threads(RHYTHMS, |rhythm| unheard_by_hand(rhythm));
    let unheard: Vec<&str> = unheard.into_iter().flatten().collect();
    assert!(unheard.is_empty(), "{}", unheard.join("\n"));
}

#[test]
fn every_rhythm_a_style_marks_is_played_at_its_level() {
    let faults = map_on_threads(&SUBGENRES, |style| rhythms_not_played(style));
    let found: BTreeSet<(String, String)> = faults.into_iter().flatten().collect();
    assert_faults_are_known(StyleCheck::RhythmPlayed, &found);
}

#[test]
fn every_trait_named_under_the_subgenre_is_played_in_its_songs() {
    for style in SUBGENRES {
        let not_played = traits_not_played(style);
        let named = telling_traits(style);
        assert!(!named.is_empty(), "{}", style.name);
        for (player, marked) in named {
            let is_missing = not_played.iter().any(|(_, key)| key == marked.key);
            assert!(!is_missing, "{}: {player}, {}", style.name, marked.key);
        }
    }
}

#[test]
fn every_trait_a_style_marks_is_played_in_its_songs() {
    let not_played = map_on_threads(&SUBGENRES, |style| traits_not_played(style));
    let mut found: BTreeSet<(String, String)> = not_played.into_iter().flatten().collect();
    let marked: Vec<&Trait> = SUBGENRES.iter().flat_map(|style| marked_traits(style)).collect();
    let unmarked = TRAITS.iter().filter(|each| !marked.contains(each));
    found.extend(unmarked.map(|each| (NO_STYLE.to_string(), each.key.to_string())));
    assert_faults_are_known(StyleCheck::TraitPlayed, &found);
}
