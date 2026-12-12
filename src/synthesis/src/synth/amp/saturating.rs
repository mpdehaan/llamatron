// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A saturating Amp's settings as an object, written once for the Transistor and the OTA: its Response and its Drive,
//! set only in the file, so that it draws no rows of its own. Each type says its name and its circuit.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::share;

use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::amp::{amp_layout, ota_vca, transistor, AmpCircuit, CompiledAmp};

/// A saturating circuit: its type's name, its kind, and its Response and Drive, each starting where the circuit does.
pub(crate) trait SaturatingCircuit: Clone + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const KIND: AmpCircuit;
    const RESPONSE: &'static SettingDeclaration<WholeKind>;
    const DRIVE: &'static SettingDeclaration<WholeKind>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Transistor;

impl SaturatingCircuit for Transistor {
    const NAME: &'static str = spec::TRANSISTOR;
    const KIND: AmpCircuit = AmpCircuit::Transistor;
    const RESPONSE: &'static SettingDeclaration<WholeKind> = &transistor::RESPONSE;
    const DRIVE: &'static SettingDeclaration<WholeKind> = &transistor::DRIVE;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ota;

impl SaturatingCircuit for Ota {
    const NAME: &'static str = spec::OTA_VCA;
    const KIND: AmpCircuit = AmpCircuit::Ota;
    const RESPONSE: &'static SettingDeclaration<WholeKind> = &ota_vca::RESPONSE;
    const DRIVE: &'static SettingDeclaration<WholeKind> = &ota_vca::DRIVE;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SaturatingAmp<C: SaturatingCircuit> {
    settings: Settings,
    circuit: PhantomData<C>,
}

pub(crate) type TransistorAmp = SaturatingAmp<Transistor>;
pub(crate) type OtaAmp = SaturatingAmp<Ota>;

impl<C: SaturatingCircuit> SaturatingAmp<C> {
    /// The Amp as the voice, or a mixer holding it open, plays it.
    pub(crate) fn compiled(&self) -> CompiledAmp {
        CompiledAmp::of(C::KIND, share(self.get(C::RESPONSE)), share(self.get(C::DRIVE)), 0.0)
    }
}

impl<C: SaturatingCircuit> HasSettings for SaturatingAmp<C> {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<C: SaturatingCircuit> HasLayout for SaturatingAmp<C> {
    fn of(settings: Settings) -> SaturatingAmp<C> {
        SaturatingAmp { settings, circuit: PhantomData }
    }

    fn layout() -> ObjectLayout<SaturatingAmp<C>> {
        amp_layout(vec![ObjectSetting::of(C::RESPONSE), ObjectSetting::of(C::DRIVE)])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(C::NAME)
    }
}
