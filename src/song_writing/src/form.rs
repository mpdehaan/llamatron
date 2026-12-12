// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's form: its sections in order, each a kind of section and its length in bars (WIZ-57). A subgenre lists
//! the forms its songs take; a person may change, add, copy, move and remove sections.

use crate::chart::SectionKind;

/// The fewest and the most bars a person may give a section.
pub(crate) const FEWEST_BARS: usize = 1;
pub(crate) const MOST_BARS: usize = 64;

/// One section of a form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormSection {
    pub part: SectionKind,
    pub(crate) bars: usize,
}

/// A form as a subgenre's file lists it.
pub(crate) type Form = &'static [FormSection];

/// A section of a kind and a length, as a subgenre's file writes it.
pub const fn section(part: SectionKind, bars: usize) -> FormSection {
    FormSection { part, bars }
}

/// The verses a song of one section has at the least: the A A B A of a verse with a refrain.
const REFRAIN_FORM_VERSES: usize = 3;

/// A form made a verse with a refrain (WIZ-59.52): its choruses and pre-choruses left out, since the verse carries the
/// refrain; at least three verses, the first said again after itself where there are fewer; and a bridge before the
/// last verse where it has none, as long as that verse.
/// The bars of a pre-chorus a form is given: half an eight-bar verse, the research's standard.
const PRE_CHORUS_BARS: usize = 4;

/// A form with a pre-chorus of four bars before each chorus that follows a verse.
pub(crate) fn with_pre_choruses(form: &[FormSection]) -> Vec<FormSection> {
    let mut given = Vec::new();
    for (place, each) in form.iter().enumerate() {
        let after_a_verse =
            place.checked_sub(1).is_some_and(|before| form[before].part == SectionKind::Verse);
        if each.part == SectionKind::Chorus && after_a_verse {
            given.push(section(SectionKind::PreChorus, PRE_CHORUS_BARS));
        }
        given.push(*each);
    }
    given
}

pub fn refrain_form(form: &[FormSection]) -> Vec<FormSection> {
    let mut kept: Vec<FormSection> = form
        .iter()
        .copied()
        .filter(|each| each.part != SectionKind::Chorus && each.part != SectionKind::PreChorus)
        .collect();
    let Some(first_verse) = kept.iter().position(|each| each.part == SectionKind::Verse) else {
        return kept;
    };
    while verse_count(&kept) < REFRAIN_FORM_VERSES {
        kept.insert(first_verse + 1, kept[first_verse]);
    }
    if !kept.iter().any(|each| each.part == SectionKind::Bridge) {
        add_bridge(&mut kept);
    }
    kept
}

fn verse_count(form: &[FormSection]) -> usize {
    form.iter().filter(|each| each.part == SectionKind::Verse).count()
}

/// A bridge before the form's last verse, as long as that verse.
fn add_bridge(form: &mut Vec<FormSection>) {
    let Some(last_verse) = form.iter().rposition(|each| each.part == SectionKind::Verse) else {
        return;
    };
    let bars = form[last_verse].bars;
    form.insert(last_verse, section(SectionKind::Bridge, bars));
}
