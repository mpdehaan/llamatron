// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's form: its sections in order, each a kind of section and its length in bars (WIZ-57). A subgenre lists
//! the forms its songs take; a person may change, add, copy, move and remove sections.

use crate::chart::SectionKind;
use crate::chorus_tune::CHORUS_TUNE_BARS;
use crate::pre_chorus_tune::PRE_CHORUS_BARS;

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

/// A form made a verse with a refrain (WIZ-59.52), since the verse contains the refrain: the chorus after each verse left
/// out with its pre-chorus, and every other chorus made a verse, so that the song comes back to its refrain wherever the
/// form came back to its chorus and ends on it; each verse whole statements of the refrain; at least three verses, the first said again after itself where there are
/// fewer; and a bridge before the last verse where it has none, as long as that verse.
pub fn refrain_form(form: &[FormSection]) -> Vec<FormSection> {
    let mut refrains = with_verses_for_choruses(form);
    let Some(first_verse) = refrains.iter().position(|each| each.part == SectionKind::Verse) else {
        return refrains;
    };
    while verse_count(&refrains) < REFRAIN_FORM_VERSES {
        refrains.insert(first_verse + 1, refrains[first_verse]);
    }
    if !refrains.iter().any(|each| each.part == SectionKind::Bridge) {
        add_bridge(&mut refrains);
    }
    refrains
}

/// A form without its pre-choruses and the chorus after each verse, each other chorus a verse, as long as the form's
/// first where it has one.
fn with_verses_for_choruses(form: &[FormSection]) -> Vec<FormSection> {
    let first_verse = form.iter().find(|each| each.part == SectionKind::Verse);
    let mut refrains = Vec::new();
    let mut follows_verse = false;
    for each in form.iter().filter(|each| each.part != SectionKind::PreChorus) {
        match each.part {
            SectionKind::Verse => refrains.push(refrain_verse(each.bars)),
            SectionKind::Chorus if follows_verse => {}
            SectionKind::Chorus => refrains.push(refrain_verse(first_verse.unwrap_or(each).bars)),
            _ => refrains.push(*each),
        }
        follows_verse = each.part == SectionKind::Verse;
    }
    refrains
}

/// A verse of as many whole statements of the refrain as a length has room for, at least one.
fn refrain_verse(bars: usize) -> FormSection {
    let statements = (bars / CHORUS_TUNE_BARS).max(1);
    section(SectionKind::Verse, statements * CHORUS_TUNE_BARS)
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
