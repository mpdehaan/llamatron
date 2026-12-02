// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices `[` and `]` step a field through: in order, from the current one, stopping at the ends or going round.

use llamatron_names::units::HALVES;

use crate::fields::question::Question;
use crate::keys::stepping::offset_place;

/// What a step does at either end of a list of choices: stops there, or goes round to the other end, as a short fixed
/// cycle may.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndBehavior {
    Stop,
    GoRound,
}

/// The choices `[` and `]` step through, in order, the place of the current one, and what a step does at the ends.
pub struct Steps {
    pub(crate) choices: Vec<String>,
    pub(crate) current: usize,
    pub(crate) ends: EndBehavior,
}

impl Steps {
    /// Choices stepped from the current one, from the first where it is none of them, stopping at both ends.
    pub(crate) fn from(choices: Vec<String>, current: &str) -> Steps {
        let current = choices
            .iter()
            .position(|choice| choice == current)
            .unwrap_or(0);
        Steps {
            choices,
            current,
            ends: EndBehavior::Stop,
        }
    }

    /// The choices a picker of choices offers, from the one it opens on, stopping at both ends; none for an edit that is
    /// no picker of choices.
    pub(crate) fn of_picker(asked: Question) -> Option<Steps> {
        let Question::Choice {
            picks, opens_on, ..
        } = asked
        else {
            return None;
        };
        Some(Steps {
            choices: picks.into_iter().map(|pick| pick.value).collect(),
            current: opens_on,
            ends: EndBehavior::Stop,
        })
    }

    /// The choice a signed count of places from the current one; none where there are no choices.
    pub(crate) fn stepped(&self, offset: i64) -> Option<String> {
        let count = self.choices.len();
        let place = match self.ends {
            EndBehavior::Stop => offset_place(self.current, count, offset),
            EndBehavior::GoRound => {
                (self.current as i64 + offset).rem_euclid(count.max(1) as i64) as usize
            }
        };
        self.choices.get(place).cloned()
    }
}

/// The next value in a list, starting from the middle where the current one isn't there, stopping at both ends.
pub fn stepped(values: &[String], current: &str, offset: i64) -> String {
    let place = values
        .iter()
        .position(|value| value == current)
        .unwrap_or(values.len() / HALVES) as i64;
    values[(place + offset).clamp(0, values.len() as i64 - 1) as usize].clone()
}
