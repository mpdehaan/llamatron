// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one place a key from the page becomes the tracker's name for it, for every key the spike found reaching the
//! page. A Command chord is the menu bar's and has no name here; any other key not listed is refused, never guessed.
//! Option is passed over, as the terminal passes it over: on some keyboards it gives a mark of its own, such as `#`.

use crate::keys::constants::{CONTROL_LETTERS, MARKS, NAMED_KEYS, SPACE, SPACE_BAR};
use crate::window::input::UiKeyStroke;

/// The tracker's name for a key, as its key tables name it; none for a key the window does not take.
pub fn tracker_key(stroke: &UiKeyStroke) -> Option<String> {
    let held = stroke.modifiers;
    if held.command {
        return None;
    }
    if held.control {
        let letter = stroke.key.to_lowercase();
        let named = CONTROL_LETTERS.iter().find(|(key, _)| *key == letter);
        return named.map(|(_, name)| (*name).to_string());
    }
    if stroke.key == SPACE_BAR {
        return Some(SPACE.to_string());
    }
    if let Some((_, plain, shifted)) = NAMED_KEYS.iter().find(|(key, _, _)| *key == stroke.key) {
        return Some(if held.shift { shifted } else { plain }.to_string());
    }
    let mut characters = stroke.key.chars();
    let single = characters.next().filter(|_| characters.next().is_none())?;
    let is_taken = single.is_ascii_alphanumeric() || MARKS.contains(single);
    is_taken.then(|| single.to_ascii_lowercase().to_string())
}
