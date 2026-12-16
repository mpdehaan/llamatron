// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Add on the Grooves list as an operation: a new straight groove, named from the grooves' word.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::names::MSG_NEW_GROOVE_WORD;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Change, Operation, Request};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::groove::Groove;
use crate::objects::setlist::Item;

/// How many cells a new groove has.
const NEW_GROOVE_CELL_COUNT: usize = 16;

/// Add, on the Grooves list: a new groove added at once, its row then under the cursor and its page open.
pub static ADD_GROOVE: Operation = Operation::immediate(ActionTitle::ADD, Change::Edit(add_groove));

/// A straight groove of sixteen cells added, named from the grooves' word as no groove is.
fn add_groove(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let groove = Groove::straight(NEW_GROOVE_CELL_COUNT)?;
    let section = SetSectionWords::GROOVES;
    let name = scope.setlist.add_new(section, MSG_NEW_GROOVE_WORD, Item::Groove(groove))?;
    Ok(Outcome::at(FocusAfter::NewRow(name)))
}
