// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Who plays in each section of a made song, read from its scenes: a long intro brings its rhythm section in a phrase
//! each, in the order chosen; no more than two players come in at once; and a section under the Energy of the whole band
//! has a player out or waiting.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::clip::PATTERNS;
use llamatron_model::objects::pattern::{Pattern, STEP_SIZE};
use llamatron_model::objects::song::constants::genres::FUNK;
use llamatron_song_writing::chart::{Section, SectionKind};
use llamatron_song_writing::choices::{WizardChoices, ENTRY_ORDER};
use llamatron_song_writing::entries::EntryOrder;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_TUNE_TRACK,
};

use super::made_song::MadeSong;

const SEEDS: std::ops::Range<i64> = 1..61;
const SEED: i64 = 1;
/// The bars of a phrase, and the bar each player of the rhythm section comes in at when each has a phrase of its own.
const PHRASE_BARS: i128 = 4;
const A_PHRASE_EACH: [Option<i128>; 3] = [Some(0), Some(PHRASE_BARS), Some(2 * PHRASE_BARS)];
/// The Energy from which the whole band may play.
const WHOLE_BAND_ENERGY: i64 = 8;
const MOST_NEW_PLAYERS: usize = 2;

/// The whole notes a pattern lasts before its first sound, or all of it where it has none; and whether it has one.
fn before_its_sound(pattern: &Pattern) -> (Rational, bool) {
    let steps = usize::try_from(pattern.step_count()).unwrap_or(0);
    let first = (0..steps).find(|step| pattern.has_sound(*step));
    let silent = first.unwrap_or(steps) as i128;
    (Rational::whole(silent) * pattern.get(&STEP_SIZE), first.is_some())
}

/// The bar of a scene a track first sounds in, counted from 0; None where it is silent throughout.
fn first_bar(made: &MadeSong, scene: usize, track: &str) -> Option<i128> {
    let scenes = made.scenes();
    let clip = scenes[scene].clip_slot(made.track(track)?)?;
    let mut silent = Rational::whole(0);
    for name in clip.get(&PATTERNS) {
        let (length, has_sound) = before_its_sound(made.set().pattern(&name)?);
        silent = silent + length;
        if has_sound {
            return Some(silent.floor());
        }
    }
    None
}

/// The tracks of a song by player: each player of the band's one, and the drummer's together.
fn players(made: &MadeSong) -> Vec<Vec<String>> {
    let song = made.song();
    let names = song.track_ids().into_iter().map(|id| song.track_name(id));
    let is_a_players =
        |name: &String| ![MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_TUNE_TRACK].contains(&name.as_str());
    let of_band = |name: &String| made.chart.band.iter().any(|player| player.style.track == name);
    let (band, drums): (Vec<String>, Vec<String>) = names.filter(is_a_players).partition(of_band);
    band.into_iter().map(|track| vec![track]).chain([drums]).collect()
}

/// The bar each player comes in at in a scene; None for one that is out.
fn entries(made: &MadeSong, scene: usize) -> Vec<Option<i128>> {
    let first =
        |tracks: Vec<String>| tracks.iter().filter_map(|track| first_bar(made, scene, track)).min();
    players(made).into_iter().map(first).collect()
}

#[test]
fn a_funk_intro_has_the_drums_alone_then_the_bass_then_the_guitar_four_bars_each() {
    let funk = SUBGENRES.iter().find(|style| style.name == FUNK).expect("the wizard writes funk");
    let mut choices = WizardChoices::new(funk, SEED);
    choices.set(&ENTRY_ORDER, Some(EntryOrder::DrumsBassChords)).expect("an order");
    let made = MadeSong::from_choices(&choices);
    assert_eq!(made.chart.sections[0].part, SectionKind::Intro);
    let rhythm_section = |made: &MadeSong| {
        let drums = entries(made, 0).last().copied().flatten();
        let [bass, guitar] =
            [MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK].map(|track| first_bar(made, 0, track));
        [drums, bass, guitar]
    };
    assert_eq!(rhythm_section(&made), A_PHRASE_EACH);

    choices.set(&ENTRY_ORDER, Some(EntryOrder::BassDrumsChords)).expect("an order");
    let made = MadeSong::from_choices(&choices);
    let [drums, bass, guitar] = rhythm_section(&made);
    assert_eq!([bass, drums, guitar], A_PHRASE_EACH, "the order chosen");
}

/// Whether a section is one the whole band may start together: at its Energy, or so short that nobody can wait.
fn may_have_everyone(section: &Section) -> bool {
    section.energy >= WHOLE_BAND_ENERGY
        || section.part == SectionKind::Ending
        || section.bars() as i128 <= PHRASE_BARS
}

/// Sixty songs of every style, each named.
fn songs() -> impl Iterator<Item = (String, MadeSong)> {
    let song = |style: &'static Subgenre, seed| {
        (format!("{}, seed {seed}", style.name), MadeSong::of(style, seed))
    };
    SUBGENRES.iter().flat_map(move |style| SEEDS.map(move |seed| song(style, seed)))
}

#[test]
fn a_section_under_the_whole_bands_energy_has_a_player_out_or_waiting_in_every_style() {
    for (name, made) in songs() {
        for (place, section) in made.chart.sections.iter().enumerate() {
            let entries = entries(&made, place);
            let is_whole = entries.iter().all(|entry| *entry == Some(0));
            let may_be_whole = may_have_everyone(section);
            assert!(!is_whole || may_be_whole, "{name}, section {place}: {entries:?}");
        }
    }
}

#[test]
fn at_most_two_players_come_in_together_in_every_style() {
    for (name, made) in songs() {
        let mut before = vec![None; players(&made).len()];
        for place in 0..made.chart.sections.len() {
            let now = entries(&made, place);
            let is_new = |player: &usize| before[*player].is_none() && now[*player] == Some(0);
            let new = (0..now.len()).filter(is_new).count();
            assert!(new <= MOST_NEW_PLAYERS, "{name}, section {place}: {before:?} then {now:?}");
            before = now;
        }
    }
}
