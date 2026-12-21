// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An envelope of an attack and a fall alone, played by the ADSR's sound: the AD, whose note decays at once, and the
//! AR, which holds full while the key is held and then releases. Written once for both; each says its own settings
//! and shape.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::seconds;

use crate::registry::part_heading;
use crate::synth::envelopes::adsr::{compiled, EnvelopeStages, Stages};
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope, ATTACK, ATTACK_CURVE};

/// What makes a two-stage envelope the AD or the AR: its type's name, how it shapes its note, and the setting of the
/// time its note falls over (the AD's Decay, the AR's Release).
pub(crate) trait TwoStageKind: Clone + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const SHAPE: EnvelopeStages;
    const FALL: &'static Setting<WholeKind>;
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
        let (curve, fall) = (self.get(&ATTACK_CURVE) as f64, seconds(self.get(K::FALL)));
        compiled(Stages::two(attack, curve, fall), K::SHAPE)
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
            ObjectSetting::of(K::FALL),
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

    /// An AD rises over its attack and falls over its decay at once, held or not, and ends; an AR holds full while
    /// its note is held, whatever sustain its spec carries.
    #[test]
    fn an_ad_falls_after_its_attack_and_an_ar_holds_full() {
        let (attack, fall, sustain) = (10, 100, 30);
        let shaped = |kind: &str, fall_key: &'static str| {
            compiled(&spec(&[
                (spec::TYPE, Data::text(kind)),
                (spec::ATTACK, Data::whole(attack)),
                (fall_key, Data::whole(fall)),
                (spec::SUSTAIN, Data::whole(sustain)),
            ]))
        };
        let (ad_levels, ad_done) = play(&shaped(spec::AD, spec::DECAY), None, 1.0);
        let peak = ad_levels.iter().cloned().fold(0.0_f64, f64::max);
        let (half_a_second, near_top, near_silent, full) = (500, 0.95, 0.01, 0.99);
        assert!(
            peak > near_top && ad_levels[half_a_second] < near_silent && ad_done,
            "an AD falls while held and ends"
        );
        let (ar_levels, _) = play(&shaped(spec::AR, spec::RELEASE), None, 1.0);
        assert!(
            ar_levels[half_a_second] > full,
            "an AR holds full while held, not at the sustain set"
        );
    }
}
