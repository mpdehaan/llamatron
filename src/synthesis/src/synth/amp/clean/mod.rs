// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Clean amp: a perfect VCA, its Character pushing it up to five times harder into a soft limit, its level held
//! for a note at full level. Its settings are its own
//! circuit's, set only in the file.

mod settings;
pub(crate) mod text;

use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

pub(crate) use self::settings::CleanAmp;
use super::pictures;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::text as synth_text;
use crate::{declared, Part};

/// How Env 1 opens a Clean amp, from linear to exponential, and how hard its Character pushes it into its soft limit.
pub(crate) static RESPONSE: Setting<WholeKind> =
    declared::percent(spec::RESPONSE, synth_text::MSG_RESPONSE, 0);
pub(crate) static AMP_CHARACTER: Setting<WholeKind> =
    declared::percent(spec::AMP_CHARACTER, text::MSG_AMP_CHARACTER, 0);

pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[
    pictures::opening(MovedBy::Only(const { &[RESPONSE.id()] })),
    pictures::sine(MovedBy::Only(const { &[AMP_CHARACTER.id()] })),
]);

pub static CLEAN: Part = Part {
    name: spec::CLEAN,
    shown_name: text::MSG_CLEAN_NAME,
    offers: super::OFFERS,
    unhooks: &[],
};

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::dsp::smoother::SETTLED;
    use crate::synth::amp::testing::{amp, loudest, FULL, LINEAR};
    use crate::synth::amp::{compiled, AmpLevel, AmpState};

    /// A Clean amp's Character at full rounds off a loud note, its peak under the sine's own, and brings a quiet one up,
    /// since its level is held for a note at full level.
    #[test]
    fn a_clean_amps_character_rounds_off_loud_notes() {
        let warm = compiled(&Data::Map(vec![
            (spec::TYPE.into(), spec::CLEAN.into()),
            (spec::AMP_CHARACTER.into(), Data::whole(FULL)),
        ]));
        let (quiet, loud, open) = (0.05, 1.0, 1.0);
        let (squashed, brought_up) = (0.9, 2.0);
        assert!(loudest(&warm, loud, open) < loud * squashed);
        assert!(loudest(&warm, quiet, open) > quiet * brought_up);
    }

    /// Clean at a linear Response is the signal times its opening; an exponential Response opens it later.
    #[test]
    fn a_clean_amp_is_the_signal_times_its_opening() {
        let (signal, half) = (0.8, 0.5);
        let opening = AmpLevel { level: half, moved: 1.0, edit_left: SETTLED };
        let mut state = AmpState::default();
        let linear = amp(spec::CLEAN, LINEAR, 0);
        assert_eq!(linear.process(&mut state, signal, opening), signal * half);
        let exponential = amp(spec::CLEAN, FULL, 0);
        assert!(exponential.process(&mut state, signal, opening) < signal * half);
    }
}
