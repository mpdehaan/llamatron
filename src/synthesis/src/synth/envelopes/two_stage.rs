// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An envelope of an attack and a release alone, played by the ADSR's sound: the AR, whose note falls at once, and the
//! ASR, which holds full while the key is held. Written once for both; each says its own settings and shape.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::seconds;

use crate::registry::part_heading;
use crate::synth::envelopes::adsr::{compiled, EnvelopeStages, Stages};
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope, ATTACK, ATTACK_CURVE, RELEASE};

/// What makes a two-stage envelope the AR or the ASR: its type's name, and how it shapes its note.
pub(crate) trait TwoStageKind: Clone + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const SHAPE: EnvelopeStages;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TwoStageEnvelope<K: TwoStageKind> {
    settings: Settings,
    kind: PhantomData<K>,
}

impl<K: TwoStageKind> TwoStageEnvelope<K> {
    /// The envelope as the voice plays it.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        let attack = seconds(self.get(&ATTACK));
        let (curve, release) = (self.get(&ATTACK_CURVE) as f64, seconds(self.get(&RELEASE)));
        compiled(Stages::two(attack, curve, release), K::SHAPE)
    }
}

impl<K: TwoStageKind> HasSettings for TwoStageEnvelope<K> {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<K: TwoStageKind> HasLayout for TwoStageEnvelope<K> {
    fn of(settings: Settings) -> TwoStageEnvelope<K> {
        TwoStageEnvelope { settings, kind: PhantomData }
    }

    fn layout() -> ObjectLayout<TwoStageEnvelope<K>> {
        envelope_layout(vec![
            ObjectSetting::of(&ATTACK),
            ObjectSetting::of(&ATTACK_CURVE),
            ObjectSetting::of(&RELEASE),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(K::NAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::{play, spec};

    /// An AR rises over its attack and falls over its release at once, held or not, and ends; an ASR holds full while
    /// its note is held, whatever sustain its spec carries.
    #[test]
    fn an_ar_falls_after_its_attack_and_an_asr_holds_full() {
        let (attack, release, sustain) = (10, 100, 30);
        let shaped = |kind: &str| {
            compiled(
                &spec(&[
                    (spec::TYPE, Data::text(kind)),
                    (spec::ATTACK, Data::whole(attack)),
                    (spec::RELEASE, Data::whole(release)),
                    (spec::SUSTAIN, Data::whole(sustain)),
                ]),
                0.0,
            )
        };
        let (ar_levels, ar_done) = play(&shaped(spec::AR), None, 1.0);
        let peak = ar_levels.iter().cloned().fold(0.0_f64, f64::max);
        let (half_a_second, near_top, near_silent, full) = (500, 0.95, 0.01, 0.99);
        assert!(
            peak > near_top && ar_levels[half_a_second] < near_silent && ar_done,
            "an AR falls while held and ends"
        );
        let (asr_levels, _) = play(&shaped(spec::ASR), None, 1.0);
        assert!(
            asr_levels[half_a_second] > full,
            "an ASR holds full while held, not at the sustain set"
        );
    }
}
