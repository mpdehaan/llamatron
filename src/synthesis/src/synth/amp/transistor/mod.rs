// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Transistor amp: the classic monosynths' discrete VCA, warming its loudest notes. Its settings are its own
//! circuit's, set only in the file.

use super::{text, DRIVE, RESPONSE};
use crate::constants::spec;
use crate::{Layout, Offers, Part, Preset};

pub static TRANSISTOR: Part = Part {
    name: spec::TRANSISTOR,
    shown_name: text::MSG_TRANSISTOR_NAME,
    settings: &[&RESPONSE, &DRIVE],
    layout: Layout::Items(&[]),
    starts_on: &[(spec::RESPONSE, Preset::Whole(30))],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::amp::testing::{amp, loudest, LINEAR};

    /// A Transistor amp squashes a loud note harder than a quiet one and is silent when shut; an OTA saturates too.
    #[test]
    fn a_transistor_amp_warms_loud_notes_and_is_silent_when_shut() {
        let drive = 50;
        let (quiet, loud, open, shut) = (0.05, 1.0, 1.0, 0.0);
        let transistor = amp(spec::TRANSISTOR, LINEAR, drive);
        let quiet_gain = loudest(&transistor, quiet, open) / quiet;
        let loud_gain = loudest(&transistor, loud, open) / loud;
        let squashed = 0.9;
        assert!(loud_gain < quiet_gain * squashed, "{loud_gain} against {quiet_gain}");
        assert_eq!(loudest(&transistor, loud, shut), 0.0, "nothing leaks when shut");
        let ota = amp(spec::OTA_VCA, LINEAR, drive);
        assert!(loudest(&ota, loud, open) / loud < loudest(&ota, quiet, open) / quiet);
    }
}
