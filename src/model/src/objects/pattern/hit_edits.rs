// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's grid's edits of the hit of one voice on one step as operations: a hit put or taken away, taken away, its
//! number in a lane stepped or typed, its accent flipped, or its chance cleared.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;
use llamatron_strings::errors;

use crate::addresses::scope::EditScope;
use crate::commands::dialog::Answer;
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::objects::pattern::kit_hits::KitHit;
use crate::objects::pattern::kit_lanes::KitLane;

/// The hit a kit's grid's cursor is on: the pattern, the voice's sound and the step, the lane `[`, `]` and a typed
/// number change, and the velocity a hit put there starts at.
#[derive(Clone, Debug, PartialEq)]
pub struct KitPlace {
    pub name: String,
    pub sound: i64,
    pub step: usize,
    pub lane: KitLane,
    pub velocity: i64,
}

/// What an edit leaves on the hit's step: a hit or none; or no change at all, such as a step of a hit not there.
type HitChange = Option<Option<KitHit>>;

/// Space or ENTER on the voices: a hit put on the step, or the hit there taken away.
pub static PUT_OR_TAKE_HIT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| match hit {
        Some(_) => Ok(Some(None)),
        None => Ok(Some(Some(KitHit { velocity: place.velocity, accent: false, chance: None }))),
    })
});

/// `Bksp` on the voices: the hit taken away.
pub static ERASE_HIT: Operation =
    Operation::on_cell(|scope, request, _| on_hit(scope, request, |_, _| Ok(Some(None))));

/// `[`: the hit's number in the lane stepped down, within the lane's range.
pub static LOWER_HIT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| Ok(step(hit, place.lane, -1)))
});

/// `]`: the hit's number in the lane stepped up, within the lane's range.
pub static RAISE_HIT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| Ok(step(hit, place.lane, 1)))
});

/// Space or ENTER on the Accent lane: the hit's accent flipped.
pub static FLIP_ACCENT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, _| Ok(hit.map(|hit| Some(KitHit { accent: !hit.accent, ..hit }))))
});

/// `Bksp` on the Chance lane: the hit's chance cleared, so that it always plays.
pub static CLEAR_CHANCE: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, _| Ok(hit.map(|hit| Some(KitHit { chance: None, ..hit }))))
});

/// A number typed into the lane, answered as the request's text, written to the hit; refused where the text is no
/// number of the lane's range.
pub static TYPE_HIT_NUMBER: Operation = Operation::on_cell(|scope, request, _| {
    let Some(Answer::Text(text)) = request.answers.first() else {
        return Ok(Outcome::default());
    };
    on_hit(scope, request, |hit, place| {
        let Some(hit) = hit else { return Ok(None) };
        let (lowest, highest) = place.lane.range();
        let range = WholeRange { lowest, highest, refusal: errors::ERR_ROW_OUT_OF_RANGE };
        let number = range.whole(text, &place.lane.label())?;
        Ok(Some(Some(place.lane.with_number(hit, number))))
    })
});

/// A hit's number in a lane stepped by one stride down or up, held to the lane's range; no change without a hit.
fn step(hit: Option<KitHit>, lane: KitLane, by: i64) -> HitChange {
    let hit = hit?;
    let (lowest, highest) = lane.range();
    let number = (lane.number(hit) + by * lane.stride()).clamp(lowest, highest);
    Some(Some(lane.with_number(hit, number)))
}

/// The hit a request's place names changed as an edit decides from the hit there, through the pattern's own methods;
/// nothing for a request of anything else, a pattern the set does not hold, or an edit that changes nothing.
fn on_hit(
    scope: &mut EditScope<'_>,
    request: &Request,
    edit: impl FnOnce(Option<KitHit>, &KitPlace) -> Result<HitChange, Refused>,
) -> Result<Outcome, Refused> {
    let Target::Hit(place) = &request.target else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&place.name) else {
        return Ok(Outcome::default());
    };
    if let Some(hit) = edit(pattern.hits().at(place.sound, place.step), place)? {
        pattern.set_hit(place.sound, place.step, hit).map_err(Refused::from)?;
    }
    Ok(Outcome::default())
}
