// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1's settings as an object: its tone (Mode, Source, Harmonics, Spread, Morph, Fold and Grain) and its hit
//! (Attack, Hold, Decay, Curve, and while it is bent its Bend and Bend time).

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::shown::Visibility;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::waves::WaveSource;
use super::{
    text, ATTACK, BEND, BEND_TIME, CURVE, DECAY, FOLD, HARMONICS, HOLD, MODE, MORPH, SOURCE, SPREAD,
};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Whole, Written};
use crate::synth::oscillators::grain::GRAIN;
use crate::synth::oscillators::{column, oscillators_tab, CompiledOscillators, OscillatorSettings};

/// How the hit plays: its pitch bent down, its tones pushed into metal, or plain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlitchDrumMode {
    Bent,
    Metal,
    Normal,
}

impl ClosedSet for GlitchDrumMode {
    const ALL: &'static [GlitchDrumMode] =
        &[GlitchDrumMode::Bent, GlitchDrumMode::Metal, GlitchDrumMode::Normal];
    const WORDS: &'static [&'static str] = &[spec::BENT, spec::METAL, spec::NORMAL];
}

impl ClosedSet for WaveSource {
    const ALL: &'static [WaveSource] =
        &[WaveSource::Waves, WaveSource::Pulses, WaveSource::Bits, WaveSource::Folds];
    const WORDS: &'static [&'static str] = &[spec::WAVES, spec::PULSES, spec::BITS, spec::FOLDS];
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlitchDrumOscillators {
    mode: Chosen<GlitchDrumMode>,
    source: Chosen<WaveSource>,
    harmonics: Whole,
    spread: Whole,
    morph: Whole,
    fold: Whole,
    grain: Whole,
    attack: Whole,
    hold: Whole,
    decay: Whole,
    curve: Whole,
    bend: Whole,
    bend_time: Whole,
}

impl GlitchDrumOscillators {
    pub fn mode(&self) -> GlitchDrumMode {
        self.mode.played()
    }

    pub fn set_mode(&mut self, mode: Option<GlitchDrumMode>) -> Result<(), Refusal> {
        self.mode.set(mode)
    }

    pub fn source(&self) -> WaveSource {
        self.source.played()
    }

    pub fn set_source(&mut self, source: Option<WaveSource>) -> Result<(), Refusal> {
        self.source.set(source)
    }

    /// How much of the higher tones sounds, in percent.
    pub fn harmonics(&self) -> i64 {
        self.harmonics.played()
    }

    pub fn set_harmonics(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.harmonics.set(percent)
    }

    /// How far the tones spread from harmonic toward a drumhead's and a bell's, in percent.
    pub fn spread(&self) -> i64 {
        self.spread.played()
    }

    pub fn set_spread(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.spread.set(percent)
    }

    /// How far each tone's wave morphs into the next, in percent.
    pub fn morph(&self) -> i64 {
        self.morph.played()
    }

    pub fn set_morph(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.morph.set(percent)
    }

    /// How hard the tones fold back on themselves, in percent.
    pub fn fold(&self) -> i64 {
        self.fold.played()
    }

    pub fn set_fold(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.fold.set(percent)
    }

    /// The Grain's steps a cycle, 0 for none.
    pub fn grain(&self) -> i64 {
        self.grain.played()
    }

    pub fn set_grain(&mut self, steps: Option<i64>) -> Result<(), Refusal> {
        self.grain.set(steps)
    }

    /// Where the attack stands, from noise through a pop to slow, in percent.
    pub fn attack(&self) -> i64 {
        self.attack.played()
    }

    pub fn set_attack(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.attack.set(percent)
    }

    /// How long the hit holds before it decays, in milliseconds.
    pub fn hold(&self) -> i64 {
        self.hold.played()
    }

    pub fn set_hold(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.hold.set(milliseconds)
    }

    /// How long the hit takes to decay, in milliseconds.
    pub fn decay(&self) -> i64 {
        self.decay.played()
    }

    pub fn set_decay(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.decay.set(milliseconds)
    }

    /// How the decay curves, in percent.
    pub fn curve(&self) -> i64 {
        self.curve.played()
    }

    pub fn set_curve(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.curve.set(percent)
    }

    /// How far the pitch starts above the note while it is bent, in half steps.
    pub fn bend(&self) -> i64 {
        self.bend.played()
    }

    pub fn set_bend(&mut self, half_steps: Option<i64>) -> Result<(), Refusal> {
        self.bend.set(half_steps)
    }

    /// How long the bend takes, in milliseconds.
    pub fn bend_time(&self) -> i64 {
        self.bend_time.played()
    }

