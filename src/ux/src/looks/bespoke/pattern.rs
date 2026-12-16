// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page, a tab a thing it shows: first Details, its name, its size and its settings as fields; then, where
//! each applies, Kit (a kit's grid), Roll (the piano roll) and Grid (the steps, every section under its heading).

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_drawing::geometry::Size;
use llamatron_drawing::text::Text;
use llamatron_model::addresses::PatternRef;
use llamatron_model::constants::tabs;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::trail::PageVisit;
use llamatron_session::pattern_page::{MelodicView, PatternPage, PatternShown, PatternView};
use llamatron_strings::text::window::ActionTitle;

use crate::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject, UiPageSection,
};
use crate::description::grid::UiCharacterGrid;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::describe_sourced_page;
use crate::looks::pages::{object_page, UiShownVisit};
use crate::window::input::UiGlassRoom;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: SidebarMode::Patterns, describe };

/// The room the glass has for a pattern's drawing at 1280 by 800, in cells, the short legend's lines under it, until the
/// page has measured its own.
const BODY: Size = Size { width: 100, height: 23 };

/// The room the glass has for a pattern's drawing, in cells: as the page measured it, else at 1280 by 800.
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
    let object =
        PageObject::Pattern(PatternRef { name: pattern_name(document, visit)?.to_string() });
    let tabs = Page::of(&object).tabs(&object, document.scope());
    let names: Vec<TabName> = tabs.into_iter().map(|tab| tab.name).collect();
    let chosen = names.iter().position(|name| Some(*name) == visit.tab).unwrap_or(0);
    Some((names, chosen))
}

/// A pattern's page as a visit shows it: the pattern's name, the tab shown, and the view of the pattern that tab draws.
pub(crate) struct UiShownPattern {
    pub(crate) name: String,
    pub(crate) tab: TabName,
    pub(crate) view: PatternView,
}

impl UiShownPattern {
    /// The pattern's page shown, read from the set.
    pub(crate) fn page<'a>(&'a self, document: &'a Document) -> PatternPage<'a> {
        PatternPage { document, name: &self.name, opened_track: None, view: &self.view }
    }
}

/// The piano roll's view laid out in the room the glass has, as the page draws it, and stored, so that the roll scrolls
/// only to keep its cursor in sight, as the text UI's does; nothing for another page or tab.
pub(crate) fn lay_out_roll(document: &Document, room: Option<UiGlassRoom>, visit: &mut PageVisit) {
    let Some(shown) = shown_pattern(document, visit).filter(|shown| shown.tab == tabs::ROLL) else {
        return;
    };
    let room = drawing_room(room);
    visit.pattern = shown.page(document).laid_out(room);
}

/// The pattern a visit's page shows, the tab shown and the view it draws; none for another page.
pub(crate) fn shown_pattern(document: &Document, visit: &PageVisit) -> Option<UiShownPattern> {
    let name = pattern_name(document, visit)?.to_string();
    let tab = shown_tab(document, visit)?;
    Some(UiShownPattern { name, tab, view: view_on(tab, visit) })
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

fn describe(document: &Document, name: &str, shown: &UiShownVisit) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let tab = shown_tab(document, visit)?;
    let view = view_on(tab, visit);
    let page = PatternPage { document, name, opened_track: None, view: &view };
    let layout =
        object_page(&PageObject::Pattern(PatternRef { name: name.to_string() }), document)?;
    let mut described = describe_sourced_page(layout, Some(tab), document)?;
    let next = UiTargetId(described.places().iter().map(|(target, _)| target.0).max().unwrap_or(0));
    if tab == tabs::DETAILS {
        add_size(&mut described, &page, next);
    } else {
        described.groups.clear();
        draw(&mut described, &page, (next, shown.sounding), drawing_room(shown.room));
    }
    Some(described)
}

/// The pattern's count of steps, a field under its name that Size changes.
fn add_size(described: &mut UiDetailsDescription, page: &PatternPage<'_>, last: UiTargetId) {
    let label = ActionTitle::SIZE.to_string();
    let target = UiTargetId(last.0 + 1);
    let subject = UiFieldSubject::of(FieldId::Size);
    let field = UiFieldDescription::edited(target, label, UiFieldControl::Prompted, subject)
        .with_value(page.step_count().to_string());
    if let Some(column) = described.groups.first_mut().and_then(|group| group.columns.first_mut()) {
        column.fields.push(field);
    }
}

/// The pattern's drawing in the view the tab shows, the step sounding where one is, in the room the glass has for it:
/// the steps with every section under its heading, or the piano roll or a kit's grid; each heading and each drawing numbered after the last target, a
/// drawing's number standing for the cursor in it.
fn draw(
    described: &mut UiDetailsDescription,
    page: &PatternPage<'_>,
    (last, sounding): (UiTargetId, Option<usize>),
    body: Size,
) {
    let mut targets = (last.0 + 1..).map(UiTargetId);
    let mut drawing =
        |lines: &[Text]| UiCharacterGrid { target: targets.next(), ..character_grid(lines) };
    let shown = page.shown();
    if shown != PatternShown::Steps {
        let laid_out = page.laid_out(body);
        let page = PatternPage { view: &laid_out, ..*page };
        let drawn = match shown {
            PatternShown::KitGrid => page.kit_body(page.pattern(), body, sounding),
            _ => page.roll_body(body, sounding),
        };
        described.grid = Some(drawing(&drawn.lines));
        return;
    }
    let steps = page.steps_sections(body.width, sounding);
    described.grid = Some(drawing(&steps.above));
    let grids: Vec<UiCharacterGrid> =
        steps.sections.iter().map(|section| drawing(&section.lines)).collect();
    described.closing = Some(character_grid(&steps.closing));
    described.sections = steps
        .sections
        .into_iter()
        .zip(grids)
        .zip(&mut targets)
        .map(|((section, grid), target)| UiPageSection {
            target,
            section: Some(section.section),
            title: section.section.shown_name().to_string(),
            line: section.heading.text().trim_end().to_string(),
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
