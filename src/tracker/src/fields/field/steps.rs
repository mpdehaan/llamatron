// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices that `[` and `]` step through.

use crate::fields::question::Question;
use crate::keys::stepping::offset_place;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndBehavior {
    Stop,
    Wrap,
}

pub struct Steps {
    pub(crate) choices: Vec<String>,
    pub(crate) current: usize,
    pub(crate) ends: EndBehavior,
}

impl Steps {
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

    pub(crate) fn from_question(question: Question) -> Option<Steps> {
        let Question::Choice {
            picks, opens_on, ..
        } = question
        else {
            return None;
        };
        Some(Steps {
            choices: picks.into_iter().map(|pick| pick.value).collect(),
            current: opens_on,
            ends: EndBehavior::Stop,
        })
    }

    pub(crate) fn stepped(&self, offset: i64) -> Option<String> {
        let count = self.choices.len();
        let index = match self.ends {
            EndBehavior::Stop => offset_place(self.current, count, offset),
            EndBehavior::Wrap => {
                (self.current as i64 + offset).rem_euclid(count.max(1) as i64) as usize
            }
        };
        self.choices.get(index).cloned()
    }
}

/// Starts in the middle if the current value is not in the list. Stops at both ends.
pub fn stepped(values: &[String], current: &str, offset: i64) -> String {
    let index = values
        .iter()
        .position(|value| value == current)
        .unwrap_or(values.len() / 2) as i64;
    values[(index + offset).clamp(0, values.len() as i64 - 1) as usize].clone()
}
