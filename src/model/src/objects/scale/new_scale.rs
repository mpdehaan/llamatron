// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Add on the Scales list as an operation: a new scale, C major, named from the scales' word.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::names::MSG_NEW_SCALE_WORD;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::file::constants::file_format::{ChordQualityWords, SetSectionWords};
use crate::objects::scale::NamedScale;
use crate::objects::setlist::Item;

/// The root of a new scale.
const NEW_SCALE_ROOT: &str = "C";

/// Add, on the Scales list: a new scale added at once, its row then under the cursor and its page open.
pub static ADD_SCALE: Operation = Operation::immediate(ActionTitle::ADD, Change::Edit(add_scale));

/// A major scale on C added, named from the scales' word as no scale is.
fn add_scale(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let scale = NamedScale::of(NEW_SCALE_ROOT, ChordQualityWords::MAJOR)?;
    let section = SetSectionWords::SCALES;
    let name = scope.setlist.add_new(section, MSG_NEW_SCALE_WORD, Item::Scale(scale))?;
    Ok(Outcome::at(FocusAfter::NewRow(name)))
}
