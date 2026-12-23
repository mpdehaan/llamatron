// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Transistor amp: a discrete transistor VCA, warming its loudest notes. Its settings are its own
//! circuit's, set only in the file.

pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::pictures;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// Where this circuit's Response, from linear to exponential, and its Drive start, in percent.
const STARTING_RESPONSE: i64 = 30;
const STARTING_DRIVE: i64 = 25;

pub(crate) static RESPONSE: Setting<WholeKind> =
    declared::percent(spec::RESPONSE, synth_text::MSG_RESPONSE, STARTING_RESPONSE);
pub(crate) static DRIVE: Setting<WholeKind> =
    declared::percent(spec::DRIVE, synth_text::MSG_DRIVE, STARTING_DRIVE);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    pictures::opening(MovedBy::Only(const { &[RESPONSE.id()] })),
    pictures::sine(MovedBy::Only(const { &[DRIVE.id()] })),
]);

pub(crate) static TRANSISTOR: Part = Part {
    name: spec::TRANSISTOR,
    shown_name: text::MSG_TRANSISTOR_NAME,
    offers: super::OFFERS,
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
