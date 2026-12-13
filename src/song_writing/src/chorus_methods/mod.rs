// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Competing ways to write a chorus's tune, each a whole writer from a different school, so that they can be heard
//! side by side and the ones that sound best offered (`.claude/notes/music_theory/HOOK_AND_CHORUS.md`, "Competing
//! Methods, Each a Whole Writer"). Each writes four two-bar lines over the chorus's chords, a bar each, the first
//! line its hook, and none scores and throws away what it writes.

pub mod chord_lock;
pub mod expectation;
pub mod lines;
pub(crate) mod mixed;
pub(crate) mod motif;
pub mod operations;
pub mod plans;
pub(crate) mod skeleton;
pub mod stock;
pub mod twelve_bar;
pub(crate) mod words;
pub mod writer;

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;
use llamatron_strings::labels;

use crate::chorus_methods::expectation::ExpectationWriter;
use crate::chorus_methods::mixed::MixedWriter;
use crate::chorus_methods::plans::{written_chorus, ChorusInputs, LINE_PLANS};
use crate::chorus_methods::stock::StockWriter;
use crate::chorus_methods::writer::Writer;

/// A school's way of writing a chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// A small cell grown into the hook, and each line made from the hook by an operation (Schoenberg, Caplin).
    MotifAndOperations,
    /// A slow line of structural notes over the chords, decorated with passing and neighbor notes (Forte, Everett).
    SkeletonThenDecoration,
    /// Each note drawn from what a listener expects next, one expectation broken once (Narmour, Huron, Temperley).
    ListenerExpectation,
    /// The style's own short formulas, joined (Titon, van der Merwe).
    StockFigures,
    /// An imagined title's stresses set the rhythm, then the goal note and its approach (Pattison, Perricone).
    WordsFirst,
}

impl Method {
    /// The chorus's tune over its chords, a bar each, its free choices drawn from the generator.
    pub fn chorus(self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        match self {
            Method::MotifAndOperations => motif::chorus(chords, generator),
            Method::SkeletonThenDecoration => skeleton::chorus(chords, generator),
            Method::ListenerExpectation => {
                let writer = ExpectationWriter::drawn(KeyScale::Major, generator);
                planned_chorus(&writer, chords, generator)
            }
            Method::StockFigures => {
                planned_chorus(&StockWriter::on(KeyScale::Major), chords, generator)
            }
            Method::WordsFirst => words::chorus(chords, generator),
        }
    }
}

/// A chorus by a writer, to a line plan drawn among them all.
fn planned_chorus(
    writer: &dyn Writer,
    chords: &[Numeral],
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let request = ChorusInputs::new(chords, writer, *generator.choice(&LINE_PLANS));
    written_chorus(&request, generator)
}

/// The writer a subgenre's choruses are written by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChorusWriter {
    StockFigures,
    Expectation,
    /// The hook from the stock figures, the other lines from expectation.
    StockHookExpectedRest,
}

/// The writers, in the order a person is offered them, each by the name a person sees.
impl ClosedSet for ChorusWriter {
    const ALL: &'static [ChorusWriter] = &[
        ChorusWriter::StockFigures,
        ChorusWriter::Expectation,
        ChorusWriter::StockHookExpectedRest,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_WRITER_STOCK_FIGURES,
        labels::MSG_WIZARD_WRITER_EXPECTATION,
        labels::MSG_WIZARD_WRITER_MIXED,
    ];
}

impl ChorusWriter {
    /// The writer for one chorus on a scale, with whatever it draws for itself drawn.
    pub(crate) fn writer(
        self,
        scale: KeyScale,
        generator: &mut MersenneTwister,
    ) -> Box<dyn Writer> {
        match self {
            ChorusWriter::StockFigures => Box::new(StockWriter::on(scale)),
            ChorusWriter::Expectation => Box::new(ExpectationWriter::drawn(scale, generator)),
            ChorusWriter::StockHookExpectedRest => Box::new(MixedWriter::drawn(scale, generator)),
        }
    }
}
