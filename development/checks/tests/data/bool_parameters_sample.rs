// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check for bool parameters: each line with a parameter the check must report carries the mark
//! `flagged`.

fn cursor_mark(selected: bool) -> &'static str { // flagged
    if selected { MSG_CURSOR } else { MSG_NONE }
}

fn write_step(
    step: Step,
    is_tied: bool, // flagged
    is_played: bool, // flagged
) -> Step {
    step.tied(is_tied).played(is_played)
}

trait Drawing {
    fn draw(&self, is_chosen: bool); // flagged
}

impl Drawing for Clip {
    fn draw(&self, is_chosen: bool) { // flagged
        self.place(is_chosen);
    }
}

/// A trait the program does not define says its own parameters.
impl Serializer for Writer {
    fn serialize_bool(self, value: bool) -> Result<(), WriteError> {
        self.write_word(value)
    }
}

/// Methods that store the value they are given.
impl Light {
    fn set_lit(&mut self, is_lit: bool) {
        self.is_lit = is_lit;
    }
    fn store(&mut self, is_lit: bool) {
        self.is_lit = is_lit;
    }
}

/// A closure's parameter, a bool given back, and one inside another type.
fn lights(states: &[bool], state: Option<bool>) -> bool {
    states.iter().any(|lit: &bool| *lit) || state.is_some()
}

#[cfg(test)]
mod tests {
    fn light(is_lit: bool) -> Light {
        Light { is_lit }
    }
}
