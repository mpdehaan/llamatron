// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page: on its first tab its drawing, a kit's grid or the piano roll, under the lines of the pattern's
//! fields, its size first and on the piano roll what is behind its notes last, and over the buttons that open the boxes
//! of the notes' settings; then Details, its name, its size and its settings as fields.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_drawing::geometry::Size;
use llamatron_drawing::pattern::{PatternDrawing, PatternScroll};
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::GROUPING;
use llamatron_model::pages::is_pattern_drawing;
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::values::grouping::Grouping;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::pattern_page::{CursorGrid, PatternPage, PatternView};
use llamatron_strings::labels;
use llamatron_strings::text::window::ActionTitle;

use crate::description::details::{
    UiBoxButton, UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject,
};
use crate::description::drawing::{UiDrawing, UiDrawingHeight};
use crate::looks::bespoke::roll_sources::source_fields;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{
    cells, describe_sourced_page, header_groups, UiHeaderRoom, UiLeastValueCells, UiSourcedPage,
};
use crate::looks::pages::UiShownVisit;
use crate::window::input::UiGlassRoom;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: SidebarMode::Patterns, describe };

/// The room the glass has for a pattern's drawing in a window 1308 by 800, in cells, as the page measures it on a
/// pattern's Roll in the glass's first type size, until the page has measured its own: the window's least size is
/// wider, so this room fits every window.
const BODY: Size = Size { width: 97, height: 14 };

/// The room the glass has for a pattern's drawing, in cells: as the page measured it, else in the window's least size.
pub(crate) fn drawing_room(room: Option<UiGlassRoom>) -> Size {
    room.map_or(BODY, |room| Size {
        width: usize::from(room.columns),
        height: usize::from(room.lines),
    })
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

/// The page of a pattern as a visit shows it.
pub(crate) struct UiShownPattern {
    pub(crate) name: String,
    pub(crate) tab: TabName,
    pub(crate) view: PatternView,
    pub(crate) opened_from: OpenedFrom,
}

impl UiShownPattern {
    /// The pattern's page shown, read from the set.
    pub(crate) fn page<'a>(&'a self, document: &'a Document) -> PatternPage<'a> {
        let (name, view) = (&self.name, &self.view);
        PatternPage { document, name, view, opened_from: self.opened_from }
    }

    /// The pattern's drawing as the tab shown draws it, scrolled as given.
    pub(crate) fn drawing<'a>(
        &'a self,
        document: &'a Document,
        scroll: PatternScroll,
    ) -> PatternDrawing<'a> {
        drawing_of(&self.page(document), scroll)
    }
}

/// The drawing of a pattern's page, scrolled as given.
fn drawing_of<'a>(page: &PatternPage<'a>, scroll: PatternScroll) -> PatternDrawing<'a> {
    let PatternPage { document, name, view, opened_from } = *page;
    PatternDrawing {
        scope: document.scope(),
        name,
        opened_from,
        cursor: view.cursor(),
        moved: view.moved(),
        lanes_voice: view.lanes_voice(),
        open_box: page.open_box(),
        is_in_box: matches!(page.cursor_grid(), CursorGrid::Box(_)),
        fixed_rows: view.fixed_rows(),
        backdrop: view.behind().backdrop(),
        scroll,
    }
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

/// The pattern a visit's page shows, the tab shown and its view; none for another page.
pub(crate) fn shown_pattern(document: &Document, visit: &PageVisit) -> Option<UiShownPattern> {
    let name = pattern_name(document, visit)?.to_string();
    let tab = shown_tab(document, visit)?;
    let opened_from = visit.context.opened_from();
    Some(UiShownPattern { name, tab, view: visit.pattern.clone(), opened_from })
}

/// The tab of a pattern's page a visit shows; none for another page.
pub fn shown_tab(document: &Document, visit: &PageVisit) -> Option<TabName> {
    pattern_name(document, visit)?;
    let object = visit.address.page_object(document.scope())?;
    Page::of(&object).shown_tab(&object, document.scope(), visit.tab)
}

fn describe(
    document: &Document,
    name: &str,
    layout: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let tab = shown_tab(document, visit)?;
    let view = &visit.pattern;
    let page = PatternPage { document, name, view, opened_from: visit.context.opened_from() };
    let mut described = describe_sourced_page(layout, Some(tab), document)?;
    let size_target = described.next_target();
    let size = size_field(&page, tab, size_target);
    let first_group = described.groups.first_mut();
    if !is_pattern_drawing(tab) {
        let column = first_group.and_then(|group| group.columns.first_mut());
        if let (true, Some(column)) = (tab == tabs::DETAILS, column) {
            column.fields.push(size);
        }
        return Some(described);
    }
    let sources = match tab == tabs::ROLL {
        true => source_fields(document, view.behind(), size_target),
        false => Vec::new(),
    };
    let last_target = UiTargetId(size_target.0 + sources.len() as u32);
    let room = drawing_room(shown.room);
    if let Some(group) = first_group {
        let mut lines = group.header_lines();
        if let Some(top) = lines.first_mut() {
            top.insert(0, size);
        }
        described.groups.splice(..1, header_groups(&lines, sources, &header_room(room)));
    }
    let mut targets = (last_target.0 + 1..).map(UiTargetId);
    let target = targets.next()?;
    described.grid = drawn_in(&page, shown.scroll, room)
        .map(|drawing| UiDrawing { target: Some(target), ..drawing });
    described.box_buttons = box_buttons(&page, targets);
    Some(described)
}

/// The room of the fields over the drawing: as wide as the drawing's, Grouping with room for the widest grouping of any
/// time signature that Time lists.
fn header_room(room: Size) -> UiHeaderRoom {
    let groupings = Grouping::every_listed().map(|grouping| cells(&grouping.to_text()));
    let widest = groupings.max().unwrap_or(0);
    let least_values = vec![UiLeastValueCells { setting: GROUPING.id(), cells: widest }];
    UiHeaderRoom { cells: room.width as u32, least_values }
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

/// The pattern's drawing in the room the glass has for it, laid out so that the cursor is in view: a kit's grid, or the
/// piano roll with the box open under it.
fn drawn_in(page: &PatternPage<'_>, scroll: PatternScroll, body: Size) -> Option<UiDrawing> {
    let drawing = drawing_of(page, scroll);
    let pattern = page.pattern()?;
    let drawn = match page.is_kit() {
        true => drawing.kit_laid_out(body, pattern).kit_body(pattern, body),
        false => drawing.roll_body(body),
    };
    let shown = UiDrawing::new(None, drawn.drawing);
    Some(UiDrawing { height: UiDrawingHeight::Room, ..shown })
}

/// The buttons under the piano roll, one a box of the settings that the pattern's steps have; none under a kit's grid,
/// which shows its settings always.
fn box_buttons(
    page: &PatternPage<'_>,
    targets: impl Iterator<Item = UiTargetId>,
) -> Vec<UiBoxButton> {
    if page.is_kit() {
        return Vec::new();
    }
    let open = page.open_box();
    let button = |(section, target): (RowSection, UiTargetId)| UiBoxButton {
        target,
        section: Some(section),
        icon: Some(section.icon()),
        label: section.label().to_string(),
        is_open: open == Some(section),
    };
    page.rows().boxed_sections().into_iter().zip(targets).map(button).collect()
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
