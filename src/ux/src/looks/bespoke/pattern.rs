// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page, a tab a thing it shows: first Details, its name, its size and its settings as fields; then, where
//! each applies, Kit (a kit's grid), Roll (the piano roll) and Grid (the steps, every section under its heading).

use llamatron_core::editing::described::{HasLayout as _, HasSettings as _, SettingsTab};
use llamatron_document::Document;
use llamatron_drawing::geometry::Size;
use llamatron_drawing::text::Text;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::PatternRef;
use llamatron_model::objects::pattern::notes::shown_pattern_name;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_model::pages::page_tab::{PageTab, TabHead};
use llamatron_session::pattern_page::rows::sections::RowSection;
use llamatron_session::pattern_page::{MelodicView, PatternPage, PatternShown, PatternView};
use llamatron_strings::text::labels::MSG_DETAILS_TAB;
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_PATTERN_CAPTION, MSG_WINDOW_KIT_TAB,
    MSG_WINDOW_PATTERN_CAPTION, MSG_WINDOW_ROLL_TAB,
};
use llamatron_strings::{fill, named};

use crate::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldEdit, UiPageColor,
    UiPageSection, UiPageStripe,
};
use crate::description::grid::UiCharacterGrid;
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Patterns, describe };

/// The room the glass has for a pattern's drawing at 1280 by 800, in cells, the short legend's lines under it, until the
/// page has measured its own.
const BODY: Size = Size { width: 100, height: 23 };

/// The room a visit's glass has for a pattern's drawing, in cells: as the page measured it, else at 1280 by 800.
pub(crate) fn drawing_room(visit: &UiPageVisit) -> Size {
    visit.room.map_or(BODY, |room| Size {
        width: usize::from(room.columns),
        height: usize::from(room.lines),
    })
}

/// A tab of a pattern's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiPatternTab {
    Details,
    Kit,
    Roll,
    Grid,
}

impl UiPatternTab {
    pub(crate) fn title(self) -> &'static str {
        match self {
            UiPatternTab::Details => MSG_DETAILS_TAB,
            UiPatternTab::Kit => MSG_WINDOW_KIT_TAB,
            UiPatternTab::Roll => MSG_WINDOW_ROLL_TAB,
            UiPatternTab::Grid => MSG_WINDOW_GRID_TAB,
        }
    }

    /// The tabs of a pattern of a kind: a kit's grid on a kit pattern, the piano roll and the steps on a melodic one, the
    /// steps alone on a drum's.
    pub(crate) fn of(kind: TrackType) -> &'static [UiPatternTab] {
        match kind {
            TrackType::Kit => &[UiPatternTab::Details, UiPatternTab::Kit],
            TrackType::Normal => &[UiPatternTab::Details, UiPatternTab::Roll, UiPatternTab::Grid],
            TrackType::Drum => &[UiPatternTab::Details, UiPatternTab::Grid],
        }
    }

    /// The view of the pattern the tab draws, its steps' view for Details, which draws none.
    pub(crate) fn view(self, visit: &UiPageVisit) -> PatternView {
        let melodic = match self {
            UiPatternTab::Roll => MelodicView::PianoRoll,
            UiPatternTab::Details | UiPatternTab::Kit | UiPatternTab::Grid => MelodicView::Steps,
        };
        visit.pattern.showing(melodic)
    }
}

/// The name of the pattern a visit shows, where the set has it; none for a visit of another page.
fn pattern_name<'a>(document: &Document, visit: &'a UiPageVisit) -> Option<&'a str> {
    match &visit.address {
        UiPageAddress::Item { mode: UiModeId::Patterns, name } => {
            document.setlist().pattern(name).map(|_| name.as_str())
        }
        _ => None,
    }
}

/// The tabs of the pattern's page a visit shows, and the one shown: the visit's, else Details; none for another page.
fn tabs_of(document: &Document, visit: &UiPageVisit) -> Option<(&'static [UiPatternTab], usize)> {
    let name = pattern_name(document, visit)?;
    let tabs = UiPatternTab::of(document.setlist().pattern(name)?.get(&TRACK_TYPE));
    let title = visit.tab.as_deref();
    let chosen = tabs.iter().position(|tab| Some(tab.title()) == title).unwrap_or(0);
    Some((tabs, chosen))
}

