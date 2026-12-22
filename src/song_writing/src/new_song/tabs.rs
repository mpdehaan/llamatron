// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's tabs: Genre, Form, Band and Composition, each placing the settings of the song's parts as their
//! own layouts place them, and Apply, which sums the song up.

use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_model::commands::pending_object::PartRows;
use llamatron_model::fields::shown_numbers::clock_from_rational;
use llamatron_model::objects::instrument::gm_sounds::gm_sound_text;
use llamatron_model::pages::page_tab::{PageColumn, PageRow, PageTab};
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::chart::Chart;
use crate::choices::composition::{Composition, TuneNode, TUNE_NODES};
use crate::choices::drummer::DrummerChoices;
use crate::choices::member::MemberChoices;
use crate::choices::{WizardChoices, WizardChoicesContext};
use crate::constants::tabs::{APPLY_TAB, BAND_TAB, COMPOSITION_TAB, FORM_TAB, GENRE_TAB};
use crate::new_song::name::{SongName, SongNameContext};
use crate::new_song::parts::SongPart;

/// The wizard writes every song in four beats a bar.
const BEATS_IN_A_BAR: i128 = 4;
const SECONDS_A_MINUTE: i128 = 60;
/// How many players' columns stand side by side on the Band tab before the next start a row under them.
const PLAYERS_ACROSS: usize = 2;

/// Every tab of a song as its chart says it is now, under its name, each row reached through the rows of its part.
pub(super) fn song_tabs(chart: &Chart, name: &str, rows_of: PartRows<'_>) -> Vec<PageTab> {
    vec![
        genre_tab(rows_of),
        placed_tab::<WizardChoices, WizardChoicesContext<'_>>(FORM_TAB, SongPart::Choices, rows_of),
        columns_tab(BAND_TAB, band_columns(chart, rows_of)),
        columns_tab(COMPOSITION_TAB, tune_columns(chart, rows_of)),
        columns_tab(APPLY_TAB, summary_columns(chart, name)),
    ]
}

/// A tab of a part of the song, as the part's type places it.
fn placed_tab<O: HasLayout<C>, C>(name: TabName, part: SongPart, rows_of: PartRows<'_>) -> PageTab {
    let placed = PageTab::all_placed::<O, C>(&rows_of(part.to_part()));
    placed.into_iter().find(|tab| tab.name == name).unwrap_or_else(|| PageTab::new(name))
}

fn columns_tab(name: TabName, columns: Vec<PageColumn>) -> PageTab {
    PageTab { columns, ..PageTab::new(name) }
}

/// The Genre tab: what decides the music's style and key, then, beside those rows, its tempo with the song's name under
/// it.
fn genre_tab(rows_of: PartRows<'_>) -> PageTab {
    let choices = SongPart::Choices;
    let mut tab =
        placed_tab::<WizardChoices, WizardChoicesContext<'_>>(GENRE_TAB, choices, rows_of);
    let name = placed_tab::<SongName, SongNameContext<'_>>(GENRE_TAB, SongPart::Name, rows_of);
    if let Some(last) = tab.columns.last_mut() {
        last.blank_lines_above = 1;
        last.rows.extend(name.columns.into_iter().flat_map(|column| column.rows));
    }
    tab
}

/// A column of a part of the song under a heading, holding every row its type places on a tab.
fn part_column<O: HasLayout<C>, C>(
    heading: &str,
    tab: TabName,
    part: SongPart,
    rows_of: PartRows<'_>,
) -> PageColumn {
    let columns = placed_tab::<O, C>(tab, part, rows_of).columns;
    let rows = columns.into_iter().flat_map(|column| column.rows).collect();
    PageColumn::new(Some(heading.to_uppercase()), rows)
}

