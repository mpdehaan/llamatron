// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which kind of tab or side a tab's name stands for, so that the window finds a tab's icon by the tab's identity,
//! never by its words; every submixer's tab a mixer's, whatever its place.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::constants::tabs;
use llamatron_model::pages::sound_tabs::part_tabs;

use crate::description::details::UiTabId;
use crate::looks::bespoke::constants::{GRID_TAB, KIT_TAB, ROLL_TAB};

/// The names of the tabs and sides, each with its kind.
const TAB_KINDS: [(TabName, UiTabId); 37] = [
    (tabs::TRACK_SIDE, UiTabId::TrackSide),
    (tabs::INSTRUMENT_SIDE, UiTabId::InstrumentSide),
    (tabs::TRACK_SETTINGS, UiTabId::TrackSettings),
    (tabs::CC_LANES, UiTabId::MidiCcs),
    (tabs::CHORDS, UiTabId::Chords),
    (tabs::ARP, UiTabId::Arp),
    (tabs::ACCOMPANIMENT, UiTabId::Accompaniment),
    (tabs::MUSICIAN, UiTabId::Musician),
    (tabs::TIMING, UiTabId::Timing),
    (tabs::PHRASING, UiTabId::Phrasing),
    (tabs::HOCKET, UiTabId::Hocket),
    (tabs::DRIFT, UiTabId::Drift),
    (tabs::SHAPES_GENERATOR, UiTabId::Shapes),
    (tabs::SHAPES, UiTabId::Shapes),
    (tabs::MORE_GENERATORS, UiTabId::MoreGenerators),
    (tabs::PATTERNS, UiTabId::Patterns),
    (tabs::SETTINGS, UiTabId::Settings),
    (tabs::VELOCITY, UiTabId::Velocity),
    (tabs::TEMPO_RAMPS, UiTabId::TempoRamps),
    (tabs::RESET_DRAWS, UiTabId::ResetDraws),
    (tabs::INSTRUMENT_SETTINGS, UiTabId::InstrumentSettings),
    (part_tabs::OSCILLATORS, UiTabId::Oscillators),
    (part_tabs::ENVELOPES, UiTabId::Envelopes),
    (part_tabs::FILTER, UiTabId::Filter),
    (part_tabs::AMP, UiTabId::Amp),
    (part_tabs::FX, UiTabId::Fx),
    (part_tabs::MODULATORS, UiTabId::Modulators),
    (part_tabs::MATRIX, UiTabId::ModMatrix),
    (tabs::VOICE, UiTabId::Voice),
    (tabs::SONG, UiTabId::Song),
    (tabs::SET, UiTabId::Set),
    (tabs::DETAILS, UiTabId::Details),
    (part_tabs::SUBMIXER, UiTabId::Mixer),
    (part_tabs::MASTER, UiTabId::Mixer),
    (KIT_TAB, UiTabId::Kit),
    (ROLL_TAB, UiTabId::Roll),
    (GRID_TAB, UiTabId::Grid),
];

/// The kind of the tab or side of a name; none for a name of no kind known.
pub fn tab_id(name: TabName) -> Option<UiTabId> {
    TAB_KINDS.iter().find(|(known, _)| name.is_named(*known)).map(|(_, id)| *id)
}
