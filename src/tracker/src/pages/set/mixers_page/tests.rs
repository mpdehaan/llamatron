// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the mixers page as a person uses it, read from the drawn screen.

use llamatron_backend::parts::effects::pitch_shifter::names::DIGITIZE;
use llamatron_backend::parts::effects::pitch_shifter::texts as pitch_shifter;
use llamatron_backend::parts::effects::program_eq::texts as program_eq;
use llamatron_backend::parts::effects::texts::MSG_EFFECT_BLOCK_LABEL;
use llamatron_backend::parts::effects::tilt_eq::texts as tilt_eq;
use llamatron_backend::parts::synth::amp::texts::MSG_DRIVE;
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_PERCENT;
use llamatron_names::file_format::{MixerSetting, SongSetting};
use llamatron_names::frequency_words::HZ_75;
use llamatron_names::pairs::lookup;
use llamatron_names::{fill, keys, spec};
use llamatron_strings::{labels, marks, named, synths};

use crate::document::Document;
use crate::keybindings::{FieldPage as FieldKeys, MainPage as MainKeys};
use crate::main::tracker::Tracker;
use crate::playback::sound_spec::{mixers_spec, FluidChannels};
use crate::screen::drawing::BoxCharacters;
use crate::testing::screen_reader::{go_to, press, press_until_visible, turn_to_tab, Screen};

/// The scenario: a new set, its mixers left plain, with the mixers page opened from the main page.
fn on_a_new_sets_mixers() -> Tracker {
    let mut tracker = Tracker::new(Document::new_set().expect("a new set"));
    press(&mut tracker, &MainKeys::MIXERS);
    tracker
}

fn mixer_tab(number: usize) -> String {
    named(synths::MSG_MIXER_TAB, &[(fill::NUMBER, number.into())])
}

/// A setting of a submixer, counted from 0, as the song stores it.
fn stored_setting(tracker: &Tracker, index: usize, setting: &str) -> Option<Data> {
    let song = tracker.app.document.song();
    let mixers = song.stored_value(SongSetting::MIXERS)?.as_list()?;
    mixers.get(index)?.get(setting).cloned()
}

#[test]
fn a_submixers_volume_and_character_are_set_on_its_tab_and_the_song_keeps_them() {
    let mut tracker = on_a_new_sets_mixers();
    let second = 2;
    let second_index = second - 1;
    turn_to_tab(&mut tracker, keys::PAGEDOWN, &mixer_tab(second));
    go_to(&mut tracker, &[synths::MSG_VOLUME_LABEL]);
    press(&mut tracker, &FieldKeys::LESS);
    let stepped_down = MAX_PERCENT - 1;
    let volume = stored_setting(&tracker, second_index, MixerSetting::VOLUME);
    assert_eq!(
        volume.and_then(|volume| volume.as_i64()),
        Some(stepped_down)
    );
    assert!(!Screen::of(&tracker).shows(MSG_DRIVE), "Clean has no Drive");
    go_to(&mut tracker, &[synths::MSG_CHARACTER_LABEL]);
    press(&mut tracker, &FieldKeys::MORE);
    let character = stored_setting(&tracker, second_index, MixerSetting::CHARACTER);
    let kind = character.and_then(|character| character.get(spec::TYPE).cloned());
    assert!(kind.is_some_and(|kind| kind.as_str() != Some(spec::CLEAN)));
    assert!(
        Screen::of(&tracker).shows(MSG_DRIVE),
        "the next Character drives"
    );
    assert!(stored_setting(&tracker, 0, MixerSetting::VOLUME).is_none());
}

#[test]
fn a_muted_submixer_is_kept_by_the_song_and_sent_silent_whatever_its_volume() {
    let mut tracker = on_a_new_sets_mixers();
    let third = 3;
    let third_index = third - 1;
    turn_to_tab(&mut tracker, keys::PAGEDOWN, &mixer_tab(third));
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    press(&mut tracker, &FieldKeys::TOGGLE);
    let muted = stored_setting(&tracker, third_index, MixerSetting::MUTE);
    assert!(muted.is_some_and(|muted| muted.is_true()));
    let sent = mixers_spec(tracker.app.document.song(), &FluidChannels::default());
    let submixers = sent
        .get(spec::MIXERS)
        .and_then(Data::as_list)
        .expect("the submixers");
    let silent = Some(0.0);
    assert_eq!(
        submixers[third_index]
            .get(spec::VOLUME)
            .and_then(Data::as_f64),
        silent
    );
    assert_ne!(
        submixers[0].get(spec::VOLUME).and_then(Data::as_f64),
        silent,
        "the others still play"
    );
}

/// The two ends of a gauge's bar, as the gauge template draws them.
const GAUGE_START: &str = "▕";
const GAUGE_END: &str = "▏";

/// Where a row's gauge stands: how far its bar starts from the edge of what holds it, the edges counted from the left,
/// and how wide the bar is, in cells.
fn gauge_place(row: &str, edges_before: usize) -> (usize, usize) {
    let cells: Vec<String> = row.chars().map(String::from).collect();
    let place_of = |wanted: &str| cells.iter().position(|cell| cell == wanted);
    let edges: Vec<usize> = (0..cells.len())
        .filter(|place| cells[*place] == BoxCharacters::BAR)
        .collect();
    let edge = edges[edges_before - 1];
    let start = place_of(GAUGE_START).expect("a gauge");
    let end = place_of(GAUGE_END).expect("its end");
    (start - edge, end - start)
}

