// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Remembers which headings are open, and finds the next heading for PgUp and PgDn.

use std::collections::HashSet;

use crate::keys::stepping::Step;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenHeadings {
    names: HashSet<String>,
}

impl OpenHeadings {
    pub fn of(names: &[&str]) -> OpenHeadings {
        OpenHeadings {
            names: names.iter().map(|name| name.to_string()).collect(),
        }
    }

    pub fn is_open(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    pub fn toggle(&mut self, name: &str) {
        if !self.names.remove(name) {
            self.names.insert(name.to_string());
        }
    }
}

pub fn heading_from<P: Copy + PartialOrd>(headings: &[P], position: P, step: Step) -> Option<P> {
    match step {
        Step::Forward => headings
            .iter()
            .find(|heading| **heading > position)
            .copied(),
        Step::Back => headings
            .iter()
            .rfind(|heading| **heading < position)
            .copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_turns_over_and_is_remembered_by_name() {
        let name = "Advanced";
        let mut open = OpenHeadings::default();
        assert!(!open.is_open(name));
        open.toggle(name);
        assert!(open.is_open(name));
        open.toggle(name);
        assert!(!open.is_open(name));
        assert!(OpenHeadings::of(&[name]).is_open(name));
    }

    #[test]
    fn pgup_and_pgdn_go_between_headings_and_stop_at_both_ends() {
        let headings = [2, 6, 9];
        let between = 4;
        let first = 2;
        let last = 9;
        let next = 6;
        assert_eq!(heading_from(&headings, between, Step::Forward), Some(next));
        assert_eq!(heading_from(&headings, between, Step::Back), Some(first));
        assert_eq!(heading_from(&headings, last, Step::Forward), None);
        assert_eq!(heading_from(&headings, first, Step::Back), None);
    }
}
