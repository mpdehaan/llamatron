// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generators a clip's notes run through, a module for each kind of generator.

pub(crate) mod accompaniment;
pub(crate) mod arp;
pub(crate) mod auto_chord;
pub(crate) mod chords;
mod nearest_voicing;
mod note_limits;
pub mod parts;
pub(crate) mod timing;
pub(crate) mod voicing;

use llamatron_math::Rational;

use crate::clip::Clip;
use crate::error::Rendered;

/// Where a generator plays: the song's bar and beat, and the seed its place along a clip's generators gives, if the song has
/// one.
#[derive(Clone, Copy)]
pub(crate) struct GeneratorContext {
    pub(crate) bar: Rational,
    pub(crate) beat: Rational,
    pub(crate) seed: Option<i128>,
}

impl GeneratorContext {
    fn bar_start(&self, time: Rational) -> Rational {
        Rational::whole((time / self.bar).floor()) * self.bar
    }

    /// The start of the beat that a time is in. A bar starts on a beat.
    fn beat_start(&self, time: Rational) -> Rational {
        let bar_start = self.bar_start(time);
        bar_start + Rational::whole(((time - bar_start) / self.beat).floor()) * self.beat
    }
}

/// A generator made for one step of a clip's generators.
pub(crate) enum Generator {
    Chords(chords::ChordsGenerator),
    Arp(Box<arp::Arp>),
    Guitar(accompaniment::guitar::Guitar),
    KeysBand(accompaniment::keys_band::KeysBand),
    Voicing(voicing::Voicing),
    Timing(timing::TimingGenerator),
    /// A generator whose settings change no notes in the clip's generators.
    Unchanged,
}

impl Generator {
    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        match self {
            Generator::Chords(generator) => generator.generate(clip),
            Generator::Arp(generator) => generator.generate(clip),
            Generator::Guitar(generator) => generator.generate(clip),
            Generator::KeysBand(generator) => generator.generate(clip),
            Generator::Voicing(voicing) => voicing.generate(clip),
            Generator::Timing(generator) => generator.generate(clip),
            Generator::Unchanged => Ok(Clip { sounds: clip.resolved_sounds()?, ..clip.clone() }),
        }
    }
}