    pub fn set_bend_time(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.bend_time.set(milliseconds)
    }

    fn is_bent(&self) -> bool {
        self.mode() == GlitchDrumMode::Bent
    }
}

impl SavedObject for GlitchDrumOscillators {
    fn from_data(data: &Data) -> GlitchDrumOscillators {
        GlitchDrumOscillators {
            mode: Chosen::read(&MODE, data),
            source: Chosen::read(&SOURCE, data),
            harmonics: Whole::read(&HARMONICS, data),
            spread: Whole::read(&SPREAD, data),
            morph: Whole::read(&MORPH, data),
            fold: Whole::read(&FOLD, data),
            grain: Whole::read(&GRAIN, data),
            attack: Whole::read(&ATTACK, data),
            hold: Whole::read(&HOLD, data),
            decay: Whole::read(&DECAY, data),
            curve: Whole::read(&CURVE, data),
            bend: Whole::read(&BEND, data),
            bend_time: Whole::read(&BEND_TIME, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.mode.write(&mut written);
        self.source.write(&mut written);
        for number in [
            &self.harmonics,
            &self.spread,
            &self.morph,
            &self.fold,
            &self.grain,
            &self.attack,
            &self.hold,
            &self.decay,
            &self.curve,
            &self.bend,
            &self.bend_time,
        ] {
            number.write(&mut written);
        }
        part_data(spec::GLITCH_DRUM, written)
    }

    fn tabs(&self) -> Vec<Tab<GlitchDrumOscillators, ()>> {
        type Drum = GlitchDrumOscillators;
        let tone = vec![
            self.mode.row(|drum: &Drum| &drum.mode, Drum::set_mode),
            self.source.row(|drum: &Drum| &drum.source, Drum::set_source),
            self.harmonics.row(|drum: &Drum| &drum.harmonics, Drum::set_harmonics),
            self.spread.row(|drum: &Drum| &drum.spread, Drum::set_spread),
            self.morph.row(|drum: &Drum| &drum.morph, Drum::set_morph),
            self.fold.row(|drum: &Drum| &drum.fold, Drum::set_fold),
            self.grain.row(|drum: &Drum| &drum.grain, Drum::set_grain),
        ];
        let mut bend = self.bend.row(|drum: &Drum| &drum.bend, Drum::set_bend);
        bend.shown = Visibility::when(Drum::is_bent);
        let mut bend_time = self.bend_time.row(|drum: &Drum| &drum.bend_time, Drum::set_bend_time);
        bend_time.shown = Visibility::when(Drum::is_bent);
        let hit = vec![
            self.attack.row(|drum: &Drum| &drum.attack, Drum::set_attack),
            self.hold.row(|drum: &Drum| &drum.hold, Drum::set_hold),
            self.decay.row(|drum: &Drum| &drum.decay, Drum::set_decay),
            self.curve.row(|drum: &Drum| &drum.curve, Drum::set_curve),
            bend,
            bend_time,
        ];
        oscillators_tab(vec![
            column(Some(text::MSG_TONE_HEADING), tone),
            column(Some(text::MSG_HIT_HEADING), hit),
        ])
    }
}

impl OscillatorSettings for GlitchDrumOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn glitch_drums_settings_come_back_from_their_data_with_defaults_left_out() {
        let (harmonics, decay) = (70, 1200);
        let metal = part_of(
            spec::GLITCH_DRUM,
            &[
                (spec::MODE, Data::text(spec::METAL)),
                (spec::SOURCE, Data::text(spec::BITS)),
                (spec::HARMONICS, Data::whole(harmonics)),
                (spec::DECAY, Data::whole(decay)),
            ],
        );
        a_round_trip_keeps_what_is_set::<GlitchDrumOscillators>(&metal);
        let defaults = part_of(spec::GLITCH_DRUM, &[(spec::MODE, Data::text(spec::BENT))]);
        assert_eq!(
            GlitchDrumOscillators::from_data(&defaults).to_data(),
            part_of(spec::GLITCH_DRUM, &[])
        );
    }

    #[test]
    fn glitch_drums_decay_refuses_a_time_past_its_longest() {
        let mut drum = GlitchDrumOscillators::from_data(&part_of(spec::GLITCH_DRUM, &[]));
        let longest = super::super::LONGEST_DECAY_MS;
        assert!(drum.set_decay(Some(longest)).is_ok());
        assert!(drum.set_decay(Some(longest + 1)).is_err());
        assert_eq!(drum.decay(), longest);
    }
}
