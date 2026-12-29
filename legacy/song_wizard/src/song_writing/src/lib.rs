// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard: one song made from a few choices and a subgenre's presets. The chart, one plan of the song, is
//! written first; the song is then written into a set as an ordinary song, through the model's own operations, every
//! note open to the pattern editor.

pub mod band;
pub mod band_choices;
pub mod chart;
pub mod choices;
pub mod chorus_methods;
pub mod chorus_tune;
pub(crate) mod constants;
pub mod contrast;
pub(crate) mod draws;
pub mod drums;
pub mod energy;
pub mod entries;
pub mod form;
pub mod genres;
pub mod grid;
pub mod harmony;
pub(crate) mod hook;
pub(crate) mod key_choice;
pub mod last_chorus;
pub mod loudness;
pub(crate) mod melody;
pub mod new_song;
pub mod own_chords;
pub(crate) mod pre_chorus_styles;
pub mod pre_chorus_tune;
pub mod returns;
pub mod riff;
pub mod section_tune;
pub mod shares;
pub mod solo;
pub(crate) mod song_tunes;
pub mod song_type;
pub mod subgenre;
pub(crate) mod swing;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod touch;
pub mod traits;
pub mod verse_tune;
pub mod writing;

use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::setlist::Setlist;

use crate::chart::Chart;
use crate::choices::WizardChoices;
use crate::writing::write_song;

/// A set with a song made from the choices added to it under a name; or why the set refuses it.
pub fn make_song(
    set: &Setlist,
    choices: &WizardChoices,
    name: &str,
) -> Result<Setlist, ValueError> {
    write_song(set, &Chart::write(choices), name)
}
