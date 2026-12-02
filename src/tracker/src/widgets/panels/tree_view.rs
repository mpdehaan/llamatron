// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tree view: headings that open and close over their rows, remembered by name for the session, Space and ENTER
//! turning a heading over, and PgUp and PgDn going to the heading before or after the cursor, stopping at both ends.

use std::collections::HashSet;

use crate::keys::stepping::Step;

/// Which of a tree's headings are open, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenHeadings {
    names: HashSet<String>,
}

impl OpenHeadings {
    /// A tree with these headings open.
    pub fn of(names: &[&str]) -> OpenHeadings {
        OpenHeadings {
            names: names.iter().map(|name| name.to_string()).collect(),
        }
    }

    /// Whether a heading is open.
    pub fn is_open(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// A heading opened where closed and closed where open.
    pub fn toggle(&mut self, name: &str) {
        if !self.names.remove(name) {
            self.names.insert(name.to_string());
        }
    }
}

/// The heading PgUp or PgDn goes to from a place, among the places of a tree's headings: the first after it going
/// forward, the last before it going back, or none at either end, where the cursor stays.
pub fn heading_from(headings: &[usize], place: usize, step: Step) -> Option<usize> {
    match step {
        Step::Forward => headings.iter().find(|each| **each > place).copied(),
        Step::Back => headings.iter().rfind(|each| **each < place).copied(),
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