/// A pattern's page as a visit shows it: the pattern's name, the tab shown, and the view of the pattern that tab draws.
pub(crate) struct UiShownPattern {
    pub(crate) name: String,
    pub(crate) tab: UiPatternTab,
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
pub(crate) fn lay_out_roll(document: &Document, visit: &mut UiPageVisit) {
    let Some(shown) =
        shown_pattern(document, visit).filter(|shown| shown.tab == UiPatternTab::Roll)
    else {
        return;
    };
    let room = drawing_room(visit);
    visit.pattern = shown.page(document).laid_out(room, room.height);
}

/// The pattern a visit's page shows, the tab shown and the view it draws; none for another page.
pub(crate) fn shown_pattern(document: &Document, visit: &UiPageVisit) -> Option<UiShownPattern> {
    let name = pattern_name(document, visit)?.to_string();
    let tab = shown_tab(document, visit)?;
    Some(UiShownPattern { name, tab, view: tab.view(visit) })
}

/// The tab of a pattern's page a visit shows; none for another page.
pub fn shown_tab(document: &Document, visit: &UiPageVisit) -> Option<UiPatternTab> {
    let (tabs, chosen) = tabs_of(document, visit)?;
    Some(tabs[chosen])
}

/// What Tab does on a pattern's page: show its next tab, after the last its first; false for another page.
pub fn show_next_tab(document: &Document, visit: &mut UiPageVisit) -> bool {
    let Some((tabs, chosen)) = tabs_of(document, visit) else {
        return false;
    };
    visit.tab = Some(tabs[(chosen + 1) % tabs.len()].title().to_string());
    true
}

fn describe(document: &Document, name: &str, visit: &UiPageVisit) -> Option<UiDetailsDescription> {
    let (tabs, chosen) = tabs_of(document, visit)?;
    let tab = tabs[chosen];
    let view = tab.view(visit);
    let page = PatternPage { document, name, opened_track: None, view: &view };
    let mut placed = Pattern::layout().tab_placements();
    placed.extend(tabs[1..].iter().map(|tab| SettingsTab {
        label: tab.title(),
        top: Vec::new(),
        columns: Vec::new(),
    }));
    let title = placed.get(chosen).map(|tab| tab.label);
    let rows = PatternRef { name: name.to_string() }.shared();
    let mut tabs: Vec<PageTab> =
        placed.into_iter().map(|tab| PageTab::from_placed(tab, &rows)).collect();
    if let Some(first) = tabs.first_mut() {
        first.head = Some(TabHead::Name(name.to_string()));
    }
    let layout = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Patterns, caption: caption(&page) },
        sides: None,
        tabs,
    };
    let mut described = describe_sourced_page(layout, title, document)?;
    let next = UiTargetId(described.places().iter().map(|(target, _)| target.0).max().unwrap_or(0));
    if tab == UiPatternTab::Details {
        add_size(&mut described, &page, next);
    } else {
        described.groups.clear();
        draw(&mut described, &page, (next, visit.sounding), drawing_room(visit));
    }
    Some(described)
}

/// The pattern's count of steps, a field under its name that Size changes.
fn add_size(described: &mut UiDetailsDescription, page: &PatternPage<'_>, last: UiTargetId) {
    let label = ActionTitle::SIZE.to_string();
    let target = UiTargetId(last.0 + 1);
    let field =
        UiFieldDescription::edited(target, label, UiFieldControl::Prompted, UiFieldEdit::Size)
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
    if page.shown() != PatternShown::Steps {
        let laid_out = page.laid_out(body, body.height);
        let drawn = PatternPage { view: &laid_out, ..*page }.drawn(body, sounding);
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
            title: section.title.to_string(),
            line: section.heading.text().trim_end().to_string(),
            is_open: section.is_open,
            grid,
        })
        .collect();
}

/// Open or close the section of a pattern's steps by its heading; false for another page or heading.
pub fn open_or_close_section(document: &Document, visit: &mut UiPageVisit, title: &str) -> bool {
    let section = RowSection::ALL.into_iter().find(|section| section.shown_name() == title);
    let Some(section) = section.filter(|_| pattern_name(document, visit).is_some()) else {
        return false;
    };
    visit.pattern.open_or_close(section.word());
    true
}

/// The page's caption: the pattern's name, and a kit's count of voices.
fn caption(page: &PatternPage<'_>) -> String {
    let name = shown_pattern_name(page.document.setlist(), page.name);
    if page.shown() == PatternShown::KitGrid {
        let words = [(fill::NAME, name.as_str().into()), (fill::COUNT, page.voice_count().into())];
        return named(MSG_WINDOW_KIT_PATTERN_CAPTION, &words);
    }
    named(MSG_WINDOW_PATTERN_CAPTION, &[(fill::NAME, name.as_str().into())])
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
