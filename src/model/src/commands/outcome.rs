// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an operation gives once applied, for a front end to show: where the focus goes after, and a notice.

/// An operation's outcome: where the focus goes after it, where it moves, and a notice that must not be missed, where
/// it gives one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub focus_after: Option<FocusAfter>,
    pub notice: Option<Notice>,
}

/// Where the focus goes after an operation: a step of the pattern it changed, counted from 0, so that it stays on the
/// same note; or the top of the pattern's rows, where it replaced them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusAfter {
    Step(usize),
    Top,
}

/// A notice: its title over its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: &'static str,
    pub lines: Vec<String>,
}

impl Outcome {
    /// The outcome moving the focus to a step, where it gives one.
    pub fn at_step(step: Option<usize>) -> Outcome {
        Outcome { focus_after: step.map(FocusAfter::Step), notice: None }
    }

    /// The outcome giving a notice.
    pub fn with_notice(title: &'static str, lines: Vec<String>) -> Outcome {
        Outcome { focus_after: None, notice: Some(Notice { title, lines }) }
    }
}
