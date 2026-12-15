// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Remembers which headings are open, by name.

use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenHeadings {
    names: HashSet<String>,
}

impl OpenHeadings {
    pub fn of(names: &[&str]) -> OpenHeadings {
        OpenHeadings { names: names.iter().map(|name| name.to_string()).collect() }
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
}