#[test]
fn every_gauge_of_a_mixers_tab_is_one_width_and_its_values_start_alike_in_and_out_of_its_boxes() {
    let mut tracker = on_a_new_sets_mixers();
    turn_to_tab(&mut tracker, keys::PAGEDOWN, &mixer_tab(1));
    let first_slot = named(MSG_EFFECT_BLOCK_LABEL, &[(fill::NUMBER, 1.into())]);
    go_to(&mut tracker, &[&first_slot]);
    press_until_visible(&mut tracker, keys::RIGHT_BRACKET, tilt_eq::MSG_NAME_SHOWN);
    let screen = Screen::of(&tracker);
    let in_the_tab = screen.row_with(synths::MSG_VOLUME_LABEL).expect("Volume");
    let bars_of_a_boxed_row = 4;
    let in_a_box = screen
        .lines()
        .iter()
        .find(|row| {
            row.contains(GAUGE_START)
                && row.matches(BoxCharacters::BAR).count() >= bars_of_a_boxed_row
        })
        .expect("a gauge of the effect's");
    let (tab_edge, box_edge) = (1, 2);
    assert_eq!(
        gauge_place(in_the_tab, tab_edge),
        gauge_place(in_a_box, box_edge),
        "{in_the_tab}\n{in_a_box}"
    );
}

/// The Program EQ's box: its LOW and HIGH headings side by side on the line under its choice, and each column's Freq
/// beside the other's on the line under them.
/// A mixer hears no notes and no single scale, so its Pitch Shifter shows Steps and Chord empty, leaves out Climb and
/// Digitize, and starts its grains at 75 Hz.
#[test]
fn a_mixers_pitch_shifter_offers_only_what_needs_no_notes() {
    let mut tracker = on_a_new_sets_mixers();
    let (width, height) = (100, 40);
    tracker.resize(width, height);
    turn_to_tab(&mut tracker, keys::PAGEDOWN, &mixer_tab(1));
    let first_slot = named(MSG_EFFECT_BLOCK_LABEL, &[(fill::NUMBER, 1.into())]);
    go_to(&mut tracker, &[&first_slot]);
    press_until_visible(
        &mut tracker,
        keys::RIGHT_BRACKET,
        pitch_shifter::MSG_NAME_SHOWN,
    );
    let screen = Screen::of(&tracker);
    for empty in [
        pitch_shifter::MSG_STEPS_SHOWN,
        pitch_shifter::MSG_CHORD_SHOWN,
    ] {
        let row = screen.row_with(empty).expect("the setting's row");
        assert!(row.contains(marks::MSG_BLOCKED_CELL), "{row}");
    }
    let grain_rate = screen
        .row_with(pitch_shifter::MSG_GRAIN_RATE_SHOWN)
        .expect("Grain rate");
    let unfollowed = lookup(pitch_shifter::MSG_GRAIN_RATE_NAMES, &HZ_75).expect("75 Hz's name");
    assert!(grain_rate.contains(unfollowed), "{grain_rate}");
    assert!(!screen.shows(pitch_shifter::MSG_CLIMB_SHOWN));
    go_to(&mut tracker, &[pitch_shifter::MSG_MODE_SHOWN]);
    let modes = pitch_shifter::MSG_MODE_NAMES.len();
    let digitize = lookup(pitch_shifter::MSG_MODE_NAMES, &DIGITIZE).expect("Digitize's name");
    for _ in 0..modes {
        press(&mut tracker, &FieldKeys::MORE);
        assert!(
            !Screen::of(&tracker).shows(digitize),
            "Digitize is left out"
        );
    }
}

#[test]
fn the_program_eq_stands_in_low_and_high_columns_under_its_choice() {
    let mut tracker = on_a_new_sets_mixers();
    let (width, height) = (100, 40);
    tracker.resize(width, height);
    turn_to_tab(&mut tracker, keys::PAGEDOWN, &mixer_tab(1));
    let first_slot = named(MSG_EFFECT_BLOCK_LABEL, &[(fill::NUMBER, 1.into())]);
    go_to(&mut tracker, &[&first_slot]);
    press_until_visible(
        &mut tracker,
        keys::RIGHT_BRACKET,
        program_eq::MSG_NAME_SHOWN,
    );
    let screen = Screen::of(&tracker);
    let (choice_line, _) = screen
        .place_of(program_eq::MSG_NAME_SHOWN)
        .expect("the choice");
    let headings = screen.row_with(program_eq::MSG_LOW_HEADING).expect("LOW");
    assert!(
        headings.contains(program_eq::MSG_HIGH_HEADING),
        "{headings}"
    );
    let (heading_line, _) = screen.place_of(program_eq::MSG_LOW_HEADING).expect("LOW");
    assert_eq!(heading_line, choice_line + 1);
    let freqs = &screen.lines()[heading_line + 1];
    let low_and_high = 2;
    assert_eq!(
        freqs.matches(program_eq::MSG_FREQ_SHOWN).count(),
        low_and_high,
        "{freqs}"
    );
}

#[test]
fn a_submixer_that_nothing_chose_plays_none() {
    let mut tracker = on_a_new_sets_mixers();
    let last = llamatron_backend::mixers::SUBMIXERS;
    turn_to_tab(&mut tracker, keys::PAGEDOWN, &mixer_tab(last));
    let plays = Screen::of(&tracker);
    let row = plays.row_with(synths::MSG_PLAYS_LABEL).unwrap_or_default();
    assert!(row.contains(marks::MSG_NONE_SHOWN), "{row}");
}
