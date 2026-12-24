// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A few words beside each choice in an open list of a generator's setting, that say what the choice does: every
//! generator's Restart, Gives way of a Musician and of a song wizard's player, and a Chords' Mode.

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::musician::{
    MSG_GIVES_WAY_LABEL, MSG_NONE_SAID, MSG_OFTEN_SAID, MSG_PLAYS_IN_THE_GAPS_SAID, MSG_SOME_SAID,
    MSG_TUNE_FROM_LABEL,
};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::{accompaniment, chords};
use llamatron_strings::labels::{
    MSG_EVERY_CLIP_RESTART, MSG_EVERY_CLIP_RESTART_SAID, MSG_ON_NEW_SCENE_RESTART,
    MSG_ON_NEW_SCENE_RESTART_SAID, MSG_RESTART_LABEL, MSG_WHOLE_SONG_RESTART,
    MSG_WHOLE_SONG_RESTART_SAID, MSG_WIZARD_BAND_TAB,
};

use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::reader_on_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::band_tab::{go_to, GUITAR};
use crate::window::tests::song_wizard::{open_wizard, show_tab};

/// Each choice of a Restart, and what the list says beside it.
const RESTARTS: [[&str; 2]; 3] = [
    [MSG_EVERY_CLIP_RESTART, MSG_EVERY_CLIP_RESTART_SAID],
    [MSG_ON_NEW_SCENE_RESTART, MSG_ON_NEW_SCENE_RESTART_SAID],
    [MSG_WHOLE_SONG_RESTART, MSG_WHOLE_SONG_RESTART_SAID],
];
/// The generators that start over, an Accompaniment in guitar mode.
const RESTARTING: [&str; 6] = [
    generators::ACCOMPANIMENT,
    generators::ARP,
    generators::CHORDS,
    generators::HOCKET,
    generators::SHAPES,
    generators::TIMING,
];
/// Each choice of a Musician's Gives way, and what the list says beside it.
const GIVING_WAY: [[&str; 2]; 4] = [
    [generators::NONE, MSG_NONE_SAID],
    [generators::SOME, MSG_SOME_SAID],
    [generators::OFTEN, MSG_OFTEN_SAID],
    [generators::PLAYS_IN_THE_GAPS, MSG_PLAYS_IN_THE_GAPS_SAID],
];
/// Each mode of a Chords in its list's order, and what the list says beside it.
const CHORDS_MODES: [[&str; 2]; 4] = [
    [chords::MSG_AUTOCHORD_NAME, chords::MSG_AUTOCHORD_INFO],
    [chords::MSG_FOLLOW_PROGRESSION_NAME, chords::MSG_FOLLOW_PROGRESSION_INFO],
    [chords::MSG_PROGRESSION_NAME, chords::MSG_PROGRESSION_INFO],
    [chords::MSG_VOICING_NAME, chords::MSG_VOICING_INFO],
];

/// The open list of a field, each row by its choice and the words beside it.
fn opened_list(reader: &mut UiDescriptionReader, label: &str) -> Vec<Vec<String>> {
    assert!(reader.click(label, UiClickCount::Single), "{label} opens its list");
    reader.subwindow_cells()
}

/// Every generator that starts over says beside each choice of its Restart when it does.
#[test]
fn every_restart_list_says_when_the_generator_starts_over() {
    let mut restarting = Vec::new();
    for entry in GENERATOR_REGISTRY {
        let mut reader = reader_on_generator(entry.name);
        if entry.name == generators::ACCOMPANIMENT {
            opened_list(&mut reader, accompaniment::MSG_MODE_LABEL);
            assert!(reader.click_subwindow_row(accompaniment::MSG_GUITAR));
        }
        if reader.field(MSG_RESTART_LABEL).is_some() {
            assert_eq!(opened_list(&mut reader, MSG_RESTART_LABEL), RESTARTS, "{}", entry.name);
            restarting.push(entry.name);
        }
    }
    restarting.sort_unstable();
    assert_eq!(restarting, RESTARTING);
}

/// A Musician that hears a tune says beside each choice of Gives way what it plays under the tune, and a choice picked
/// from the list is the field's value without those words.
#[test]
fn a_musicians_gives_way_list_says_what_each_choice_plays() {
    let mut reader = reader_on_generator(generators::MUSICIAN);
    opened_list(&mut reader, MSG_TUNE_FROM_LABEL);
    assert!(reader.click_subwindow_row(TEST_TRACK));
    assert_eq!(opened_list(&mut reader, MSG_GIVES_WAY_LABEL), GIVING_WAY);
    assert!(reader.click_subwindow_row(generators::OFTEN));
    let shown = reader.field(MSG_GIVES_WAY_LABEL).map(|field| field.value_text.clone());
    assert_eq!(shown.as_deref(), Some(generators::OFTEN));
}

/// Gives way of a player on the song wizard's Band tab says beside each choice what a Musician's says.
#[test]
fn a_wizard_players_gives_way_list_says_what_a_musicians_says() {
    let mut reader = open_wizard();
    show_tab(&mut reader, MSG_WIZARD_BAND_TAB);
    go_to(&mut reader, GUITAR, MSG_GIVES_WAY_LABEL);
    assert_eq!(opened_list(&mut reader, MSG_GIVES_WAY_LABEL), GIVING_WAY);
}

/// A Chords' Mode says beside each mode what its page says once the mode is chosen.
#[test]
fn a_chords_mode_list_says_what_each_mode_does() {
    let mut reader = reader_on_generator(generators::CHORDS);
    assert_eq!(opened_list(&mut reader, chords::MSG_MODE_LABEL), CHORDS_MODES);
}
