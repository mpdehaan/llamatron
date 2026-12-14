// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which kind of tab or side a title stands for, so that the window finds a tab's icon by its kind, never by its words:
//! each kind by the text constant its tab is declared under, and every tab of a mixer's page a mixer's, whatever the
//! mixer is called.

use llamatron_model::objects::generators::{
    accompaniment, arp, chords, drift, hocket, musician, phrasing, timing,
};
use llamatron_strings::text::window::{
    MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB, MSG_WINDOW_ROLL_TAB,
};
use llamatron_strings::{labels, synths};

use crate::description::details::{UiPageColor, UiTabId};

/// The titles of the tabs and sides, each with its kind.
const TAB_TITLES: [(&str, UiTabId); 34] = [
    (labels::MSG_TRACK_SIDE, UiTabId::TrackSide),
    (labels::MSG_INSTRUMENT_SIDE, UiTabId::InstrumentSide),
    (labels::MSG_TRACK_SETTINGS_TAB, UiTabId::TrackSettings),
    (labels::MSG_CC_LANES_TAB, UiTabId::MidiCcs),
    (chords::MSG_LABEL, UiTabId::Chords),
    (arp::MSG_TAB_LABEL, UiTabId::Arp),
    (accompaniment::MSG_TAB_LABEL, UiTabId::Accompaniment),
    (musician::MSG_LABEL, UiTabId::Musician),
    (timing::MSG_LABEL, UiTabId::Timing),
    (phrasing::MSG_LABEL, UiTabId::Phrasing),
    (hocket::MSG_LABEL, UiTabId::Hocket),
    (drift::MSG_LABEL, UiTabId::Drift),
    (labels::MSG_SHAPES_TAB, UiTabId::Shapes),
    (labels::MSG_USER_TAB, UiTabId::MoreGenerators),
    (labels::MSG_PATTERNS_LABEL, UiTabId::Patterns),
    (labels::MSG_SETTINGS_TAB, UiTabId::Settings),
    (labels::MSG_VELOCITY_TAB, UiTabId::Velocity),
    (labels::MSG_TEMPO_RAMPS_TAB, UiTabId::TempoRamps),
    (labels::MSG_RESET_DRAWS_TAB, UiTabId::ResetDraws),
    (synths::MSG_INSTRUMENT_SETTINGS_TAB, UiTabId::InstrumentSettings),
    (synths::MSG_OSCILLATORS_TAB, UiTabId::Oscillators),
    (synths::MSG_ENVELOPES_TAB, UiTabId::Envelopes),
    (synths::MSG_FILTER_TAB, UiTabId::Filter),
    (synths::MSG_AMP_TAB, UiTabId::Amp),
    (synths::MSG_FX_TAB, UiTabId::Fx),
    (synths::MSG_LFOS_TAB, UiTabId::Modulators),
    (synths::MSG_MATRIX_TAB, UiTabId::ModMatrix),
    (synths::MSG_VOICE_TAB, UiTabId::Voice),
    (labels::MSG_SONG_TAB, UiTabId::Song),
    (labels::MSG_SET_TAB, UiTabId::Set),
    (labels::MSG_DETAILS_TAB, UiTabId::Details),
    (MSG_WINDOW_KIT_TAB, UiTabId::Kit),
    (MSG_WINDOW_ROLL_TAB, UiTabId::Roll),
    (MSG_WINDOW_GRID_TAB, UiTabId::Grid),
];

/// The kind of the tab or side a title stands for on a page of a color; none for a title of no kind known.
pub fn tab_id(title: &str, color: UiPageColor) -> Option<UiTabId> {
    if color == UiPageColor::Mixers {
        return Some(UiTabId::Mixer);
    }
    TAB_TITLES.iter().find(|(known, _)| *known == title).map(|(_, id)| *id)
}
