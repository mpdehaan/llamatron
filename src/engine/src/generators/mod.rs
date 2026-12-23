// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators a clip's notes run through, a module for each kind of generator.

pub(crate) mod accompaniment;
pub(crate) mod arp;
pub(crate) mod auto_chord;
pub(crate) mod chords;
pub(crate) mod loose_timing;
pub(crate) mod musician;
pub mod parts;
pub(crate) mod phrasing;
pub(crate) mod timing;

use llamatron_math::{MersenneTwister, Rational};

use crate::clip::Clip;

/// The state a generator leaves a clip in, for the same track's next clip in its run to carry on from: a voicing's last
/// chord, or where a random generator's draws had reached.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GeneratorState {
    Voicing(Vec<i64>),
    Random(Box<MersenneTwister>),
}
use crate::error::Rendered;

/// Where a generator plays: the song's bar and beat, and the seed its place along a clip's generators gives, if the song has
/// one.
#[derive(Clone, Copy)]
pub(crate) struct GeneratorContext {
    pub(crate) bar: Rational,
    pub(crate) beat: Rational,
    pub(crate) seed: Option<i128>,
}

/// A generator made for one step of a clip's generators.
pub(crate) enum Generator {
    Chords(chords::ChordsGenerator),
    Arp(Box<arp::Arp>),
    Guitar(accompaniment::guitar::ChordedGuitar),
    KeysBand(accompaniment::keys_band::KeysBand),
    Timing(timing::TimingGenerator),
    Phrasing(phrasing::Phrasing),
    Musician(Box<musician::Musician>),
    /// A generator whose settings change no notes in the clip's generators.
    Unchanged,
}

impl Generator {
    pub(crate) fn generate(&mut self, clip: &Clip) -> Rendered<Clip> {
        match self {
            Generator::Chords(generator) => generator.generate(clip),
            Generator::Arp(generator) => generator.generate(clip),
            Generator::Guitar(generator) => generator.generate(clip),
            Generator::KeysBand(generator) => generator.generate(clip),
            Generator::Timing(generator) => generator.generate(clip),
            Generator::Phrasing(generator) => generator.generate(clip),
            Generator::Musician(generator) => generator.generate(clip),
            Generator::Unchanged => Ok(Clip { sounds: clip.resolved_sounds()?, ..clip.clone() }),
        }
    }

    /// The state the clip it made left it in, for the same track's next clip to carry on from.
    pub(crate) fn end_state(&self) -> Option<GeneratorState> {
        match self {
            Generator::Chords(generator) => generator.end_state().map(GeneratorState::Voicing),
            Generator::Arp(generator) => generator.end_state(),
            Generator::Guitar(_)
            | Generator::KeysBand(_)
            | Generator::Timing(_)
            | Generator::Phrasing(_)
            | Generator::Musician(_)
            | Generator::Unchanged => None,
        }
    }
}
