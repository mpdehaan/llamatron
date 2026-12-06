// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Composition tab: the song's sections as the chart has them, and Another Take, which draws the
//! song again.

use llamatron_names::fill;
use llamatron_strings::song_wizard::MSG_WIZARD_SCENE;
use llamatron_strings::{labels, legends, messages, named};
use llamatron_wizard::chart::{Chart, Section};

use super::SharedChoices;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};

/// A section's name, as the scene the song gives it is named.
fn section_name(section: &Section) -> String {
    named(
        MSG_WIZARD_SCENE,
        &[
            (fill::PART, section.part.section_kind().into()),
            (fill::NUMBER, section.number.into()),
        ],
    )
}

fn section_field(section: &Section) -> Field {
    let bars = named(
        labels::MSG_WIZARD_BARS_SHOWN,
        &[(fill::COUNT, section.bars().into())],
    );
    Field::fixed(&section_name(section), &bars)
}

fn another_take_button(choices: &SharedChoices) -> Field {
    let pressed = choices.clone();
    Field::button(
        labels::MSG_WIZARD_ANOTHER_TAKE_BUTTON,
        "",
        legends::MSG_ANOTHER_TAKE_WHAT,
    )
    .on_press(move |app| {
        pressed.borrow_mut().draw_another_take();
        app.say(messages::MSG_WIZARD_ANOTHER_TAKE);
    })
}

/// The tab: a section a line, then Another Take under them.
pub(super) fn composition_tab(chart: &Chart, choices: &SharedChoices) -> Tab {
    let sections = chart.sections.iter().map(section_field).collect();
    Tab::new(
        labels::MSG_WIZARD_COMPOSITION_TAB,
        vec![
            TabColumn::new(None, sections),
            TabColumn::footer_row(vec![another_take_button(choices)]),
        ],
    )
}
