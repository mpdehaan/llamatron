// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Fracture as an operation: asked first, every clip of the current song then given a pattern of its own.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{messages, named};

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::operation::{Operation, Request};
use crate::commands::outcome::{Outcome, Status};
use crate::commands::prompt::Prompt;

/// Fracture: asked first, then every clip of the song given a pattern of its own, the status saying how many patterns
/// were copied.
pub static FRACTURE: Operation =
    Operation::new(ActionTitle::FRACTURE, fracture_prompt, apply_fracture);

/// Asked once, before anything changes.
fn fracture_prompt(_: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let is_asked = !request.answers.is_empty();
    Ok((!is_asked).then(|| Prompt::confirm(messages::MSG_FRACTURE_TITLE.to_string())))
}

/// Every clip of the song given a pattern of its own, the status saying how many patterns were copied, or that none
/// needed one; refused, nothing changed, where the set refuses a copy.
fn apply_fracture(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let mut changed = scope.setlist.clone();
    let copies = changed.fracture(&scope.song)?;
    *scope.setlist = changed;
    let said = if copies.is_empty() {
        messages::MSG_NOTHING_TO_FRACTURE.to_string()
    } else {
        named(messages::MSG_FRACTURED, &[(fill::COUNT, copies.len().into())])
    };
    Ok(Outcome { status: Some(Status::Told(said)), ..Outcome::default() })
}
