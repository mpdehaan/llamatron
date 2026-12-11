// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which kind of tab or side a title the tracker draws stands for, so that the window finds a tab's icon by its kind,
//! never by its words: every tab of a mixer's page is a mixer's, whatever the mixer is called.

use llamatron_ux::description::details::{PageColor, TabId};

/// The tracker's titles of the tabs and sides, each with its kind.
const TAB_TITLES: [(&str, TabId); 30] = [
    ("Track", TabId::TrackSide),
    ("Instrument", TabId::InstrumentSide),
    ("Track Settings", TabId::TrackSettings),
    ("MIDI CCs", TabId::MidiCcs),
    ("Chords", TabId::Chords),
    ("Arp", TabId::Arp),
    ("Accompaniment", TabId::Accompaniment),
    ("Musician", TabId::Musician),
    ("Timing", TabId::Timing),
    ("Phrasing", TabId::Phrasing),
    ("Hocket", TabId::Hocket),
    ("Drift", TabId::Drift),
    ("Shapes", TabId::Shapes),
    ("More Generators", TabId::MoreGenerators),
    ("Patterns", TabId::Patterns),
    ("Settings", TabId::Settings),
    ("Velocity", TabId::Velocity),
    ("Tempo Ramps", TabId::TempoRamps),
    ("Reset Draws", TabId::ResetDraws),
    ("Instrument Settings", TabId::InstrumentSettings),
    ("Oscillators", TabId::Oscillators),
    ("Envelopes", TabId::Envelopes),
    ("Filter", TabId::Filter),
    ("Amp", TabId::Amp),
    ("FX", TabId::Fx),
    ("Modulators", TabId::Modulators),
    ("Mod Matrix", TabId::ModMatrix),
    ("Voice", TabId::Voice),
    ("Song", TabId::Song),
    ("File", TabId::File),
];

/// The kind of the tab or side a title stands for on a page of a color; none for a title of no kind known.
pub fn tab_id(title: &str, color: PageColor) -> Option<TabId> {
    if color == PageColor::Mixers {
        return Some(TabId::Mixer);
    }
    TAB_TITLES.iter().find(|(known, _)| *known == title).map(|(_, id)| *id)
}
