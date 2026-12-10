// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An envelope of an attack and a release alone, played by the ADSR's sound: the AR, whose note falls at once, and the
//! ASR, which holds full while the key is held. Written once for both; each says its own settings and shape.

use std::marker::PhantomData;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;

use crate::settings::{part_data, Whole, Written};
use crate::synth::envelopes::adsr::{compiled, Shape, Stages};
use crate::synth::envelopes::{envelope_tab, EnvelopePart, ATTACK_CURVE};
use crate::Setting;

/// What makes a two-stage envelope the AR or the ASR: its type's name, how it shapes its note, and its settings.
pub trait TwoStageKind: Clone + Copy + std::fmt::Debug + PartialEq + 'static {
    const NAME: &'static str;
    const SHAPE: Shape;
    const ATTACK: &'static Setting;
    const RELEASE: &'static Setting;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoStageEnvelope<K: TwoStageKind> {
    attack: Whole,
    attack_curve: Whole,
    release: Whole,
    kind: PhantomData<K>,
}

impl<K: TwoStageKind> TwoStageEnvelope<K> {
    /// Its attack, in milliseconds.
    pub fn attack(&self) -> i64 {
        self.attack.played()
    }

    pub fn set_attack(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.attack.set(milliseconds)
    }

    /// How its attack curves, from -100 (a swell) to 100 (a punch).
    pub fn attack_curve(&self) -> i64 {
        self.attack_curve.played()
    }

    pub fn set_attack_curve(&mut self, curve: Option<i64>) -> Result<(), Refusal> {
        self.attack_curve.set(curve)
    }

    /// Its release, in milliseconds.
    pub fn release(&self) -> i64 {
        self.release.played()
    }

    pub fn set_release(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.release.set(milliseconds)
    }

    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        let (attack, curve, release) =
            (self.attack.as_read(), self.attack_curve.as_read(), self.release.as_read());
        compiled(Stages::two(attack, curve, release), K::SHAPE)
    }
}

impl<K: TwoStageKind> Edited for TwoStageEnvelope<K> {
    fn from_data(data: &Data) -> TwoStageEnvelope<K> {
        TwoStageEnvelope {
            attack: Whole::read(K::ATTACK, data),
            attack_curve: Whole::read(&ATTACK_CURVE, data),
            release: Whole::read(K::RELEASE, data),
            kind: PhantomData,
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.attack.write(&mut written);
        self.attack_curve.write(&mut written);
        self.release.write(&mut written);
        part_data(K::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<TwoStageEnvelope<K>, ()>> {
        envelope_tab(vec![
            self.attack.row(|o: &TwoStageEnvelope<K>| &o.attack, |o, v| o.set_attack(v)),
            self.attack_curve
                .row(|o: &TwoStageEnvelope<K>| &o.attack_curve, |o, v| o.set_attack_curve(v)),
            self.release.row(|o: &TwoStageEnvelope<K>| &o.release, |o, v| o.set_release(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::spec;
    use crate::synth::envelopes::ar::Ar;
    use crate::synth::envelopes::asr::Asr;
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::{play, spec};
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn an_ar_and_an_asr_come_back_from_their_data_with_defaults_left_out() {
        let long_release = 1500;
        let set = part_of(spec::AR, &[(spec::RELEASE, Data::whole(long_release))]);
        a_round_trip_keeps_what_is_set::<TwoStageEnvelope<Ar>>(&set);
        let starting = TwoStageEnvelope::<Asr>::from_data(&part_of(spec::ASR, &[]));
        assert_eq!(starting.to_data(), part_of(spec::ASR, &[]));
    }

    #[test]
    fn an_ars_attack_curve_refuses_more_than_a_full_punch() {
        let mut ar = TwoStageEnvelope::<Ar>::from_data(&part_of(spec::AR, &[]));
        let (full_punch, past_it) = (100, 101);
        assert!(ar.set_attack_curve(Some(full_punch)).is_ok());
        assert!(ar.set_attack_curve(Some(past_it)).is_err());
        assert_eq!(ar.attack_curve(), full_punch);
    }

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
