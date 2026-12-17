// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page, a tab a thing it shows: first Details, its name, its size and its settings as fields; then, where
//! each applies, Kit (a kit's grid), Roll (the piano roll) and Grid (the steps, every section under its heading), each
//! under the lines of the pattern's fields, its size first; then Fades, its fades' settings as fields.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_drawing::geometry::Size;
use llamatron_drawing::pattern::{PatternDrawing, PatternScroll};
use llamatron_model::constants::tabs;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::trail::PageVisit;
use llamatron_session::pattern_page::{MelodicView, PatternPage, PatternShown, PatternView};
use llamatron_strings::labels;
use llamatron_strings::text::window::ActionTitle;

use crate::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject, UiPageSection,
};
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, header_group, UiSourcedPage};
use crate::looks::pages::UiShownVisit;
use crate::window::input::UiGlassRoom;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: SidebarMode::Patterns, describe };

/// The room the glass has for a pattern's drawing in the window's least size, 1308 by 800, in cells, as the page
/// measures it on a pattern's Roll in the glass's first type size, until the page has measured its own: the least size
/// fits every window.
const BODY: Size = Size { width: 97, height: 14 };

/// The room the glass has for a pattern's drawing, in cells: as the page measured it, else in the window's least size.
pub(crate) fn drawing_room(room: Option<UiGlassRoom>) -> Size {
    room.map_or(BODY, |room| Size {
        width: usize::from(room.columns),
        height: usize::from(room.lines),
    })
}

/// The view of the pattern a tab of its page draws: the piano roll on Roll, else its steps' view, which Details draws
/// none of.
pub(crate) fn view_on(tab: TabName, visit: &PageVisit) -> PatternView {
    let melodic = if tab == tabs::ROLL { MelodicView::PianoRoll } else { MelodicView::Steps };
    visit.pattern.showing(melodic)
}

/// The name of the pattern a visit shows, where the set has it; none for a visit of another page.
fn pattern_name<'a>(document: &Document, visit: &'a PageVisit) -> Option<&'a str> {
    match &visit.address {
        PageAddress::Item { mode: SidebarMode::Patterns, name } => {
            document.setlist().pattern(name).map(|_| name.as_str())
        }
        _ => None,
    }
}

/// The tabs of the pattern's page a visit shows, as the model declares them, and the place of the one shown: the
/// visit's, else the first; none for another page.
fn tabs_of(document: &Document, visit: &PageVisit) -> Option<(Vec<TabName>, usize)> {
    pattern_name(document, visit)?;
    let object = visit.address.page_object(document.scope())?;
    let tabs = Page::of(&object).tabs(&object, document.scope());
    let names: Vec<TabName> = tabs.into_iter().map(|tab| tab.name).collect();
    let chosen = names.iter().position(|name| Some(*name) == visit.tab).unwrap_or(0);
    Some((names, chosen))
}

/// A pattern's page as a visit shows it: the pattern's name, the tab shown, the view of the pattern that tab draws, and
/// the track whose clip opened the page, where one did.
pub(crate) struct UiShownPattern {
    pub(crate) name: String,
    pub(crate) tab: TabName,
    pub(crate) view: PatternView,
    pub(crate) opened_track: Option<TrackId>,
}

impl UiShownPattern {
    /// The pattern's page shown, read from the set.
    pub(crate) fn page<'a>(&'a self, document: &'a Document) -> PatternPage<'a> {
        let (name, view, opened_track) = (&self.name, &self.view, self.opened_track);
        PatternPage { document, name, view, opened_track }
    }

    /// The pattern's drawing as the tab shown draws it, scrolled as given.
    pub(crate) fn drawing<'a>(
        &'a self,
        document: &'a Document,
        scroll: PatternScroll,
    ) -> PatternDrawing<'a> {
        drawing_of(document, &self.name, &self.view, scroll)
    }
}

/// The drawing of a pattern of a name, with the cursor of a view of its page, scrolled as given.
fn drawing_of<'a>(
    document: &'a Document,
    name: &'a str,
    view: &'a PatternView,
    scroll: PatternScroll,
) -> PatternDrawing<'a> {
    let (cursor, open, lanes_voice) = (view.cursor(), view.open_sections(), view.lanes_voice());
    PatternDrawing { scope: document.scope(), name, cursor, lanes_voice, open, scroll }
}

/// The piano roll laid out in the room the glass has from how far it was scrolled, as the page draws it, its cursor's
/// step and pitch written back to the visit, so that the roll scrolls only to keep its cursor in sight, as the text
/// UI's does: how far it is scrolled now; none for another page or tab.
pub(crate) fn lay_out_roll(
    document: &Document,
    (room, scroll): (Option<UiGlassRoom>, PatternScroll),
    visit: &mut PageVisit,
) -> Option<PatternScroll> {
    let shown = shown_pattern(document, visit).filter(|shown| shown.tab == tabs::ROLL)?;
    let laid = shown.drawing(document, scroll).roll_laid_out(drawing_room(room));
    let mut view = shown.view.clone();
    view.go_to(laid.cursor);
    visit.pattern = view;
    Some(laid.scroll)
}

