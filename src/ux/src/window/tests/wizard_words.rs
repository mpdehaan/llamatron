// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices the song wizard's lists offer in every style: each choice once, and more than one in a player's panel.

use std::collections::BTreeSet;

use llamatron_model::commands::command::Command;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_strings::labels;

use crate::description::details::UiFieldControl;
use crate::testing::UiDescriptionReader;
use crate::window::tests::choose;
use crate::window::tests::song_wizard::{open_picker, show_tab, value, TABS};

/// The fewest choices a list of a tab offers, and a list of a player's panel.
const LEAST_CHOICES: usize = 1;
const LEAST_PLAYER_CHOICES: usize = 2;

/// A style chosen on the Genre tab.
fn choose_style(reader: &mut UiDescriptionReader, style: &Subgenre) {
    show_tab(reader, labels::MSG_WIZARD_GENRE_TAB);
    for (label, name) in
        [(labels::MSG_GENRE_LABEL, style.genre), (labels::MSG_SUBGENRE_LABEL, style.name)]
    {
        if !value(reader, label).starts_with(name) {
            open_picker(reader, label);
            assert!(reader.click_subwindow_row(name), "{label} offers {name}");
        }
    }
}

/// Each list of the tab shown offers each choice, by its name and the words beside it, once, and at least so many of
/// them.
fn assert_lists_offer(reader: &UiDescriptionReader, least: usize, place: &str) {
    for field in reader.details().into_iter().flat_map(|page| page.fields()) {
        let UiFieldControl::Choice { choices: Some(shown) } = &field.control else {
            continue;
        };
        let offered: Vec<(&String, &Option<String>)> =
            shown.choices.iter().map(|choice| (&choice.name, &choice.description)).collect();
        assert!(offered.len() >= least, "{place}, {}: {offered:?}", field.label);
        let different: BTreeSet<_> = offered.iter().collect();
        assert_eq!(different.len(), offered.len(), "{place}, {}: {offered:?}", field.label);
    }
}

/// In every style of every genre, each list of the wizard offers each choice once, and each list of a player's panel
/// more than one choice.
#[test]
fn every_list_offers_each_choice_once_and_a_players_more_than_one_in_every_style() {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::SongWizard));
    for style in SUBGENRES {
        choose_style(&mut reader, style);
        for title in TABS {
            show_tab(&mut reader, title);
            assert_lists_offer(&reader, LEAST_CHOICES, &format!("{}, {title}", style.name));
        }
        show_tab(&mut reader, labels::MSG_WIZARD_BAND_TAB);
        let items = reader.tab_items();
        let (band, players) = items.split_first().expect("the list starts with the band");
        assert_eq!(band, labels::MSG_WIZARD_BAND_HEADING);
        for player in players {
            assert!(reader.click_tab_item(player), "{player}");
            assert_lists_offer(&reader, LEAST_PLAYER_CHOICES, &format!("{}, {player}", style.name));
        }
    }
}
