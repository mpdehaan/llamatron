// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side drawn from the open set: the instrument's tabs and each part of its sound, each tab's rows
//! as the session places them, shown as plain fields until the tabs' own widgets are built (a kit's voices, the Mod
//! Matrix's table, effect blocks drawn as boxes, the envelopes' drawings); and the rows of any built-in sound's tab as
//! plain fields.

use llamatron_model::objects::instrument_owner::InstrumentOwner;
use llamatron_session::document::sound_tabs::{
    SoundColumn, SoundField, SoundPage, SoundRow, SoundTabKind,
};
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_INSTRUMENT_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiFieldEdit, UiPageColor, UiPageStripe};
use crate::looks::details::{
    describe_shown_page, UiShownColumn, UiShownPage, UiShownRow, UiShownTab, UiSides,
};
use crate::looks::track_page::TRACK_SIDES;

/// A track's Instrument side on the tab of a title, else on its first; None where the song has no such track.
pub fn describe_instrument_side(
    document: &Document,
    track: &str,
    title: Option<&str>,
) -> Option<UiDetailsDescription> {
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let page = SoundPage::of_instrument(document, &key)?;
    let kinds = page.tab_kinds(document);
    let chosen = kinds.iter().position(|kind| Some(kind.label()) == title).unwrap_or(0);
    let kind = kinds.get(chosen).copied().unwrap_or(SoundTabKind::Settings);
    // The window chooses no kit's voice yet, so a kit shows its first voice's settings.
    let tab = page.tab(document, kind, 1);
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
        top: shown_rows(document, &page, &tab.top),
        columns: shown_columns(document, &page, &tab.columns),
    };
    Some(describe_shown_page(page, document))
}

/// A sound's tab's columns as plain fields.
pub fn shown_columns(
    document: &Document,
    page: &SoundPage,
    columns: &[SoundColumn],
) -> Vec<UiShownColumn> {
    let lines = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let shown = |column: &SoundColumn| UiShownColumn {
        heading: column.heading.clone(),
        rows: shown_rows(document, page, &column.fields),
        fields_above_heading: lines(column.fields_above_heading),
        blank_lines_above: lines(column.blank_lines_above),
    };
    columns.iter().map(shown).collect()
}

/// Rows of a sound's tab as plain fields, each under the label its column shows; the instrument's and a mixer's own
/// settings changed through their rows, the sound's not yet.
pub fn shown_rows(document: &Document, page: &SoundPage, fields: &[SoundField]) -> Vec<UiShownRow> {
    let shown = |field: &SoundField| {
        if let Some((label, text)) = page.fixed_row(document, field.row) {
            return Some(UiShownRow::Fixed { label, text });
        }
        let facts = page.row_facts(document, field.row)?;
        let label = page.labels(field.row, &facts).shown;
        let edit = match field.row {
            SoundRow::Instrument(setting) | SoundRow::Mixer(setting) => {
                page.shared_rows(field.row).map(|rows| UiFieldEdit::Setting { rows, setting })
            }
            _ => None,
        };
        Some(UiShownRow::Row { facts: Box::new(facts), label, edit })
    };
    fields.iter().filter_map(shown).collect()
}
