// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Form tab: a list of the song and its sections, each section with its Energy and its bars, a row
//! that adds one after them, and the panel of the one chosen beside it.

use llamatron_model::commands::bars::{Bar, ITEM_BUTTONS, LISTEN_BUTTONS};
use llamatron_model::commands::pending_object::PartRows;
use llamatron_model::pages::page_tab::{
    ItemDetail, ItemDetailHeadings, PageColumn, PageRow, PageTab, TabItem, TabItemId, TabItems,
};
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::chart::{Chart, Section};
use crate::choices::section::ChosenSection;
use crate::choices::section_player::SectionPlayer;
use crate::choices::{WizardChoices, WizardChoicesContext};
use crate::constants::tabs::FORM_TAB;
use crate::constants::wizard::SongPartWord;
use crate::energy::{LEAST_ENERGY, MOST_ENERGY};
use crate::new_song::parts::SongPart;
use crate::new_song::section_list::section_item;
use crate::new_song::tabs::{length_text, placed_tab, rows_under_heading};

/// The buttons under the tab: Copy and Delete for the section chosen, then Listen, which plays it.
static SECTION_BUTTONS: [&Bar; 2] = [&ITEM_BUTTONS, &LISTEN_BUTTONS];

/// The Form tab of a song as its chart says it is now.
pub(super) fn form_tab(chart: &Chart, rows_of: PartRows<'_>) -> PageTab {
    let sections = (0..chart.sections.len()).map(|place| section(chart, place, rows_of));
    let items = std::iter::once(song(chart, rows_of)).chain(sections).collect();
    let items = TabItems {
        heading: Some(labels::MSG_WIZARD_SECTION_HEADING.to_string()),
        detail_headings: Some(ItemDetailHeadings {
            gauge: labels::MSG_WIZARD_ENERGY_HEADING.to_string(),
            text: labels::MSG_WIZARD_BARS_HEADING.to_string(),
        }),
        items,
        is_added_to: true,
    };
    PageTab { items: Some(items), buttons: &SECTION_BUTTONS, ..PageTab::new(FORM_TAB) }
}

/// The song's own item: its length summed up, then the choices of the song as a whole, each group under its heading.
fn song(chart: &Chart, rows_of: PartRows<'_>) -> TabItem {
    let choices = SongPart::Choices;
    let groups =
        placed_tab::<WizardChoices, WizardChoicesContext<'_>>(FORM_TAB, choices, rows_of).columns;
    let label = labels::MSG_WIZARD_LENGTH_LABEL;
    let mut rows = vec![PageRow::Fixed { label, text: song_summary(chart) }];
    rows.extend(groups.into_iter().flat_map(rows_under_heading));
    let heading = labels::MSG_WIZARD_SONG_HEADING.to_string();
    TabItem {
        id: TabItemId { tab: FORM_TAB, key: SongPartWord::CHOICES.to_string() },
        name: labels::MSG_WIZARD_SONG_NODE.to_string(),
        detail: None,
        target: None,
        columns: vec![PageColumn::new(Some(heading), rows)],
    }
}

/// How many sections and bars a song has, and its time.
fn song_summary(chart: &Chart) -> String {
    named(
        labels::MSG_WIZARD_SONG_SUMMARY,
        &[
            (fill::COUNT, chart.sections.len().into()),
            (fill::BARS, chart.bars().into()),
            (fill::TIME, length_text(chart).as_str().into()),
        ],
    )
}

/// The item of the section at a place: its choices, then, beside them, a switch for each player.
fn section(chart: &Chart, place: usize, rows_of: PartRows<'_>) -> TabItem {
    let section = &chart.sections[place];
    let name = section.numbered_name();
    let part = SongPart::Section(place);
    let mut columns =
        placed_tab::<ChosenSection, WizardChoicesContext<'_>>(FORM_TAB, part, rows_of).columns;
    if let Some(first) = columns.first_mut() {
        first.heading = Some(name.to_uppercase());
    }
    let switch = |player| {
        let part = SongPart::SectionPlayer { section: place, player };
        placed_tab::<SectionPlayer, WizardChoicesContext<'_>>(FORM_TAB, part, rows_of).columns
    };
    // The band's players, then the drummer.
    let switches = (0..=chart.band.len()).flat_map(switch).flat_map(|column| column.rows);
    let heading = Some(labels::MSG_WIZARD_PLAYERS_HEADING.to_string());
    columns.push(PageColumn::new(heading, switches.collect()));
    TabItem {
        id: section_item(place),
        detail: Some(detail_of(section)),
        name,
        target: None,
        columns,
    }
}

/// A section's Energy and its bars, as the list shows them beside its name, the bars ending under their heading's last
/// letter.
fn detail_of(section: &Section) -> ItemDetail {
    let width = labels::MSG_WIZARD_BARS_HEADING.len();
    ItemDetail {
        number: section.energy,
        range: (LEAST_ENERGY, MOST_ENERGY),
        text: format!("{:>width$}", section.bars()),
    }
}
