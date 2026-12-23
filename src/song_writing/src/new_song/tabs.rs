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
use llamatron_model::pages::page_tab::{
    PageColumn, PageRow, PageTab, TabItem, TabItemId, TabItems,
};
use llamatron_model::values::scale::ScaleType;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::band_choices::BandMember;
use crate::chart::Chart;
use crate::choices::composition::{Composition, TuneNode, TUNE_NODES};
use crate::choices::drummer::DrummerChoices;
use crate::choices::member::MemberChoices;
use crate::choices::trait_choice::TRAIT;
use crate::choices::{WizardChoices, WizardChoicesContext};
use crate::constants::tabs::{APPLY_TAB, BAND_TAB, COMPOSITION_TAB, FORM_TAB, GENRE_TAB};
use crate::constants::wizard::SongPartWord;
use crate::new_song::name::{SongName, SongNameContext};
use crate::new_song::parts::SongPart;
use crate::traits::given::RhythmPlayer;
use crate::traits::row_levels::{DRUMMER_ROWS, PLAYER_ROWS};

/// The wizard writes every song in four beats a bar.
const BEATS_IN_A_BAR: i128 = 4;
const SECONDS_A_MINUTE: i128 = 60;

/// Every tab of a song as its chart says it is now, under its name, each row reached through the rows of its part.
pub(super) fn song_tabs(chart: &Chart, name: &str, rows_of: PartRows<'_>) -> Vec<PageTab> {
    vec![
        genre_tab(rows_of),
        placed_tab::<WizardChoices, WizardChoicesContext<'_>>(FORM_TAB, SongPart::Choices, rows_of),
        band_tab(chart, rows_of),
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

/// The Band tab: a list of the players by their tracks' names, in the band's order, then the drummer, the one chosen
/// with its panel beside it.
fn band_tab(chart: &Chart, rows_of: PartRows<'_>) -> PageTab {
    let panel_of = |playing| BandPanel { chart, playing, rows_of };
    let player = |(place, member): (usize, &BandMember)| {
        let panel = panel_of(RhythmPlayer::Member(place));
        let columns = placed_tab::<MemberChoices, WizardChoicesContext<'_>>(
            BAND_TAB,
            SongPart::Player(place),
            rows_of,
        )
        .columns;
        panel.item(member.style.track, member.style.role.word().to_string(), columns)
    };
    let mut items: Vec<TabItem> = chart.band.iter().enumerate().map(player).collect();
    let choices = placed_tab::<DrummerChoices, WizardChoicesContext<'_>>(
        BAND_TAB,
        SongPart::Drummer,
        rows_of,
    );
    let drummer = panel_of(RhythmPlayer::Drummer);
    let role = labels::MSG_WIZARD_DRUMS_NODE.to_string();
    items.push(drummer.item(SongPartWord::DRUMMER, role, choices.columns));
    PageTab { items: Some(TabItems { heading: None, items }), ..PageTab::new(BAND_TAB) }
}

/// The panel of a player of the band or of the drummer.
#[derive(Clone, Copy)]
struct BandPanel<'p> {
    chart: &'p Chart,
    playing: RhythmPlayer,
    rows_of: PartRows<'p>,
}

impl BandPanel<'_> {
    /// The panel under its item's key: one column of its role, the rows its choices place and its rows of traits.
    fn item(self, key: &str, role: String, columns: Vec<PageColumn>) -> TabItem {
        let name = self.chart.player_name(self.playing).to_uppercase();
        let mut rows = vec![PageRow::Fixed { label: labels::MSG_WIZARD_ROLE_LABEL, text: role }];
        rows.extend(columns.into_iter().flat_map(|column| column.rows));
        rows.extend(self.trait_rows());
        let id = TabItemId { tab: BAND_TAB, key: key.to_string() };
        let columns = vec![PageColumn::new(Some(name.clone()), rows)];
        TabItem { id, name, target: None, columns }
    }

    /// The rows of traits the player has, those of one part of what it plays at each level under a heading.
    fn trait_rows(self) -> Vec<PageRow> {
        let levels = match self.playing {
            RhythmPlayer::Member(_) => PLAYER_ROWS.as_slice(),
            RhythmPlayer::Drummer => DRUMMER_ROWS.as_slice(),
        };
        let is_played = |at: &usize| self.chart.played_row(self.playing, *at).is_some();
        let played: Vec<usize> = (0..levels.len()).filter(is_played).collect();
        let heading = |at: &usize| levels[*at].heading(levels);
        let row = |at: &usize| {
            let part = SongPart::Traits(self.playing, *at).to_part();
            PageRow::Setting { rows: (self.rows_of)(part), setting: TRAIT.id() }
        };
        let of_one_part = played.chunk_by(|before, at| heading(before) == heading(at));
        let headed = |places: &[usize]| {
            let over = places.first().and_then(heading).map(str::to_string);
            over.map(PageRow::Heading).into_iter().chain(places.iter().map(row)).collect::<Vec<_>>()
        };
        of_one_part.flat_map(headed).collect()
    }
}

/// The name of a node of the chain the song's tunes are written in.
fn node_name(node: TuneNode) -> &'static str {
    match node {
        TuneNode::Hook => labels::MSG_WIZARD_HOOK_NODE,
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
