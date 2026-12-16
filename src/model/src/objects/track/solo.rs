// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Solo as an operation: a track soloed, every other unsoloed, since one track is soloed at a time; or a soloed track
//! unsoloed.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::EditScope;
use crate::addresses::TrackRef;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::fields::field_edits::FieldEdit;
use crate::objects::song::clipboard::ArrangePlace;
use crate::objects::track::SOLO;

/// Solo (S on Arrange), of the track of the column the cursor is in.
pub static SOLO_TRACK: Operation =
    Operation::immediate(ActionTitle::SOLO, Change::Edit(switch_solo));

/// The track's Solo switched on and every other's cleared, or the track's cleared where it was soloed, as each Solo
/// field flips and clears; a cleared Solo is left out of the file.
fn switch_solo(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Arranged { place: ArrangePlace::Track(id), .. } = request.target else {
        return Ok(Outcome::default());
    };
    let Some(song) = scope.read_scope().map(|read| read.song()) else {
        return Ok(Outcome::default());
    };
    let was_soloed = song.track(id).is_some_and(|track| track.get(&SOLO));
    let tracks = song.track_ids();
    for each in tracks {
        let soloes = each == id && !was_soloed;
        let edit = if soloes { FieldEdit::Flip } else { FieldEdit::Clear };
        TrackRef { id: each }.edit(scope, SOLO.id(), edit)?;
    }
    Ok(Outcome::default())
}
