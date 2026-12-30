// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What `[` and `]` leave of a hit of a kit, press by press, as they do on a gauge: a step back gives the number it was,
//! also from either end of its lane; a hit at the Default velocity has a velocity of its own from the first step, and so
//! has the hit put on a step with none, which stays there.

use llamatron_model::objects::pattern::hit_edits::KitPlace;
use llamatron_model::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use llamatron_model::objects::pattern::kit_lanes::KitLane;

use crate::history::HistoryDirection;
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

/// A hit with a velocity of its own that always plays, and one at the Default velocity that plays at a chance.
const fn with_velocity(velocity: i64) -> Option<KitHit> {
    Some(KitHit { velocity: HitVelocity::Own(velocity), ..NEW_HIT })
}

const fn with_chance(chance: i64) -> Option<KitHit> {
    Some(KitHit { chance: Some(chance), ..NEW_HIT })
}

/// A hit stepped: its lane, the hit there first, the velocity that the page steps a hit at the Default velocity from as
/// the case begins, and each press with the hit after it.
struct StepCase {
    lane: KitLane,
    first: Option<KitHit>,
    page_velocity: i64,
    presses: &'static [(i64, Option<KitHit>)],
}

const CASES: &[StepCase] = &[
    StepCase {
        lane: KitLane::Velocity,
        first: with_velocity(125),
        page_velocity: 100,
        presses: &[
            (UP, with_velocity(127)),
            (DOWN, with_velocity(125)),
            (DOWN, with_velocity(120)),
        ],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: with_velocity(120),
        page_velocity: 100,
        presses: &[
            (UP, with_velocity(125)),
            (UP, with_velocity(127)),
            (UP, with_velocity(127)),
            (DOWN, with_velocity(125)),
        ],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: with_velocity(3),
        page_velocity: 100,
        presses: &[(DOWN, with_velocity(1)), (DOWN, with_velocity(1)), (UP, with_velocity(3))],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: with_velocity(127),
        page_velocity: 100,
        presses: &[(UP, with_velocity(127)), (DOWN, with_velocity(122))],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: Some(NEW_HIT),
        page_velocity: 100,
        presses: &[
            (UP, with_velocity(105)),
            (UP, with_velocity(110)),
            (DOWN, with_velocity(105)),
            (DOWN, with_velocity(100)),
            (DOWN, with_velocity(95)),
        ],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: Some(NEW_HIT),
        page_velocity: 100,
        presses: &[(DOWN, with_velocity(95)), (UP, with_velocity(100)), (UP, with_velocity(105))],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: Some(NEW_HIT),
        page_velocity: 127,
        presses: &[(UP, with_velocity(127)), (DOWN, with_velocity(122))],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: None,
        page_velocity: 100,
        presses: &[
            (UP, with_velocity(105)),
            (DOWN, with_velocity(100)),
            (DOWN, with_velocity(95)),
            (UP, with_velocity(100)),
        ],
    },
    StepCase {
        lane: KitLane::Velocity,
        first: None,
        page_velocity: 100,
        presses: &[(DOWN, with_velocity(95)), (UP, with_velocity(100))],
    },
    StepCase {
        lane: KitLane::Chance,
        first: None,
        page_velocity: 100,
        presses: &[(DOWN, with_chance(99)), (UP, Some(NEW_HIT))],
    },
    StepCase {
        lane: KitLane::Chance,
        first: with_chance(99),
        page_velocity: 100,
        presses: &[(UP, Some(NEW_HIT)), (UP, Some(NEW_HIT)), (DOWN, with_chance(99))],
    },
    StepCase {
        lane: KitLane::Chance,
        first: Some(NEW_HIT),
        page_velocity: 100,
        presses: &[(DOWN, with_chance(99)), (UP, Some(NEW_HIT))],
    },
    StepCase {
        lane: KitLane::Accent,
        first: None,
        page_velocity: 100,
        presses: &[(UP, None), (DOWN, None)],
    },
];

/// The hit's place in the set's kit pattern on a lane, as the page names it now.
fn hit_place(session: &SetSession, lane: KitLane) -> KitPlace {
    let velocity = session.navigation.trail().top().pattern.velocity();
    KitPlace { name: BEAT.to_string(), sound: SOUND, step: STEP, lane, velocity }
}

/// A session with a case's first hit put on the place, or none there.
fn session_at(case: &StepCase) -> SetSession {
    let mut session = CaseStart::Arrange.page().expect("the tests' set");
    let put = session.edit(|scope, _| {
        let pattern = scope.setlist.pattern_mut(BEAT);
        let set = pattern.map(|pattern| pattern.set_hit(SOUND, STEP, case.first));
        Ok(set.transpose()?)
    });
    assert!(put.is_ok_and(|set| set.is_some()), "the kit's pattern takes the hit");
    session.navigation.trail_mut().top_mut().pattern.store_velocity(case.page_velocity);
    session
}

/// `]` or `[` pressed on the hit in a lane, and the hit it leaves.
fn press(session: &mut SetSession, lane: KitLane, direction: i64) -> Option<KitHit> {
    let place = hit_place(session, lane);
    session.step_hit(GestureOwner::Press, &place, direction);
    place.hit(session.document.setlist())
}

#[test]
fn a_step_back_gives_the_number_the_hit_had_also_from_the_end_of_its_lane() {
    for case in CASES {
        let mut session = session_at(case);
        for (count, (direction, expected)) in case.presses.iter().enumerate() {
            let hit = press(&mut session, case.lane, *direction);
            let (lane, first) = (case.lane, case.first);
            assert_eq!(hit, *expected, "{lane:?} from {first:?}, press {}", count + 1);
        }
    }
}

#[test]
fn one_undo_after_the_steps_on_a_hit_gives_back_the_hit_it_was_before_them() {
    let is_changed =
        |case: &&StepCase| case.presses.last().is_some_and(|(_, last)| *last != case.first);
    for case in CASES.iter().filter(is_changed) {
        let mut session = session_at(case);
        let steps = session.document.undo_step_count();
        for (direction, _) in case.presses {
            press(&mut session, case.lane, *direction);
        }
        assert_eq!(session.document.undo_step_count(), steps + 1, "one undo step");
        session.step_history(HistoryDirection::Undo);
        let hit = hit_place(&session, case.lane).hit(session.document.setlist());
        assert_eq!(hit, case.first, "{:?}", case.lane);
    }
}
