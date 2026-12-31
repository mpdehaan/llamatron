// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's notes, on its own page or on the page of a clip that plays it: its drawing, a kit's grid or the piano
//! roll, under the lines of the pattern's fields, with the button for its Words at their end, and over the buttons that
//! open the boxes of the notes' settings.

use llamatron_core::editing::icon::Icon;
use llamatron_document::Document;
use llamatron_drawing::pattern::room::PatternRoom;
use llamatron_drawing::pattern::{PatternDrawing, PatternScroll};
use llamatron_model::addresses::PatternRef;
use llamatron_model::commands::availability::Availability;
use llamatron_model::objects::pattern::{GROUPING, MAX_STEPS};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_kind;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::PageTab;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::values::grouping::Grouping;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::pattern_page::{PatternPage, PatternView};
use llamatron_strings::labels;

use crate::description::details::{
    UiBoxButton, UiColumnGroupDescription, UiDetailsDescription, UiFieldControl,
    UiFieldDescription, UiFieldSubject,
};
use crate::description::drawing::{UiDrawing, UiDrawingHeight};
use crate::looks::bespoke::clip_patterns::pattern_row;
use crate::looks::bespoke::roll_sources::source_fields;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{
    cells, describe_sourced_page, header_group, joined_headers, line_fields, UiDetailsNumbers,
    UiHeaderRoom, UiSourcedPage,
};
use crate::looks::pages::UiShownVisit;
use crate::window::input::UiGlassRoom;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { kind: &page_kind::PATTERN, describe };

/// The room for a pattern's drawing, in cells, until the page has measured its own.
const BODY: PatternRoom = PatternRoom { width: 97, note_rows: 14, text_lines: 21 };

/// The room the glass has for a pattern's drawing, in cells: as the page measured it, else in the window's least size.
pub(crate) fn drawing_room(room: Option<UiGlassRoom>) -> PatternRoom {
    room.map_or(BODY, |room| PatternRoom {
        width: usize::from(room.columns),
        note_rows: usize::from(room.note_rows),
        text_lines: usize::from(room.text_lines),
    })
}

/// The pattern whose notes a visit shows.
pub(crate) struct UiShownPattern {
    pub(crate) name: String,
    pub(crate) is_kit: bool,
    pub(crate) view: PatternView,
    pub(crate) opened_from: OpenedFrom,
}

impl UiShownPattern {
    /// The pattern's page shown, read from the set.
    pub(crate) fn page<'a>(&'a self, document: &'a Document) -> PatternPage<'a> {
        let (name, view) = (&self.name, &self.view);
        PatternPage { document, name, view, opened_from: self.opened_from }
    }

    /// The pattern's drawing, scrolled as given.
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
        is_in_box: page.is_in_box(),
        fixed_rows: view.fixed_rows(),
        backdrop: view.behind().backdrop(),
        scroll,
    }
}

/// A pattern's drawing laid out in the room the glass has from how far it was scrolled, as the page draws it, its
/// cursor's step and row written back to the visit, so that it scrolls only as far as shows its cursor: how far it is
/// scrolled now; none for another page or tab.
pub(crate) fn lay_out_drawing(
    document: &Document,
    (room, scroll): (Option<UiGlassRoom>, PatternScroll),
    visit: &mut PageVisit,
) -> Option<PatternScroll> {
    let shown = shown_pattern(document, visit)?;
    let laid = shown.drawing(document, scroll).laid_out(drawing_room(room));
    let mut view = shown.view.clone();
    view.go_to(laid.cursor);
    visit.pattern = view;
    Some(laid.scroll)
}

/// The pattern whose notes a visit's page shows, with its view; none for another page, and for a pattern that the set
/// does not have.
pub(crate) fn shown_pattern(document: &Document, visit: &PageVisit) -> Option<UiShownPattern> {
    let name = visit.shown_pattern(document.scope())?;
    let is_kit = document.setlist().pattern_type(&name)? == TrackType::Kit;
    let opened_from = visit.context.opened_from();
    Some(UiShownPattern { name, is_kit, view: visit.pattern.clone(), opened_from })
}

