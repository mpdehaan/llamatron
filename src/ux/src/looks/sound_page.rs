// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side drawn from the open set: the instrument's tabs and each part of its sound, each tab's rows
//! as the session places them: a kit's voices' names, the voice the cursor was last on marked and its settings beside,
//! each renamed by ENTER and given back its slot's name by `Bksp`; the Mod Matrix as a table (`matrix_table`); the rest
//! as plain fields, each effect block and Modulators slot in a box of its own; and the rows of any built-in sound's tab as plain fields.

use llamatron_drawing::PICKED_MARK;
use llamatron_model::addresses::sound_addresses::{voice_name, FieldLabels};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_session::document::sound_tabs::{
    SoundColumn, SoundField, SoundPage, SoundRow, SoundTab, SoundTabKind,
};
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_INSTRUMENT_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{
    UiColumnFrame, UiDetailsDescription, UiFieldEdit, UiPageColor, UiPageStripe,
};
use crate::looks::details::{
    describe_shown_page, UiShownColumn, UiShownPage, UiShownRow, UiShownTab, UiShownTable, UiSides,
};
use crate::looks::matrix_table::matrix_table;
use crate::looks::track_page::TRACK_SIDES;

/// A track's Instrument side on the tab of a title, else on its first, a kit's voice of a number from 1 chosen; None
/// where the song has no such track.
pub fn describe_instrument_side(
    document: &Document,
    track: TrackId,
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
    let matrix = kinds.contains(&SoundTabKind::Matrix).then(|| matrix_table(document, &page));
    let matrix_lines = matrix.as_ref().map_or(0, UiShownTable::lines);
    let table = matrix.filter(|_| kinds.get(chosen) == Some(&SoundTabKind::Matrix));
    let chosen_voice = Some(page.chosen_voice(kit_voice));
    let tabs = kinds.iter().map(|kind| UiShownTab {
        title: kind.label().to_string(),
        is_group_start: kind.starts_group(),
    });
    let name = document.song().track_name(track);
    let caption = named(MSG_WINDOW_INSTRUMENT_CAPTION, &[(fill::NAME, name.into())]);
    let page = UiShownPage {
        stripe: UiPageStripe { color: UiPageColor::Instruments, caption },
        sides: Some(UiSides { titles: TRACK_SIDES, chosen: 1 }),
        tabs: tabs.collect(),
        chosen,
        top: shown_rows(document, &page, &tab.top, chosen_voice),
        columns: shown_columns(document, &page, &tab.columns, chosen_voice),
        table,
        tab_lines: tallest_lines(&every_tab).max(matrix_lines),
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
        frame: match (column.is_boxed, column.is_joined) {
            (true, true) => UiColumnFrame::Joined,
            (true, false) => UiColumnFrame::Boxed,
            (false, _) => UiColumnFrame::Unboxed,
        },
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
        setting_row(document, page, field.row, |labels| labels.shown)
    };
    fields.iter().filter_map(shown).collect()
}

/// A row of a setting of a sound's tab, under the label one of its labels gives, changed through its rows; none where
/// the sound has no such row.
pub fn setting_row(
    document: &Document,
    page: &SoundPage,
    row: SoundRow,
    label: fn(FieldLabels) -> String,
) -> Option<UiShownRow> {
    let facts = page.row_facts(document, row)?;
    let label = label(page.labels(row, &facts));
    let edit =
        page.edit(document, row).map(|(rows, setting)| UiFieldEdit::Setting { rows, setting });
    Some(UiShownRow::Row { facts: Box::new(facts), label, edit })
}
