// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The registry of the measures of a style's songs, by subject, in the order they are printed.

use super::band::BAND;
use super::contrast::CONTRAST;
use super::drums::DRUMS;
use super::growth::GROWTH;
use super::harmony::HARMONY;
use super::hook::HOOK;
use super::measure::MeasureGroup;
use super::moments::MOMENTS;
use super::phrases::PHRASES;
use super::signs::SIGNS;
use super::solos::SOLOS;
use super::variety::VARIETY;

pub(super) const REGISTRY: [&MeasureGroup; 11] = [
    &GROWTH, &MOMENTS, &HOOK, &PHRASES, &CONTRAST, &SOLOS, &BAND, &DRUMS, &HARMONY, &VARIETY,
    &SIGNS,
];
