// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the next heading for PgUp and PgDn.

use crate::keys::stepping::StepWay;

pub(crate) fn heading_from<P: Copy + PartialOrd>(
    headings: &[P],
    position: P,
    step: StepWay,
) -> Option<P> {
    match step {
        StepWay::Forward => headings.iter().find(|heading| **heading > position).copied(),
        StepWay::Back => headings.iter().rfind(|heading| **heading < position).copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pgup_and_pgdn_go_between_headings_and_stop_at_both_ends() {
        let headings = [2, 6, 9];
        let between = 4;
        let first = 2;
        let last = 9;
        let next = 6;
        assert_eq!(heading_from(&headings, between, StepWay::Forward), Some(next));
        assert_eq!(heading_from(&headings, between, StepWay::Back), Some(first));
        assert_eq!(heading_from(&headings, last, StepWay::Forward), None);
        assert_eq!(heading_from(&headings, first, StepWay::Back), None);
    }
}
