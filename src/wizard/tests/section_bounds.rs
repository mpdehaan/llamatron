// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every section's notes stay inside it: in songs of every subgenre, no note of a section's tune or of the lead's own
//! line sounds past the section's end, as a groove-and-chant chorus once did, its tie running off its pattern.

use llamatron_wizard::chart::{Chart, Choices};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::subgenre::TICKS_IN_A_BAR;

const SEEDS: std::ops::Range<i64> = 1..13;

/// Where a section's latest note ends past the section, a description of it; None where every note stays inside.
fn overrun_of(chart: &Chart, seed: i64) -> Option<String> {
    chart.sections.iter().find_map(|section| {
        let end = section.bars() * TICKS_IN_A_BAR;
        let latest = section
            .tune
            .iter()
            .chain(&section.solo)
            .map(|note| note.end())
            .max()?;
        let name = chart.subgenre.name;
        (latest > end).then(|| {
            format!(
                "{name}, seed {seed}, {:?} {}: {latest} past {end}",
                section.part, section.number
            )
        })
    })
}

#[test]
fn no_note_sounds_past_its_sections_end() {
    for subgenre in SUBGENRES {
        for seed in SEEDS {
            let overrun = overrun_of(&Chart::write(&Choices::new(subgenre, seed)), seed);
            assert_eq!(overrun, None);
        }
    }
}
