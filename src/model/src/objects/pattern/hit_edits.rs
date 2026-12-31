// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's grid's edits of the hit of one voice on one step: as operations, a hit put or taken away, put, taken away,
//! its number in a lane typed, its accent flipped, its velocity that of a new hit again, its chance cleared, or the hit
//! moved to another step or sound; and its number in a lane stepped.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;

use crate::addresses::scope::EditScope;
use crate::commands::dialog::Answer;
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::objects::pattern::kit_hits::{KitHit, PLAIN_HIT};
use crate::objects::pattern::kit_lanes::KitLane;
use crate::objects::pattern::Pattern;
use crate::objects::setlist::Setlist;

/// The hit a kit's grid's cursor is on: the pattern, the voice's sound and the step, the lane `[`, `]` and a typed
/// number change, and the velocity a new hit has there.
#[derive(Clone, Debug, PartialEq)]
pub struct KitPlace {
    pub name: String,
    pub sound: i64,
    pub step: usize,
    pub lane: KitLane,
    pub velocity: i64,
}

/// A sound's step, where a hit is dragged from or to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitCell {
    pub sound: i64,
    pub step: usize,
}

/// A hit dragged by the pointer, moved on the pattern as it was when the drag began, so that each step of the drag
/// replaces the one before and a hit passed over is left as it was.
#[derive(Clone, Debug, PartialEq)]
pub struct HitDrag {
    pub name: String,
    pub before: Pattern,
    pub from: HitCell,
    pub to: HitCell,
}

/// What an edit leaves on the hit's step: a hit or none; or no change at all, such as a step of a hit not there.
type HitChange = Option<Option<KitHit>>;

pub static MOVE_HIT: Operation = Operation::on_cell(|scope, request, _| {
    let Target::HitDrag(drag) = &request.target else { return Ok(Outcome::default()) };
    let Some(pattern) = scope.setlist.pattern_mut(&drag.name) else {
        return Ok(Outcome::default());
    };
    *pattern = drag.before.clone();
    move_hit(pattern, drag.from, drag.to)?;
    Ok(Outcome::default())
});

/// The hit on a cell put on another with its velocity, its accent and its chance, in place of one there.
fn move_hit(pattern: &mut Pattern, from: HitCell, to: HitCell) -> Result<(), Refused> {
    let Some(hit) = pattern.hits().at(from.sound, from.step) else { return Ok(()) };
    pattern.set_hit(from.sound, from.step, None)?;
    pattern.set_hit(to.sound, to.step, Some(hit))?;
    Ok(())
}

/// Space or ENTER on the voices: a hit put on the step, or the hit there taken away.
pub static PUT_OR_TAKE_HIT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| match hit {
        Some(_) => Ok(Some(None)),
        None => Ok(Some(Some(place.new_hit()))),
    })
});

/// Space on the Velocity or the Chance lane of a step with no hit: a hit put there.
pub static PUT_HIT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| Ok(hit.is_none().then_some(Some(place.new_hit()))))
});

/// `Bksp` on the voices: the hit taken away.
pub static ERASE_HIT: Operation =
    Operation::on_cell(|scope, request, _| on_hit(scope, request, |_, _| Ok(Some(None))));

/// Space or ENTER on the Accent lane: the hit's accent flipped; on a step with no hit, an accented hit put there.
pub static FLIP_ACCENT: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| {
        let hit = hit.unwrap_or(place.new_hit());
        Ok(Some(Some(KitHit { accent: !hit.accent, ..hit })))
    })
});

/// `Bksp` on the Velocity lane: the hit's velocity that of a new hit again.
pub static RESET_VELOCITY: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, place| {
        Ok(hit.map(|hit| Some(KitHit { velocity: place.velocity, ..hit })))
    })
});

/// `Bksp` on the Chance lane: the hit's chance cleared, so that it always plays.
pub static CLEAR_CHANCE: Operation = Operation::on_cell(|scope, request, _| {
    on_hit(scope, request, |hit, _| Ok(hit.map(|hit| Some(KitHit { chance: None, ..hit }))))
});

/// A number typed into the lane, answered as the request's text, written to the hit, one past the lane's range taking
/// its nearer end; refused where the text is no whole number.
pub static TYPE_HIT_NUMBER: Operation = Operation::on_cell(|scope, request, _| {
    let Some(Answer::Text(text)) = request.answers.first() else {
        return Ok(Outcome::default());
    };
    on_hit(scope, request, |hit, place| {
        let Some(hit) = place.edited_hit(hit) else { return Ok(None) };
        let (lowest, highest) = place.lane.range();
        let number = WholeRange { lowest, highest }.whole(text)?;
        Ok(Some(Some(place.lane.with_number(hit, number))))
    })
});

impl KitPlace {
    /// The hit there; none where the step has none or the set does not have the pattern.
    pub fn hit(&self, set: &Setlist) -> Option<KitHit> {
        set.pattern(&self.name)?.hits().at(self.sound, self.step)
    }

    /// A hit put where none was.
    fn new_hit(&self) -> KitHit {
        KitHit { velocity: self.velocity, ..PLAIN_HIT }
    }

    /// The hit a change of the lane's number acts on: the step's, or a new hit where a chance or a velocity set on a
    /// step with none puts one; none for the Accent lane on a step with no hit.
    fn edited_hit(&self, hit: Option<KitHit>) -> Option<KitHit> {
        match self.lane {
            KitLane::Velocity | KitLane::Chance => Some(hit.unwrap_or(self.new_hit())),
            KitLane::Accent => hit,
        }
    }

    /// The hit there after so many steps of `]` in the lane, of `[` where negative, limited to the lane's range, a new
    /// hit's number stepped where the step has none; none where the lane steps no hit.
    pub fn stepped_hit(&self, hit: Option<KitHit>, steps: i64) -> Option<KitHit> {
        let edited = self.edited_hit(hit)?;
        let (lowest, highest) = self.lane.range();
        let number = self.lane.number(edited) + steps * self.lane.stride();
        let number = number.clamp(lowest, highest);
        Some(self.lane.with_number(edited, number))
    }

    /// Step the hit there in its lane by so many steps of `]`, of `[` where negative.
    pub fn step_hit(&self, scope: &mut EditScope<'_>, steps: i64) -> Result<(), Refused> {
        self.change_hit(scope, |hit| Ok(Some(self.stepped_hit(hit, steps))))
    }

    /// Change the hit there as an edit decides from it, through the pattern's own methods; nothing for a pattern the set
    /// does not have, or an edit that changes nothing.
    fn change_hit(
        &self,
        scope: &mut EditScope<'_>,
        edit: impl FnOnce(Option<KitHit>) -> Result<HitChange, Refused>,
    ) -> Result<(), Refused> {
        let Some(pattern) = scope.setlist.pattern_mut(&self.name) else { return Ok(()) };
        if let Some(hit) = edit(pattern.hits().at(self.sound, self.step))? {
            pattern.set_hit(self.sound, self.step, hit)?;
        }
        Ok(())
    }
}

/// The hit a request's place names changed as an edit decides from the hit there; nothing for a request of anything else.
fn on_hit(
    scope: &mut EditScope<'_>,
    request: &Request,
    edit: impl FnOnce(Option<KitHit>, &KitPlace) -> Result<HitChange, Refused>,
) -> Result<Outcome, Refused> {
    if let Target::Hit(place) = &request.target {
        place.change_hit(scope, |hit| edit(hit, place))?;
    }
    Ok(Outcome::default())
}