/// The Band tab's columns: each player's under its track's name, in the band's order, then the drummer's.
fn band_columns(chart: &Chart, rows_of: PartRows<'_>) -> Vec<PageColumn> {
    let player = |(place, track): (usize, &str)| {
        let part = SongPart::Player(place);
        part_column::<MemberChoices, WizardChoicesContext<'_>>(track, BAND_TAB, part, rows_of)
    };
    let tracks = chart.band.iter().map(|member| member.style.track);
    let mut columns: Vec<PageColumn> = tracks.enumerate().map(player).collect();
    columns.push(part_column::<DrummerChoices, WizardChoicesContext<'_>>(
        labels::MSG_WIZARD_DRUMS_NODE,
        BAND_TAB,
        SongPart::Drummer,
        rows_of,
    ));
    for (place, column) in columns.iter_mut().enumerate() {
        column.is_row_start = place > 0 && place % PLAYERS_ACROSS == 0;
    }
    columns
}

/// The name of a node of the chain the song's tunes are written in.
fn node_name(node: TuneNode) -> &'static str {
    match node {
        TuneNode::MainIdea => labels::MSG_WIZARD_MAIN_IDEA_NODE,
        TuneNode::Chorus => labels::MSG_WIZARD_CHORUS_NODE,
        TuneNode::Verse => labels::MSG_WIZARD_VERSE_NODE,
        TuneNode::PreChorus => labels::MSG_WIZARD_PRE_CHORUS_NODE,
    }
}

/// The Composition tab's columns: each node of the chain the song has a tune of, in the order they are written.
fn tune_columns(chart: &Chart, rows_of: PartRows<'_>) -> Vec<PageColumn> {
    let column = |node: &TuneNode| {
        let (heading, part) = (node_name(*node), SongPart::Tune(*node));
        part_column::<Composition, WizardChoicesContext<'_>>(
            heading,
            COMPOSITION_TAB,
            part,
            rows_of,
        )
    };
    TUNE_NODES.iter().filter(|node| chart.has_tune(**node)).map(column).collect()
}

/// The Apply tab's columns: the song summed up, then under it, since a whole form is a long line, each player's sound.
fn summary_columns(chart: &Chart, name: &str) -> Vec<PageColumn> {
    let fixed = |(label, text): (&'static str, String)| PageRow::Fixed { label, text };
    let genre = named(
        labels::MSG_WIZARD_GENRE_SHOWN,
        &[(fill::NAME, chart.subgenre.genre.into()), (fill::KIND, chart.subgenre.name.into())],
    );
    let song = [
        (labels::MSG_WIZARD_SONG_LABEL, name.to_string()),
        (labels::MSG_GENRE_LABEL, genre),
        (labels::MSG_WIZARD_KEY_LABEL, key_text(chart)),
        (labels::MSG_TEMPO_LABEL, chart.frame.tempo.to_string()),
        (labels::MSG_WIZARD_LENGTH_LABEL, length_text(chart)),
        (labels::MSG_WIZARD_FORM_LABEL, form_text(chart)),
    ];
    let players = chart.band.iter().map(|member| (member.style.track, gm_sound_text(member.sound)));
    let column = |heading: &str, rows: Vec<PageRow>| PageColumn::new(Some(heading.into()), rows);
    let band = column(labels::MSG_WIZARD_BAND_HEADING, players.map(fixed).collect());
    vec![
        column(labels::MSG_WIZARD_SONG_HEADING, song.into_iter().map(fixed).collect()),
        PageColumn { is_row_start: true, ..band },
    ]
}

/// The song's key: its root and its scale's kind.
fn key_text(chart: &Chart) -> String {
    let kind = ScaleType::shown_name_of(&chart.frame.scale_kind());
    named(
        labels::MSG_WIZARD_KEY_SHOWN,
        &[(fill::ROOT, chart.frame.key.into()), (fill::KIND, kind.as_str().into())],
    )
}

/// The song's length in time at its tempo.
fn length_text(chart: &Chart) -> String {
    let beats = i128::try_from(chart.bars()).unwrap_or_default() * BEATS_IN_A_BAR;
    clock_from_rational(Rational::new(beats * SECONDS_A_MINUTE, i128::from(chart.frame.tempo)))
}

/// The song's sections in order, each by its kind alone, so that a whole form fits the tab's line.
fn form_text(chart: &Chart) -> String {
    let kinds: Vec<&str> = chart.sections.iter().map(|section| section.part.word()).collect();
    kinds.join(labels::MSG_WIZARD_FORM_SPACE_JOIN)
}