/// The pattern a visit's page shows, the tab shown and the view it draws; none for another page.
pub(crate) fn shown_pattern(document: &Document, visit: &PageVisit) -> Option<UiShownPattern> {
    let name = pattern_name(document, visit)?.to_string();
    let tab = shown_tab(document, visit)?;
    let opened_track = visit.opened_track;
    Some(UiShownPattern { name, tab, view: view_on(tab, visit), opened_track })
}

/// The tab of a pattern's page a visit shows; none for another page.
pub fn shown_tab(document: &Document, visit: &PageVisit) -> Option<TabName> {
    let (tabs, chosen) = tabs_of(document, visit)?;
    Some(tabs[chosen])
}

/// What Tab does on a pattern's page: show its next tab, after the last its first; false for another page.
pub fn show_next_tab(document: &Document, visit: &mut PageVisit) -> bool {
    let Some((tabs, chosen)) = tabs_of(document, visit) else {
        return false;
    };
    visit.tab = Some(tabs[(chosen + 1) % tabs.len()]);
    true
}

fn describe(
    document: &Document,
    name: &str,
    layout: UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let tab = shown_tab(document, visit)?;
    let view = view_on(tab, visit);
    let page = PatternPage { document, name, view: &view, opened_track: visit.opened_track };
    let mut described = describe_sourced_page(layout, Some(tab), document)?;
    let last = described.places().iter().map(|(target, _)| target.0).max().unwrap_or(0);
    let size_target = UiTargetId(last + 1);
    let size = size_field(&page, tab, size_target);
    let first_group = described.groups.first_mut();
    if !is_pattern_drawing(tab) {
        let column = first_group.and_then(|group| group.columns.first_mut());
        if let (true, Some(column)) = (tab == tabs::DETAILS, column) {
            column.fields.push(size);
        }
        return Some(described);
    }
    if let Some(group) = first_group {
        let mut lines = group.header_lines();
        if let Some(top) = lines.first_mut() {
            top.insert(0, size);
        }
        *group = header_group(&lines);
    }
    let drawing = drawing_of(document, name, &view, shown.scroll);
    draw(
        &mut described,
        (&page, &drawing),
        (size_target, shown.sounding),
        drawing_room(shown.room),
    );
    Some(described)
}

/// The pattern's count of steps, a field that Size changes: under its name on Details, labelled as Size is, else first
/// over the drawing, labelled Steps (3391 A).
fn size_field(page: &PatternPage<'_>, tab: TabName, target: UiTargetId) -> UiFieldDescription {
    let label =
        if tab == tabs::DETAILS { ActionTitle::SIZE } else { labels::MSG_STEPS_SHORT_LABEL };
    let subject = UiFieldSubject::of(FieldId::Size);
    UiFieldDescription::edited(target, label.to_string(), UiFieldControl::Prompted, subject)
        .with_value(page.step_count().to_string())
}

/// The pattern's drawing in the view the tab shows, the step sounding where one is, in the room the glass has for it:
/// the steps with every section under its heading, or the piano roll or a kit's grid, laid out to keep the cursor in
/// sight; each heading and each drawing numbered after the last target, a drawing's number standing for the cursor in
/// it.
fn draw(
    described: &mut UiDetailsDescription,
    (page, pattern): (&PatternPage<'_>, &PatternDrawing<'_>),
    (last, sounding): (UiTargetId, Option<usize>),
    body: Size,
) {
    let mut targets = (last.0 + 1..).map(UiTargetId);
    let drawn = match page.shown() {
        PatternShown::KitGrid => page
            .pattern()
            .map(|held| pattern.kit_laid_out(body, held).kit_body(held, body, sounding)),
        PatternShown::PianoRoll => Some(pattern.roll_laid_out(body).roll_body(body, sounding)),
        PatternShown::Steps => None,
    };
    if let Some(drawn) = drawn {
        described.grid = Some(UiDrawing { target: targets.next(), drawing: drawn.drawing });
        return;
    }
    let steps = pattern.steps_sections(body.width, sounding);
    described.grid = Some(UiDrawing { target: targets.next(), drawing: steps.above });
    let grids: Vec<UiDrawing> = (steps.sections.iter())
        .map(|section| UiDrawing { target: targets.next(), drawing: section.drawing.clone() })
        .collect();
    described.closing = steps.closing.map(|drawing| UiDrawing { target: None, drawing });
    described.sections = steps
        .sections
        .into_iter()
        .zip(grids)
        .zip(&mut targets)
        .map(|((section, grid), target)| UiPageSection {
            target,
            section: Some(section.section),
            title: section.section.shown_name().to_string(),
            line: section.heading.text(),
            is_open: section.is_open,
            grid,
        })
        .collect();
}

/// Open or close a section of a pattern's steps; false for another page.
pub fn open_or_close_section(
    document: &Document,
    visit: &mut PageVisit,
    section: RowSection,
) -> bool {
    if pattern_name(document, visit).is_none() {
        return false;
    }
    visit.pattern.open_or_close(section);
    true
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
