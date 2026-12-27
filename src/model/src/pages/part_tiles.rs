// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the tile of each part of an instrument's sound is among the tiles of its page: what sounds first, then what
//! moves it, then its effects and where it goes.

use llamatron_core::editing::tab_name::TabName;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::constants::{spec, tabs as part_tabs};
use llamatron_synthesis::synth::oscillators::picture_count;

use crate::pages::page_tab::TilePlace;

/// The rows of tiles, from the top: the effects' under the last row of the tallest tile, a row that no tile of an
/// instrument is in taking no room.
const SOUND_ROW: usize = 0;
const MOVEMENT_ROW: usize = 1;
const EFFECTS_ROW: usize = SOUND_ROW + MIDI_DEVICE_ROWS;

/// How many columns of tiles a row has.
const TILE_COLUMNS: usize = 5;
/// How many columns the oscillators take, the filter as many; and how many where their type has more pictures than its
/// wave and its harmonics, and a kit's drums in place of the oscillators and the envelopes, the filter then one.
const OSCILLATOR_COLUMNS: usize = 2;
const WIDE_OSCILLATOR_COLUMNS: usize = 3;
/// How many rows a kit's drums take.
const DRUM_ROWS: usize = 2;
/// How many rows a MIDI device's settings take, its effects in the row under them.
const MIDI_DEVICE_ROWS: usize = 3;

/// The keys of the parts whose tiles show what no picture of a component does: the Mod Matrix's routes, and the
/// instrument's output.
pub const MATRIX_PART: &str = spec::MATRIX;
pub const OUTPUT_PART: &str = part_tabs::OUTPUT_KEY;

/// How many of a kit's drums are side by side.
pub(super) const DRUMS_ACROSS: usize = 4;
/// How many of the modulators are side by side.
pub(super) const MODULATORS_ACROSS: usize = 2;

pub(super) const DRUMS: TilePlace =
    TilePlace { rows: DRUM_ROWS, ..oscillators(OscillatorRoom::Wide) };
pub(super) const AMP: TilePlace = tile(SOUND_ROW, TILE_COLUMNS - 1);
pub(super) const MODULATORS: TilePlace = tile(MOVEMENT_ROW, TILE_COLUMNS - 2);
pub(super) const MATRIX: TilePlace = tile(MOVEMENT_ROW, TILE_COLUMNS - 1);
pub(super) const OUTPUT: TilePlace = tile(EFFECTS_ROW, TILE_COLUMNS - 1);
/// The voice of an instrument that plays sampled sounds, which has no other part before its effects.
pub(super) const VOICE: TilePlace = TilePlace { columns: TILE_COLUMNS, ..tile(SOUND_ROW, 0) };
/// The MIDI device of an instrument that plays one, whose settings take all the rows before its effects.
pub(super) const MIDI_DEVICE: TilePlace = TilePlace { rows: MIDI_DEVICE_ROWS, ..VOICE };

/// A tile one row high and one column wide.
const fn tile(row: usize, column: usize) -> TilePlace {
    TilePlace { row, column, rows: 1, columns: 1 }
}

/// How the oscillators and the filter share their row: evenly, or most of it for the oscillators.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OscillatorRoom {
    Even,
    Wide,
}

impl OscillatorRoom {
    /// The room of a type of oscillators, by how many pictures it declares: its wave with its harmonics are one.
    pub(super) fn of(oscillators: &str) -> OscillatorRoom {
        match picture_count(oscillators) > 1 {
            true => OscillatorRoom::Wide,
            false => OscillatorRoom::Even,
        }
    }

    const fn columns(self) -> usize {
        match self {
            OscillatorRoom::Even => OSCILLATOR_COLUMNS,
            OscillatorRoom::Wide => WIDE_OSCILLATOR_COLUMNS,
        }
    }
}

pub(super) const fn oscillators(room: OscillatorRoom) -> TilePlace {
    TilePlace { columns: room.columns(), ..tile(SOUND_ROW, 0) }
}

/// The tile of the filter, from the oscillators' to the amp's.
pub(super) const fn filter(room: OscillatorRoom) -> TilePlace {
    let first = room.columns();
    TilePlace { columns: TILE_COLUMNS - 1 - first, ..tile(SOUND_ROW, first) }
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
