// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A player's levels from section to section, as its Musician's Sections table says them: it sits out the kinds of
//! section the chart leaves it out of, and plays softer in those where the chart has it quiet throughout.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::choices::musician::SectionForm;
use llamatron_model::objects::generators::musician::{section, set_section, PLAYED, PLAYS};
use llamatron_model::objects::generators::GeneratorSettings;

use crate::band::Intensity;
use crate::chart::SectionKind;

/// The state a player plays a section of a kind in; None where it sits the section out.
pub(super) type SectionLevel = (SectionKind, Option<Intensity>);

/// Fills a Musician's Sections table from the levels its player has in the song's sections. A kind whose sections
/// differ plays whole, since the table has one row for a kind.
pub(super) fn fill_sections_table(
    musician: &mut GeneratorSettings,
    levels: &[SectionLevel],
) -> Result<(), ValueError> {
    for kind in SectionKind::ALL {
        let of_kind = levels.iter().filter(|(each, _)| each == kind);
        let of_kind: Vec<Option<Intensity>> = of_kind.map(|(_, level)| *level).collect();
        if of_kind.is_empty() {
            continue;
        }
        let word = kind.scene_section().word();
        let mut row = section(musician, word);
        row.set(&PLAYS, Some(of_kind.iter().any(Option::is_some)))?;
        row.set(&PLAYED, Some(form_of(&of_kind)))?;
        set_section(musician, word, &row)?;
    }
    Ok(())
}

/// How a player plays a kind of section, from its levels in the sections of the kind.
fn form_of(levels: &[Option<Intensity>]) -> SectionForm {
    let mut played = levels.iter().flatten().peekable();
    let is_quiet = played.peek().is_some() && played.all(|level| *level == Intensity::Quiet);
    match is_quiet {
        true => SectionForm::Softer,
        false => SectionForm::Whole,
    }
}
