// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side drawn from the open set: the instrument's tabs and each part of its sound, each tab's rows
//! as the session places them: a kit's voices' names, the voice the cursor was last on marked and its settings beside,
//! each renamed by ENTER and given back its slot's name by `Bksp`; the rest as plain fields until the tabs' own widgets
//! are built (the Mod Matrix's table, effect blocks drawn as boxes, the envelopes' drawings); and the rows of any
//! built-in sound's tab as plain fields.

use llamatron_model::objects::instrument_owner::InstrumentOwner;
use llamatron_session::document::sound_addresses::voice_name;
use llamatron_session::document::sound_tabs::{
    SoundColumn, SoundField, SoundPage, SoundRow, SoundTab,
};
use llamatron_session::document::Document;
use llamatron_session::drawing::PICKED_MARK;
use llamatron_strings::text::window::MSG_WINDOW_INSTRUMENT_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiFieldEdit, UiPageColor, UiPageStripe};
use crate::looks::details::{
    describe_shown_page, UiShownColumn, UiShownPage, UiShownRow, UiShownTab, UiSides,
};
use crate::looks::track_page::TRACK_SIDES;

/// A track's Instrument side on the tab of a title, else on its first, a kit's voice of a number from 1 chosen; None
/// where the song has no such track.
pub fn describe_instrument_side(
    document: &Document,
    track: &str,
    title: Option<&str>,
    kit_voice: usize,
) -> Option<UiDetailsDescription> {
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let page = SoundPage::of_instrument(document, &key)?;
    let kinds = page.tab_kinds(document);
    let chosen = kinds.iter().position(|kind| Some(kind.label()) == title).unwrap_or(0);
    let every_tab: Vec<SoundTab> =
        kinds.iter().map(|kind| page.tab(document, *kind, kit_voice)).collect();
    let tab = every_tab.get(chosen)?;
    let chosen_voice = Some(page.chosen_voice(kit_voice));
    let tabs = kinds.iter().map(|kind| UiShownTab {
        title: kind.label().to_string(),
        is_group_start: kind.starts_group(),
    });
    let caption = named(MSG_WINDOW_INSTRUMENT_CAPTION, &[(fill::NAME, track.into())]);
    let page = UiShownPage {
        stripe: UiPageStripe { color: UiPageColor::Instruments, caption },
        sides: Some(UiSides { titles: TRACK_SIDES, chosen: 1 }),
        tabs: tabs.collect(),
        chosen,
        top: shown_rows(document, &page, &tab.top, chosen_voice),
        columns: shown_columns(document, &page, &tab.columns, chosen_voice),
        tab_lines: tallest_lines(&every_tab),
    };
    Some(describe_shown_page(page, document))
}

/// The lines the tallest of a sound's tabs takes on the glass, each of its rows counted: its rows above its columns
/// and a blank line under them, then its tallest column, at least the lines that column keeps.
pub fn tallest_lines(tabs: &[SoundTab]) -> u32 {
    let column = |column: &SoundColumn| {
        let lines =
            column.blank_lines_above + usize::from(column.heading.is_some()) + column.fields.len();
        lines.max(column.reserved_lines)
    };
    let tab_lines = |tab: &SoundTab| {
        let top = if tab.top.is_empty() { 0 } else { tab.top.len() + 1 };
        top + tab.columns.iter().map(column).max().unwrap_or(0)
    };
    let tallest = tabs.iter().map(tab_lines).max().unwrap_or(0);
    u32::try_from(tallest).unwrap_or(u32::MAX)
}

/// A sound's tab's columns as plain fields, a kit's chosen voice, where it has one, marked.
pub fn shown_columns(
    document: &Document,
    page: &SoundPage,
    columns: &[SoundColumn],
    chosen_voice: Option<usize>,
) -> Vec<UiShownColumn> {
    let lines = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let shown = |column: &SoundColumn| UiShownColumn {
        heading: column.heading.clone(),
        rows: shown_rows(document, page, &column.fields, chosen_voice),
        fields_above_heading: lines(column.fields_above_heading),
        blank_lines_above: lines(column.blank_lines_above),
    };
    columns.iter().map(shown).collect()
}

/// Rows of a sound's tab as plain fields, each under the label its column shows, each changed through its rows; a kit's
/// voice's name renamed, the chosen voice's, where it has one, marked.
pub fn shown_rows(
    document: &Document,
    page: &SoundPage,
    fields: &[SoundField],
    chosen_voice: Option<usize>,
) -> Vec<UiShownRow> {
    let shown = |field: &SoundField| {
        if let SoundRow::KitVoice(number) = field.row {
            let label = voice_name(page.sound(), number)?;
            let text = if chosen_voice == Some(number) { PICKED_MARK.trim_end() } else { "" };
            let edit = UiFieldEdit::KitVoice { number };
            return Some(UiShownRow::Named { label, text: text.to_string(), edit });
        }
        if let Some((label, text)) = page.fixed_row(document, field.row) {
            return Some(UiShownRow::Fixed { label, text });
        }
        let facts = page.row_facts(document, field.row)?;
        let label = page.labels(field.row, &facts).shown;
        let edit = page
            .edit(document, field.row)
            .map(|(rows, setting)| UiFieldEdit::Setting { rows, setting });
        Some(UiShownRow::Row { facts: Box::new(facts), label, edit })
    };
    fields.iter().filter_map(shown).collect()
}
