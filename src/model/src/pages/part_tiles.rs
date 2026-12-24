// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the tile of each part of an instrument's sound is among the tiles of its page: what sounds first, then what
//! moves it, then its effects and where it goes.

use llamatron_core::editing::tab_name::TabName;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::constants::{spec, tabs as part_tabs};

use crate::pages::page_tab::TilePlace;

/// The rows of tiles, from the top.
const SOUND_ROW: usize = 0;
const MOVEMENT_ROW: usize = 1;
const EFFECTS_ROW: usize = 2;

/// How many columns of tiles a row has.
const TILE_COLUMNS: usize = 5;
/// How many columns the oscillators take, and a kit's drums in place of the oscillators and the envelopes.
const OSCILLATOR_COLUMNS: usize = 3;
/// How many rows a kit's drums take.
const DRUM_ROWS: usize = 2;

/// The keys of the parts whose tiles show what no picture of a component does: the Mod Matrix's routes, and the
/// instrument's output.
pub const MATRIX_PART: &str = spec::MATRIX;
pub const OUTPUT_PART: &str = part_tabs::OUTPUT_KEY;

/// How many of a kit's drums are side by side.
pub(super) const DRUMS_ACROSS: usize = 6;

pub(super) const OSCILLATORS: TilePlace =
    TilePlace { columns: OSCILLATOR_COLUMNS, ..tile(SOUND_ROW, 0) };
pub(super) const DRUMS: TilePlace = TilePlace { rows: DRUM_ROWS, ..OSCILLATORS };
pub(super) const FILTER: TilePlace = tile(SOUND_ROW, OSCILLATOR_COLUMNS);
pub(super) const AMP: TilePlace = tile(SOUND_ROW, TILE_COLUMNS - 1);
pub(super) const MODULATORS: TilePlace = tile(MOVEMENT_ROW, OSCILLATOR_COLUMNS);
pub(super) const MATRIX: TilePlace = tile(MOVEMENT_ROW, TILE_COLUMNS - 1);
pub(super) const OUTPUT: TilePlace = tile(EFFECTS_ROW, TILE_COLUMNS - 1);
/// The voice of an instrument that plays sampled sounds, which has no other part before its effects.
pub(super) const VOICE: TilePlace = TilePlace { columns: TILE_COLUMNS, ..tile(SOUND_ROW, 0) };

/// A tile one row high and one column wide.
const fn tile(row: usize, column: usize) -> TilePlace {
    TilePlace { row, column, rows: 1, columns: 1 }
}

/// The tile of an envelope, by its place among the voice's three.
pub(super) const fn envelope(place: usize) -> TilePlace {
    tile(MOVEMENT_ROW, place)
}

/// The drum of a kit that a tab shows, by its General MIDI number; none for a tab of anything else.
pub fn drum_on_tab(tab: TabName) -> Option<i64> {
    let place = (0..MECHADRUM_SOUNDS.len()).find(|place| part_tabs::DRUMS.at(*place) == tab)?;
    MECHADRUM_SOUNDS.get(place).copied()
}

/// The tile of an effect block, by its place among the sound's four.
pub(super) const fn effect(place: usize) -> TilePlace {
    tile(EFFECTS_ROW, place)
}
