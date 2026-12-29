// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a kind of generator plays on a track whose instrument a hand frets, such as a Guitar: always on where it is built
//! into the track, and in the instrument's own tuning.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;
use llamatron_synthesis::synth::oscillators::{NotePlacer, TuningSetting};

use crate::objects::generators::GeneratorSettings;

/// What a kind of generator declares to play through a fretted instrument: the heading of its first column on the
/// instrument's page, what one built into such a track starts as, the setting of the tuning it plays in, and the tuning
/// that some settings play in, None where they do not play as a hand does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HandPlaying {
    pub(crate) heading: &'static str,
    pub(crate) start: fn() -> Option<GeneratorSettings>,
    pub(crate) tuning: fn() -> &'static TuningSetting,
    pub(crate) tuning_played: fn(&GeneratorSettings) -> Option<OpenTuning>,
}

impl HandPlaying {
    /// A generator's settings as they play through an instrument: in the instrument's tuning where they name none, or
    /// one that it cannot be in.
    pub(crate) fn tuned_by(
        &self,
        mut settings: GeneratorSettings,
        placer: &NotePlacer,
    ) -> GeneratorSettings {
        let setting = (self.tuning)();
        if settings.own(setting).is_some_and(|tuning| !placer.can_be_in(tuning)) {
            settings.unset(setting);
        }
        settings.settings_mut().set_start(setting, &placer.hand().tuning);
        settings
    }

    /// The settings that a track plays its own generator by: those stored, else those it starts as, in the instrument's
    /// tuning alone.
    pub(crate) fn of_track(
        &self,
        stored: Option<GeneratorSettings>,
        placer: &NotePlacer,
    ) -> Option<GeneratorSettings> {
        let mut settings = stored.or_else(self.start)?;
        settings.unset((self.tuning)());
        Some(self.tuned_by(settings, placer))
    }
}
