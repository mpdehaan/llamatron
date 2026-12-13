// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which kind of tab or side a title the tracker draws stands for, so that the window finds a tab's icon by its kind,
//! never by its words: every tab of a mixer's page is a mixer's, whatever the mixer is called.

use llamatron_ux::description::details::{UiPageColor, UiTabId};

/// The tracker's titles of the tabs and sides, each with its kind.
const TAB_TITLES: [(&str, UiTabId); 30] = [
    ("Track", UiTabId::TrackSide),
    ("Instrument", UiTabId::InstrumentSide),
    ("Track Settings", UiTabId::TrackSettings),
    ("MIDI CCs", UiTabId::MidiCcs),
    ("Chords", UiTabId::Chords),
    ("Arp", UiTabId::Arp),
    ("Accompaniment", UiTabId::Accompaniment),
    ("Musician", UiTabId::Musician),
    ("Timing", UiTabId::Timing),
    ("Phrasing", UiTabId::Phrasing),
    ("Hocket", UiTabId::Hocket),
    ("Drift", UiTabId::Drift),
    ("Shapes", UiTabId::Shapes),
    ("More Generators", UiTabId::MoreGenerators),
    ("Patterns", UiTabId::Patterns),
    ("Settings", UiTabId::Settings),
    ("Velocity", UiTabId::Velocity),
    ("Tempo Ramps", UiTabId::TempoRamps),
    ("Reset Draws", UiTabId::ResetDraws),
    ("Instrument Settings", UiTabId::InstrumentSettings),
    ("Oscillators", UiTabId::Oscillators),
    ("Envelopes", UiTabId::Envelopes),
    ("Filter", UiTabId::Filter),
    ("Amp", UiTabId::Amp),
    ("FX", UiTabId::Fx),
    ("Modulators", UiTabId::Modulators),
    ("Mod Matrix", UiTabId::ModMatrix),
    ("Voice", UiTabId::Voice),
    ("Song", UiTabId::Song),
    ("File", UiTabId::File),
];

/// The kind of the tab or side a title stands for on a page of a color; none for a title of no kind known.
pub fn tab_id(title: &str, color: UiPageColor) -> Option<UiTabId> {
    if color == UiPageColor::Mixers {
        return Some(UiTabId::Mixer);
    }
    TAB_TITLES.iter().find(|(known, _)| *known == title).map(|(_, id)| *id)
}
