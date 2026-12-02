// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of a field's kinds: a button of two faces.

use llamatron_strings::{labels, legends};

use super::*;
use crate::screen::text::cell_width;

/// A button's two faces, the shorter first.
const SHORT: ButtonFace = ButtonFace {
    name: labels::MSG_STOP_LISTENING_LABEL,
    enter_what: legends::MSG_STOP_LISTENING_WHAT,
};
const LONG: ButtonFace = ButtonFace {
    name: labels::MSG_LISTEN_LABEL,
    enter_what: legends::MSG_LISTEN_WHAT,
};

#[test]
fn a_button_of_two_faces_keeps_its_width_whichever_it_shows() {
    let short = Field::button_of_two_faces(legends::KeyName::L, &SHORT, &LONG);
    let long = Field::button_of_two_faces(legends::KeyName::L, &LONG, &SHORT);
    assert_eq!(cell_width(&short.label), cell_width(&long.label));
    assert_eq!(short.label.trim(), SHORT.name);
    assert_eq!(short.control.enter(), Enter::with_legend(SHORT.enter_what));
}
