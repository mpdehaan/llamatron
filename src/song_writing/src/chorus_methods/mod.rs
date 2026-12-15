// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The writers of a chorus's tune, each a whole writer from a different school, offered by the ones that sound best
//! (`.claude/notes/music_theory/HOOK_AND_CHORUS.md`, "Competing Methods, Each a Whole Writer"). Each writes four
//! two-bar lines over the chorus's chords, a bar each, the first line its hook, and none scores and throws away what
//! it writes.

pub mod chord_lock;
pub mod expectation;
pub mod lines;
pub(crate) mod mixed;
pub mod operations;
pub mod plans;
pub mod stock;
pub mod twelve_bar;
pub mod writer;

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::KeyScale;
use llamatron_strings::labels;

use crate::chorus_methods::expectation::ExpectationWriter;
use crate::chorus_methods::mixed::MixedWriter;
use crate::chorus_methods::stock::StockWriter;
use crate::chorus_methods::writer::Writer;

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
