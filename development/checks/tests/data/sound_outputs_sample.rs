// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the computer's outputs check's test: each line the check must report carries the mark `flagged`.

use cpal::traits::HostTrait; // flagged
use llamatron_backend::protocol::live::SoundOutput;
use llamatron_backend::sender::coremidi::destination_names;

struct Ports {
    client: Option<coremidi::Client>, // flagged
}

fn host() -> usize {
    cpal::default_host().output_devices().count() // flagged
}

fn is_heard(output: &SoundOutput) -> bool {
    matches!(output, SoundOutput::Device(_))
}

fn quiet() -> SoundOutput {
    SoundOutput::Silent
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_out_loud() {
        let output = SoundOutput::Device(None); // flagged
        assert!(is_heard(&output) && destination_names().is_empty());
    }
}
