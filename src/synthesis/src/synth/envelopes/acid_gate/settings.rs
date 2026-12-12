// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Acid gate's settings as an object: its Circuit, its Accent and the velocity a step is accented from, and on its
//! Modded circuit the classic modifications' sweep, decays and soft attack.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::{seconds, seconds_from_tenths, share};

use super::{
    AcidGate, ACCENT, ACCENT_DECAY, ACCENT_SWEEP, ACCENT_THRESHOLD, AMP_DECAY, CIRCUIT, SOFT_ATTACK,
};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::circuit::CircuitRevision;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope, SHORTEST_ATTACK, SHORTEST_TIME};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AcidGateEnvelope {
    settings: Settings,
}

impl AcidGateEnvelope {
    /// A classic modification's setting as the sound reads it: its own on the Modded circuit, and on Stock the
    /// circuit's own value, its start, whatever is written.
    fn modification(&self, key: &'static SettingDeclaration<WholeKind>) -> i64 {
        match self.get(&CIRCUIT) {
            CircuitRevision::Modded => self.get(key),
            CircuitRevision::Stock => key.default_value(),
        }
    }

    /// Whether the classic modifications show: only on the Modded circuit, since on Stock the circuit's own values play.
    fn is_modded(&self) -> bool {
        self.get(&CIRCUIT) == CircuitRevision::Modded
    }

    /// The envelope as the voice plays it, against the filter's resonance.
    pub(crate) fn compiled(&self, resonance: f64) -> CompiledEnvelope {
        CompiledEnvelope::AcidGate(AcidGate {
            accent: share(self.get(&ACCENT)),
            threshold: self.get(&ACCENT_THRESHOLD) as f64,
            sweep: share(self.modification(&ACCENT_SWEEP)),
            accent_decay: seconds(self.modification(&ACCENT_DECAY)).max(SHORTEST_TIME),
            amp_decay: seconds(self.modification(&AMP_DECAY)).max(SHORTEST_TIME),
            soft_attack: seconds_from_tenths(self.modification(&SOFT_ATTACK)).max(SHORTEST_ATTACK),
            resonance,
        })
    }
}

impl HasSettings for AcidGateEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for AcidGateEnvelope {
    fn of(settings: Settings) -> AcidGateEnvelope {
        AcidGateEnvelope { settings }
    }

    fn layout() -> ObjectLayout<AcidGateEnvelope> {
        envelope_layout(vec![
            ObjectSetting::of(&CIRCUIT),
            ObjectSetting::of(&ACCENT),
            ObjectSetting::of(&ACCENT_THRESHOLD),
            ObjectSetting::of(&ACCENT_SWEEP).when(AcidGateEnvelope::is_modded),
            ObjectSetting::of(&ACCENT_DECAY).when(AcidGateEnvelope::is_modded),
            ObjectSetting::of(&AMP_DECAY).when(AcidGateEnvelope::is_modded),
            ObjectSetting::of(&SOFT_ATTACK).when(AcidGateEnvelope::is_modded),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ACID_GATE)
    }
}
