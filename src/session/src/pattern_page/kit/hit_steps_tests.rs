// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What `[` and `]` leave of a hit of a kit, press by press, as they do on a gauge: a step back gives the hit it was,
//! also from either end of its lane.

use llamatron_model::objects::pattern::hit_edits::KitPlace;
use llamatron_model::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use llamatron_model::objects::pattern::kit_lanes::KitLane;

use crate::navigation::gesture::GestureOwner;
use crate::set_session::SetSession;
use crate::testing::constants::BEAT;
use crate::testing::starts::CaseStart;

/// `]` and `[`, as steps up.
const UP: i64 = 1;
const DOWN: i64 = -1;
/// The drum of the hit, by its note, and the step it is on.
const SOUND: i64 = 36;
const STEP: usize = 0;
/// The velocity that the page steps a hit at the Default velocity from as a case begins.
const PAGE_VELOCITY: i64 = 100;

/// A hit with a velocity of its own that always plays, and one at the Default velocity that plays at a chance.
const fn with_velocity(velocity: i64) -> Option<KitHit> {
    Some(KitHit { velocity: HitVelocity::Own(velocity), ..NEW_HIT })
}

const fn with_chance(chance: i64) -> Option<KitHit> {
    Some(KitHit { chance: Some(chance), ..NEW_HIT })
}

/// The lane stepped, the hit there first, and each press with the hit after it.
type StepCase = (KitLane, Option<KitHit>, &'static [(i64, Option<KitHit>)]);

const CASES: &[StepCase] = &[
    (
        KitLane::Velocity,
        with_velocity(125),
        &[(UP, with_velocity(127)), (DOWN, with_velocity(125)), (DOWN, with_velocity(120))],
    ),
    (
        KitLane::Velocity,
        with_velocity(120),
        &[
            (UP, with_velocity(125)),
            (UP, with_velocity(127)),
            (UP, with_velocity(127)),
            (DOWN, with_velocity(125)),
        ],
    ),
    (
        KitLane::Velocity,
        with_velocity(3),
        &[(DOWN, with_velocity(1)), (DOWN, with_velocity(1)), (UP, with_velocity(3))],
    ),
    (
        KitLane::Velocity,
        with_velocity(127),
        &[(UP, with_velocity(127)), (DOWN, with_velocity(122))],
    ),
    (
        KitLane::Velocity,
        Some(NEW_HIT),
        &[
            (UP, with_velocity(105)),
            (UP, with_velocity(110)),
            (DOWN, with_velocity(105)),
            (DOWN, Some(NEW_HIT)),
            (DOWN, with_velocity(95)),
        ],
    ),
    (KitLane::Velocity, None, &[(DOWN, with_velocity(95)), (UP, None)]),
    (
        KitLane::Chance,
        with_chance(99),
        &[(UP, Some(NEW_HIT)), (UP, Some(NEW_HIT)), (DOWN, with_chance(99))],
    ),
    (KitLane::Accent, None, &[(UP, None), (DOWN, None)]),
];

/// The hit's place in the set's kit pattern on a lane, as the page names it now.
fn hit_place(session: &SetSession, lane: KitLane) -> KitPlace {
    let velocity = session.navigation.trail().top().pattern.velocity();
    KitPlace { name: BEAT.to_string(), sound: SOUND, step: STEP, lane, velocity }
}

/// A session with a hit put on the place, or none there.
fn session_with(hit: Option<KitHit>) -> SetSession {
    let mut session = CaseStart::Arrange.page().expect("the tests' set");
    let put = session.edit(|scope, _| {
        let pattern = scope.setlist.pattern_mut(BEAT);
        let set = pattern.map(|pattern| pattern.set_hit(SOUND, STEP, hit));
        Ok(set.transpose()?)
    });
    assert!(put.is_ok_and(|set| set.is_some()), "the kit's pattern takes the hit");
    session.navigation.trail_mut().top_mut().pattern.keep_velocity(PAGE_VELOCITY);
    session
}

#[test]
fn a_step_back_gives_the_hit_it_was_also_from_the_end_of_its_lane() {
    for (lane, first, presses) in CASES {
        let mut session = session_with(*first);
        for (count, (direction, expected)) in presses.iter().enumerate() {
            let place = hit_place(&session, *lane);
            session.step_hit(GestureOwner::Press, &place, *direction);
            let hit = place.hit(session.document.setlist());
            assert_eq!(hit, *expected, "{lane:?} from {first:?}, press {}", count + 1);
        }
    }
}