fn describe(
    document: &Document,
    layout: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let name = &visit.shown_pattern(document.scope())?;
    let view = &visit.pattern;
    let page = PatternPage { document, name, view, opened_from: visit.context.opened_from() };
    let tab = visit.shown_tab(document.scope());
    let mut described = describe_sourced_page(layout, tab, document)?;
    let mut numbers = UiDetailsNumbers::from_page(&described);
    let room = drawing_room(shown.room);
    let fields_room = header_room(shown.room, least_value_cells);
    described.groups = lines_over_notes(&page, &fields_room, &mut numbers);
    let drawn = drawing_of(&page, shown.scroll).body(room).drawing;
    let drawn = UiDrawing::new(Some(numbers.target()), drawn);
    described.grid = Some(UiDrawing { height: UiDrawingHeight::Room, ..drawn });
    described.box_buttons = box_buttons(&page, &mut numbers);
    described.pattern_row = pattern_row(document, visit, &mut numbers);
    Some(described)
}

/// The fields over a pattern's notes, in as few lines as they fit in: its count of steps, the first group of its page's
/// fields, what is behind a roll's notes, then the other groups.
fn lines_over_notes(
    page: &PatternPage<'_>,
    room: &UiHeaderRoom,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let document = page.document;
    let object = PageObject::Pattern(PatternRef { name: page.name.to_string() });
    let drawn_tab: Option<PageTab> = Page::of(&object).tab(&object, document.scope(), None);
    let lines = drawn_tab.map(|tab| tab.lines).unwrap_or_default();
    let mut lines =
        lines.iter().map(|line| line_fields(line, document, numbers)).collect::<Vec<_>>();
    let mut top = vec![size_field(page, numbers.target())];
    if !lines.is_empty() {
        top.extend(lines.remove(0));
    }
    let sources = match page.is_kit() {
        true => Vec::new(),
        false => source_fields(document, page.view.behind(), numbers),
    };
    let in_line = |field| shown_in_line(field, page);
    let others = lines.into_iter().map(|line| line.into_iter().map(in_line).collect());
    let groups = [top, sources].into_iter().chain(others);
    let headers = groups.map(|group| header_group(group, room.least_value_cells)).collect();
    joined_headers(headers, room.cells)
}

/// The Words of a pattern as a button, since their lines do not fit in a line of fields, lit where the pattern has words.
/// Any other field as it is.
fn shown_in_line(field: UiFieldDescription, page: &PatternPage<'_>) -> UiFieldDescription {
    if !matches!(field.control, UiFieldControl::TextArea(_)) {
        return field;
    }
    let availability = Availability::active_if(page.rows().pattern().has_words());
    let control = UiFieldControl::PromptButton { icon: Some(Icon::Paragraph), availability };
    UiFieldDescription { control, ..field }
}

/// The room of the fields over a drawing, in the cells of their own type, and the least cells that each value is given.
pub(crate) fn header_room(
    room: Option<UiGlassRoom>,
    least_value_cells: fn(&UiFieldDescription) -> u32,
) -> UiHeaderRoom {
    let cells = room.map_or(BODY.width as u32, |room| room.field_columns.into());
    UiHeaderRoom { cells, least_value_cells }
}

/// The least cells of a value over the drawing: of Steps the longest count's, and of Grouping those of the widest
/// grouping of any time signature that Time lists.
fn least_value_cells(field: &UiFieldDescription) -> u32 {
    match field.subject.as_ref().map(|subject| &subject.id) {
        Some(FieldId::Size) => cells(&MAX_STEPS.to_string()),
        Some(FieldId::Setting { setting, .. }) if *setting == GROUPING.id() => {
            let groupings = Grouping::every_listed().map(|grouping| cells(&grouping.to_text()));
            groupings.max().unwrap_or(0)
        }
        _ => 0,
    }
}

/// The pattern's count of steps, a field that Size changes.
fn size_field(page: &PatternPage<'_>, target: UiTargetId) -> UiFieldDescription {
    let label = labels::MSG_STEPS_SHORT_LABEL.to_string();
    let subject = UiFieldSubject::of(FieldId::Size);
    UiFieldDescription::edited(target, label, UiFieldControl::Prompted, subject)
        .with_value(page.step_count().to_string())
}

/// The buttons under the piano roll, one a box of the settings that the pattern's steps have; none under a kit's grid,
/// which shows its settings always.
fn box_buttons(page: &PatternPage<'_>, numbers: &mut UiDetailsNumbers) -> Vec<UiBoxButton> {
    if page.is_kit() {
        return Vec::new();
    }
    let open = page.open_box();
    let rows = page.rows();
    let button = |section: RowSection| UiBoxButton {
        target: numbers.target(),
        section: Some(section),
        icon: Some(section.icon()),
        label: section.label().to_string(),
        is_open: open == Some(section),
        has_settings: rows.has_settings(section),
    };
    rows.boxed_sections().into_iter().map(button).collect()
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
