// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A mixer's page as a person uses it: it opens on its Output; a click on a tile opens its settings under the tiles,
//! Output's with Mute and Plays on a submixer and without them on the master; and Output shows the spectrum of what the
//! mixer sends out, none while it is muted.

use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{MSG_MASTER_LABEL, MSG_MUTE_LABEL};
use llamatron_strings::synths::{MSG_OUTPUT_TAB, MSG_PLAYS_LABEL, MSG_VOLUME_LABEL};

use super::choose;
use super::effect_slots::{choose_effect, every_effect};
use super::output_spectrum::{is_any_over_foot, wait_for_reading};
use crate::lights::UiOutputReading;
use crate::testing::live_pages::on_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// What a mixer's Character acts by.
const AMOUNT: &str = "Amount";
/// The effect the tests choose, and the slot, by its number from 1.
const CHORUS: &str = "Chorus";
const SLOT: usize = 2;

/// The master's page, opened by its row of the sidebar.
pub(super) fn on_master() -> UiDescriptionReader {
    let mut reader = on_first_mixer();
    assert!(reader.click(MSG_MASTER_LABEL, UiClickCount::Single), "the sidebar lists the master");
    reader
}

/// The tab of a mixer's tile clicked, by its title.
fn open_tile(reader: &mut UiDescriptionReader, title: &str) {
    assert!(reader.click(title, UiClickCount::Single), "the page has a tile {title}");
}

/// The labels of the settings under the tiles, in order.
fn shown_labels(reader: &UiDescriptionReader) -> Vec<String> {
    let page = reader.details().expect("a mixer's page");
    page.column_fields().map(|field| field.label.clone()).collect()
}

#[test]
fn every_mixers_page_opens_on_its_output() {
    let mut reader = on_first_mixer();
    let mixers: Vec<String> = reader.sidebar().map_or_else(Vec::new, |sidebar| {
        sidebar.list.rows.iter().map(|row| row.name().to_string()).collect()
    });
    assert_eq!(mixers.last().map(String::as_str), Some(MSG_MASTER_LABEL), "the master is a mixer");
    for mixer in mixers {
        assert!(reader.click(&mixer, UiClickCount::Single), "the sidebar lists {mixer}");
        assert_eq!(reader.chosen_tab(), Some(MSG_OUTPUT_TAB), "{mixer}");
        choose_effect(&mut reader, SLOT, CHORUS);
    }
}

#[test]
fn a_click_on_a_tile_opens_its_settings_under_the_tiles() {
    let mut reader = on_first_mixer();
    open_tile(&mut reader, MSG_OUTPUT_TAB);
    let output = [MSG_VOLUME_LABEL, AMOUNT, MSG_MUTE_LABEL, MSG_PLAYS_LABEL];
    assert_eq!(shown_labels(&reader), output);
    choose_effect(&mut reader, SLOT, CHORUS);
    assert_eq!(every_effect(&reader)[SLOT - 1], CHORUS, "its tile names the effect");
    assert!(!shown_labels(&reader).contains(&MSG_PLAYS_LABEL.to_string()), "the slot's settings");

    let mut master = on_master();
    open_tile(&mut master, MSG_OUTPUT_TAB);
    let of_every_mixer = [MSG_VOLUME_LABEL, AMOUNT];
    assert_eq!(shown_labels(&master), of_every_mixer, "no Mute and no Plays");
}

/// While the song plays, Output shows the sound that goes through the mixer; muted, it shows nothing, and the sound
/// again once Mute is off. The master shows the sum of the submixers.
#[test]
fn output_shows_the_spectrum_of_what_a_mixer_sends_out_and_none_while_it_is_muted() {
    let mut reader = on_first_mixer();
    open_tile(&mut reader, MSG_OUTPUT_TAB);
    assert_eq!(reader.frame().output, None, "nothing has played");
    reader.send(choose(Command::Play));
    let is_heard =
        |reading: &UiOutputReading| reading.is_sounding && is_any_over_foot(&reading.levels);
    wait_for_reading(&mut reader, "the mixer's sound", is_heard);
    for is_muted in [true, false] {
        assert!(reader.move_to(MSG_MUTE_LABEL));
        reader.press(Key::Space);
        match is_muted {
            true => assert_eq!(reader.frame().output, None, "a muted mixer sends out nothing"),
            false => drop(wait_for_reading(&mut reader, "the sound again", is_heard)),
        }
    }
    assert!(reader.click(MSG_MASTER_LABEL, UiClickCount::Single));
    wait_for_reading(&mut reader, "the master's sound", is_heard);
}
