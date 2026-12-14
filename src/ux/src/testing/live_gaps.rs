// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the pages drawn from the open set cannot show yet as the text UI does, each with why, so that the tests holding
//! live pages to the text UI's captures pass over exactly these and nothing more.

use llamatron_model::objects::generators::{accompaniment, chords, musician, timing};
use llamatron_strings::synths;

use crate::testing::constants::{FOURTH_EFFECT, KIT_VOICE_MODEL, MIXER_1_TAB};

const PAST_THE_SCREEN: &str =
    "an effect block the text UI's 80 columns leave no room for after two blocks of two columns \
                               each, so that its capture never reads it, where the window has room";

const KIT_VOICE: &str =
    "a kit's voice's choice: the text UI shows the settings of the voice its cursor last passed in the \
                         list of voices, so its capture reads another voice's choices, where the window shows the \
                         first voice's (step 19)";
const TRACK_CHOICE: &str =
    "a generator's setting naming a track: its choices of the song's tracks, and its word for \
                            none, are the text UI's own field (step 20)";
const OWN_EDITOR: &str =
    "a generator's setting the text UI draws with an editor of its own: a guitar bar, a \
                          Musician's sections, a Timing part's steps, a Chords' progression (step 21)";

/// The fields a live page cannot show yet as the text UI does, by their tab and label, each with why.
const FIELDS_NOT_LIVE: &[(&str, &str, &str)] = &[
    (accompaniment::MSG_TAB_LABEL, chords::MSG_CHORDS_FROM_LABEL, TRACK_CHOICE),
    (musician::MSG_TAB_LABEL, chords::MSG_CHORDS_FROM_LABEL, TRACK_CHOICE),
    (musician::MSG_TAB_LABEL, musician::MSG_TUNE_FROM_LABEL, TRACK_CHOICE),
    (accompaniment::MSG_TAB_LABEL, accompaniment::MSG_BAR_LABEL, OWN_EDITOR),
    (chords::MSG_TAB_LABEL, chords::MSG_LABEL, OWN_EDITOR),
    (musician::MSG_TAB_LABEL, musician::MSG_SECTIONS_CAPTION, OWN_EDITOR),
    (timing::MSG_TAB_LABEL, timing::MSG_RUSH_STEPS_LABEL, OWN_EDITOR),
    (timing::MSG_TAB_LABEL, timing::MSG_DRAG_STEPS_LABEL, OWN_EDITOR),
    (timing::MSG_TAB_LABEL, timing::MSG_SHORTEN_STEPS_LABEL, OWN_EDITOR),
    (timing::MSG_TAB_LABEL, timing::MSG_GLIDE_STEPS_LABEL, OWN_EDITOR),
    (synths::MSG_OSCILLATORS_TAB, KIT_VOICE_MODEL, KIT_VOICE),
    (MIXER_1_TAB, FOURTH_EFFECT, PAST_THE_SCREEN),
];

/// Whether a field of a tab, by its label, is one a live page cannot show yet as the text UI does.
pub fn is_field_not_live(tab: Option<&str>, label: &str) -> bool {
    FIELDS_NOT_LIVE.iter().any(|(on, listed, _)| tab == Some(*on) && label == *listed)
}
