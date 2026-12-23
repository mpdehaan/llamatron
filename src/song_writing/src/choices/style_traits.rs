// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits that tell a style from the others, as the line under the Subgenre says them: of those a song of the style
//! plays, the ones the fewest styles mark.

use std::sync::LazyLock;

use llamatron_strings::named;
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::traits::{MSG_CLAUSE_JOIN, MSG_TRAITS_OF_PLAYER};

use crate::chart::Chart;
use crate::choices::WizardChoices;
use crate::genres::SUBGENRES;
use crate::subgenre::Subgenre;
use crate::traits::given::{given_rhythms, GivenRhythm, RhythmPlayer};
use crate::traits::row_levels::drummer_row_label;
use crate::traits::Trait;

/// The most traits the line names.
const MOST_TRAITS: usize = 3;
/// The seed of the song of each style that says which traits the style plays.
const SEED: i64 = 1;

/// The line of each style, in the styles' registered order, made once: it follows from the styles alone.
static LINES: LazyLock<Vec<String>> =
    LazyLock::new(|| SUBGENRES.iter().map(|style| style_line(style)).collect());

/// The style's line; empty for one that is not registered.
pub(crate) fn traits_line(style: &Subgenre) -> String {
    let place = SUBGENRES.iter().position(|each| each.name == style.name);
    place.and_then(|place| LINES.get(place)).cloned().unwrap_or_default()
}

/// The traits that tell a style from the others, each player with its own: "organ: driving eighths; kick: pushed".
fn style_line(style: &'static Subgenre) -> String {
    let mut players: Vec<(String, Vec<&'static str>)> = Vec::new();
    for (player, marked) in telling_traits(style) {
        match players.iter_mut().find(|(name, _)| *name == player) {
            Some((_, labels)) => labels.push(marked.label()),
            None => players.push((player, vec![marked.label()])),
        }
    }
    let clause = |(player, labels): &(String, Vec<&'static str>)| {
        let traits = listed(labels);
        let slots = [(fill::NAME, player.as_str().into()), (fill::WHAT, traits.as_str().into())];
        named(MSG_TRAITS_OF_PLAYER, &slots)
    };
    players.iter().map(clause).collect::<Vec<String>>().join(MSG_CLAUSE_JOIN)
}

/// The traits a song of a style plays that the fewest styles mark, each with who plays it, those marked by as many in
/// the catalog's order.
pub fn telling_traits(style: &'static Subgenre) -> Vec<(String, &'static Trait)> {
    let chart = Chart::write(&WizardChoices::new(style, SEED));
    let mut played: Vec<(String, &'static Trait)> = Vec::new();
    for given in given_rhythms(style.players, &style.drums) {
        let marked = given.rhythm.of;
        if is_played(&chart, &given) && !played.iter().any(|(_, other)| *other == marked) {
            played.push((player_name(&chart, &given), marked));
        }
    }
    played.sort_by_key(|(_, marked)| (styles_marking(marked), marked.number));
    played.truncate(MOST_TRAITS);
    played
}

/// Whether a song plays a rhythm: something sounds in it, and some section plays the player's part at its level.
fn is_played(chart: &Chart, given: &GivenRhythm) -> bool {
    let is_played_at = |level| chart.plays_part_at(given.playing, level);
    !given.rhythm.is_rest() && given.level.is_none_or(is_played_at)
}

/// Who plays a rhythm: a player by its name on the Band tab, the drummer by the row, such as the kick.
fn player_name(chart: &Chart, given: &GivenRhythm) -> String {
    match given.playing {
        RhythmPlayer::Member(_) => chart.player_name(given.playing).to_string(),
        RhythmPlayer::Drummer => drummer_row_label(given.row).to_lowercase(),
    }
}

/// How many styles mark a trait.
fn styles_marking(marked: &Trait) -> usize {
    let marks = |style: &&&Subgenre| {
        let given = given_rhythms(style.players, &style.drums);
        given.iter().any(|given| given.rhythm.of == marked)
    };
    SUBGENRES.iter().filter(marks).count()
}
