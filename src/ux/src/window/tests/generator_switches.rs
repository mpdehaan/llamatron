// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The switches of generators, scenes' fades and modulators: what each turns off and on, and the light of the button that
//! opens a generator's window, on a track's page and on a clip's.

use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_session::input::key::Key;

use super::context_bar::{on_clip, on_scene, on_track};
use super::modulator_panel::{on_an_lfo, MOD_1};
use crate::testing::{UiDescriptionReader, UiReaderOpening};
use crate::window::input::UiClickCount;

/// The names of the buttons of the page shown that open a window of settings.
fn window_names(reader: &UiDescriptionReader) -> Vec<String> {
    let placed = reader.details().into_iter().flat_map(|page| &page.tab_row_buttons);
    let opens_settings = placed.filter(|placed| placed.button.action != Command::KeyswitchMap);
    opens_settings.map(|placed| placed.button.title.clone()).collect()
}

/// The fields that a switch turns off, each by its label and its value.
fn shown_values(reader: &UiDescriptionReader, switch: &str) -> Vec<(String, String)> {
    let fields = reader.switched_fields(switch);
    fields.iter().map(|field| (field.label.clone(), field.value_text.clone())).collect()
}

/// Whether every field that a switch turns off, or none of them, is off.
fn are_fields_off(reader: &UiDescriptionReader, switch: &str) -> Option<bool> {
    let fields = reader.switched_fields(switch);
    let off = fields.iter().filter(|field| field.is_switched_off).count();
    (off == 0 || off == fields.len()).then_some(off > 0)
}

/// Each switch over some fields, in the heading of a generator's box and of a scene's fade, at the top of a generator's
/// window and of a modulator: off, it turns its own fields off, which show their values and which no cursor goes to, and
/// on, it turns them on.
#[test]
fn a_switch_turns_the_fields_it_covers_on_and_off() {
    let cases: Vec<(UiReaderOpening, Vec<String>)> = vec![
        (on_track, window_names(&on_track())),
        (on_scene, window_names(&on_scene())),
        (on_an_lfo, vec![MOD_1.to_string()]),
    ];
    for (open, names) in cases {
        let mut seen = 0;
        for name in names {
            let mut reader = open();
            reader.click(&name, UiClickCount::Single);
            let switches = reader.switches();
            for switch in &switches {
                reader.turn_off(switch);
            }
            for switch in switches {
                assert_eq!(are_fields_off(&reader, &switch), Some(true), "{name}: {switch}");
                let (values, cursor) = (shown_values(&reader, &switch), reader.cursor());
                reader.click_switched_fields(&switch);
                assert_eq!(
                    reader.cursor(),
                    cursor,
                    "{name}: no click reaches what {switch} covers"
                );
                reader.turn_on(&switch);
                assert_eq!(are_fields_off(&reader, &switch), Some(false), "{name}: {switch}");
                assert_eq!(shown_values(&reader, &switch), values, "{name}: {switch}");
                reader.turn_off(&switch);
                seen += 1;
            }
        }
        assert!(seen > 0, "a switch is among them");
    }
}

/// Whether the button of a title is lit after the first switch of its window is turned on, and after it is turned off.
fn lit_while_on_and_off(reader: &mut UiDescriptionReader, title: &str) -> Vec<bool> {
    let is_lit_after = |turn: fn(&mut UiDescriptionReader, &str)| {
        reader.click(title, UiClickCount::Single);
        let switch = reader.switches().first().cloned().expect("the window has a switch");
        turn(reader, &switch);
        reader.press(Key::Escape);
        reader.lit_buttons().iter().any(|lit| lit == title)
    };
    [UiDescriptionReader::turn_on, UiDescriptionReader::turn_off].map(is_lit_after).to_vec()
}

/// One generator with a switch of its own, and one that is on while any of its boxes is.
#[test]
fn a_button_is_lit_while_the_generator_of_its_window_is_on() {
    for open in [on_track, on_clip] {
        let mut reader = open();
        for tab in [tabs::ARP, tabs::TIMING] {
            let title = tab.label();
            assert_eq!(lit_while_on_and_off(&mut reader, &title), [true, false], "{title}");
        }
    }
}
