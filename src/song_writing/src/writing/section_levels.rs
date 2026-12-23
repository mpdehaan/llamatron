// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A player's levels from section to section, as its Musician's Sections table says them: it sits out the kinds of
//! section the chart leaves it out of, and plays softer in those where the chart has it quiet throughout beside a
//! player that is not.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::objects::choices::musician::SectionForm;
use llamatron_model::objects::generators::musician::{section, set_section, PLAYED, PLAYS};
use llamatron_model::objects::generators::GeneratorSettings;

use crate::band::{Intensity, RhythmPlayer};
use crate::chart::{Chart, Section, SectionKind};

/// Fills a Musician's Sections table from the levels its player has in a song's sections. A kind whose sections
/// differ plays whole, since the table has one row for a kind.
pub(super) fn fill_sections_table(
    musician: &mut GeneratorSettings,
    chart: &Chart,
    player: RhythmPlayer,
) -> Result<(), ValueError> {
    for kind in SectionKind::ALL {
        let levels = levels_in(chart, player, *kind);
        if levels.is_empty() {
            continue;
        }
        let word = kind.scene_section().word();
        let mut row = section(musician, word);
        row.set(&PLAYS, Some(levels.iter().any(Option::is_some)))?;
        row.set(&PLAYED, Some(form_in(chart, player, *kind)))?;
        set_section(musician, word, &row)?;
    }
    Ok(())
}

/// The states the Energy of a song's sections of a kind gives a player, in order, whatever lower state it comes in at,
/// which its part says already; None for a section it sits out.
fn levels_in(chart: &Chart, player: RhythmPlayer, kind: SectionKind) -> Vec<Option<Intensity>> {
    let state = |section: &Section| {
        let played = chart.level_of(player, section)?;
        Some(chart.state_by_energy(player, section).unwrap_or(played))
    };
    chart.sections.iter().filter(|section| section.part == kind).map(state).collect()
}

/// How a player plays a kind of section all through a song: softer where it is quiet throughout and another player of
/// the band is not, since a band all of whose players are quiet has none to play under, and how loud the whole band is
/// is the scene's.
pub(super) fn form_in(chart: &Chart, player: RhythmPlayer, kind: SectionKind) -> SectionForm {
    let is_quiet = |player| {
        let levels = levels_in(chart, player, kind);
        levels.iter().flatten().all(|level| *level == Intensity::Quiet)
    };
    let plays = levels_in(chart, player, kind).iter().any(Option::is_some);
    let members = (0..chart.band.len()).map(RhythmPlayer::Member);
    let is_band_quiet = members.chain([RhythmPlayer::Drummer]).all(is_quiet);
    match plays && is_quiet(player) && !is_band_quiet {
        true => SectionForm::Softer,
        false => SectionForm::Whole,
    }
}
