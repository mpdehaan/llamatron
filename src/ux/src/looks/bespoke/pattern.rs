// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page, in the view its visit shows: its steps, every section under its heading, or its piano roll, or a
//! kit's grid.

use llamatron_session::document::Document;
use llamatron_session::drawing::geometry::Size;
use llamatron_session::music::patterns::shown_pattern_name;
use llamatron_session::pattern_page::rows::sections::RowSection;
use llamatron_session::pattern_page::{PatternPage, PatternShown};
use llamatron_strings::text::window::{
    MSG_WINDOW_KIT_PATTERN_CAPTION, MSG_WINDOW_PATTERN_CAPTION, MSG_WINDOW_PIANO_ROLL,
    MSG_WINDOW_STEPS,
};
use llamatron_strings::{fill, named};

use crate::description::details::{
    UiDetailsDescription, UiPageColor, UiPageSection, UiPageStripe, UiTabBoxMeasure,
};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, drawn_page, UiBespokePage};
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Patterns, describe };

/// The room the glass has for a pattern's drawing at 1280 by 800, in cells.
const BODY: Size = Size { width: 100, height: 21 };

fn describe(document: &Document, name: &str, visit: &UiPageVisit) -> Option<UiDetailsDescription> {
    document.setlist().pattern(name)?;
    let page = PatternPage { document, name, opened_track: None, view: &visit.pattern };
    let stripe = UiPageStripe { color: UiPageColor::Patterns, caption: caption(&page) };
    if page.shown() != PatternShown::Steps {
        let laid_out = page.laid_out(BODY, BODY.height);
        let drawn = PatternPage { view: &laid_out, ..page }.drawn(BODY, None);
        return Some(drawn_page(stripe, character_grid(&drawn.lines)));
    }
    let steps = page.steps_sections(BODY.width);
    let mut described = drawn_page(stripe, character_grid(&steps.above));
    described.sections = (1..)
        .zip(steps.sections)
        .map(|(target, section)| UiPageSection {
            target: UiTargetId(target),
            title: section.title.to_string(),
            is_open: section.is_open,
            grid: character_grid(&section.lines),
        })
        .collect();
    let section_lines: usize =
        described.sections.iter().map(|section| section.grid.lines.len() + 1).sum();
    let rows = steps.above.len() + section_lines;
    described.tab_box = UiTabBoxMeasure { rows: u32::try_from(rows).unwrap_or(u32::MAX) };
    Some(described)
}

/// The name of the pattern a visit shows; none for a visit of another page.
fn pattern_name(visit: &UiPageVisit) -> Option<String> {
    match &visit.address {
        UiPageAddress::Item { mode: UiModeId::Patterns, name } => Some(name.clone()),
        _ => None,
    }
}

/// The name of the view a pattern's page shows, which its view switch says; none for a kit's grid, which has one view,
/// and for another page.
pub fn view_name(document: &Document, visit: &UiPageVisit) -> Option<&'static str> {
    let name = pattern_name(visit)?;
    document.setlist().pattern(&name)?;
    match visit.pattern.shown(document, &name) {
        PatternShown::PianoRoll => Some(MSG_WINDOW_PIANO_ROLL),
        PatternShown::Steps => Some(MSG_WINDOW_STEPS),
        PatternShown::KitGrid => None,
    }
}

/// What Tab does on a pattern's page: show its other view, or on a kit's grid move between its voices and its lanes;
/// false for another page.
pub fn show_next_view(document: &Document, visit: &mut UiPageVisit) -> bool {
    let Some(name) = pattern_name(visit).filter(|name| document.setlist().pattern(name).is_some())
    else {
        return false;
    };
    visit.pattern.show_next(document, &name);
    true
}

/// Open or close the section of a pattern's steps by its heading; false for another page or heading.
pub fn open_or_close_section(visit: &mut UiPageVisit, title: &str) -> bool {
    let section = RowSection::ALL.into_iter().find(|section| section.shown_name() == title);
    let Some(section) = section.filter(|_| pattern_name(visit).is_some()) else {
        return false;
    };
    visit.pattern.open_or_close(section.word());
    true
}

/// The page's caption: the pattern's name, and a kit's count of voices.
fn caption(page: &PatternPage<'_>) -> String {
    let name = shown_pattern_name(page.name);
    if page.shown() == PatternShown::KitGrid {
        let words = [(fill::NAME, name.as_str().into()), (fill::COUNT, page.voice_count().into())];
        return named(MSG_WINDOW_KIT_PATTERN_CAPTION, &words);
    }
    named(MSG_WINDOW_PATTERN_CAPTION, &[(fill::NAME, name.as_str().into())])
}
