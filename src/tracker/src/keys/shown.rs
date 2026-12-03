// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Key bindings as a page or dialog offers them, with the text that the legend shows.

use llamatron_names::keys;
use llamatron_strings::legends;

use crate::keybindings::{Binding, KeyClass, Keys};
use crate::keys::stepping::Step;

#[derive(Clone, Debug)]
pub struct KeyItem {
    pub binding: &'static Binding,
    pub owner: &'static KeyClass,
    pub keys: Vec<&'static str>,
    pub label: String,
    pub what: String,
    pub shown: bool,
}

impl KeyItem {
    pub fn of(owner: &'static KeyClass, binding: &'static Binding) -> KeyItem {
        KeyItem {
            binding,
            owner,
            keys: keys_of(&binding.keys),
            label: binding.name.to_string(),
            what: binding.what.to_string(),
            shown: owner.is_in_legend(binding),
        }
    }

    pub fn saying(mut self, what: &str) -> KeyItem {
        self.what = what.to_string();
        self
    }

    pub fn named(mut self, label: &str) -> KeyItem {
        self.label = label.to_string();
        self
    }

    pub fn with_keys(mut self, keys: Vec<&'static str>) -> KeyItem {
        self.keys = keys;
        self
    }

    /// Compares the bindings' addresses, because two bindings may have the same keys and text.
    pub fn is(&self, binding: &'static Binding) -> bool {
        std::ptr::eq(self.binding, binding)
    }

    pub fn step_of(&self, key: &str) -> Step {
        match &self.binding.keys {
            Keys::Steps { back, .. } if back.contains(&key) => Step::Back,
            _ => Step::Forward,
        }
    }

    fn place_in_class(&self) -> usize {
        self.owner.position(self.binding).unwrap_or(usize::MAX)
    }
}

pub fn keys_of(keys: &Keys) -> Vec<&'static str> {
    match keys {
        Keys::One(key) => vec![*key],
        Keys::Many(keys) => keys.to_vec(),
        Keys::Steps { back, forward } => back.iter().chain(forward.iter()).copied().collect(),
    }
}

pub fn first_key(binding: &Binding) -> &'static str {
    keys_of(&binding.keys)[0]
}

pub fn step_key(binding: &Binding, step: Step) -> &'static str {
    match (&binding.keys, step) {
        (Keys::Steps { back, .. }, Step::Back) => back[0],
        (Keys::Steps { forward, .. }, Step::Forward) => forward[0],
        _ => first_key(binding),
    }
}

pub fn in_order(owner: &'static KeyClass, items: Vec<KeyItem>) -> Vec<KeyItem> {
    let mut result = Vec::new();
    let mut run: Vec<KeyItem> = Vec::new();
    for item in items {
        if std::ptr::eq(item.owner, owner) {
            run.push(item);
        } else {
            run.sort_by_key(KeyItem::place_in_class);
            result.append(&mut run);
            result.push(item);
        }
    }
    run.sort_by_key(KeyItem::place_in_class);
    result.append(&mut run);
    result
}

pub fn arrows_joined(items: Vec<KeyItem>) -> Vec<KeyItem> {
    let up_down = items
        .iter()
        .position(|item| item.label == legends::KeyName::UP_DOWN);
    let left_right = items
        .iter()
        .position(|item| item.label == legends::KeyName::LEFT_RIGHT);
    let (Some(up_down), Some(left_right)) = (up_down, left_right) else {
        return items;
    };
    if items[up_down].what != items[left_right].what {
        return items;
    }
    let mut joined = Vec::new();
    for (place, mut item) in items.into_iter().enumerate() {
        if place == left_right {
            continue;
        }
        if place == up_down {
            item.label = legends::KeyName::ARROWS.to_string();
        }
        joined.push(item);
    }
    joined
}

pub fn pressed_key(name: &str) -> String {
    match name {
        keys::RECORDED_PLUS => keys::PLUS.to_string(),
        keys::RECORDED_MINUS => keys::MINUS.to_string(),
        keys::RECORDED_SLASH => keys::SLASH.to_string(),
        keys::DELETE => keys::BACKSPACE.to_string(),
        _ if name.chars().count() == 1 => name.to_lowercase(),
        _ => name.to_string(),
    }
}
