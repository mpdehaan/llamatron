// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page, a tab a thing it shows: first Details, its name, its size and its settings as fields; then, where
//! each applies, Kit (a kit's grid), Roll (the piano roll) and Grid (the steps, every section under its heading).

use llamatron_core::editing::described::{HasLayout as _, HasSettings as _, SettingsTab};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_session::document::addresses::PatternRef;
use llamatron_session::document::Document;
use llamatron_session::drawing::geometry::Size;
use llamatron_session::music::patterns::shown_pattern_name;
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
    UiPageSection, UiPageStripe, UiTabBoxMeasure,
};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::{describe_layout_page, UiHeadFields, UiLayoutPage};
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;
use crate::window::targets::UiTargetId;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Patterns, describe };

/// The room the glass has for a pattern's drawing at 1280 by 800, in cells.
const BODY: Size = Size { width: 100, height: 21 };

/// A tab of a pattern's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiPatternTab {
    Details,
    Kit,
    Roll,
    Grid,
}

impl UiPatternTab {
    fn title(self) -> &'static str {
        match self {
            UiPatternTab::Details => MSG_DETAILS_TAB,
            UiPatternTab::Kit => MSG_WINDOW_KIT_TAB,
            UiPatternTab::Roll => MSG_WINDOW_ROLL_TAB,
            UiPatternTab::Grid => MSG_WINDOW_GRID_TAB,
        }
    }

    /// The tabs of a pattern of a kind: a kit's grid on a kit pattern, the piano roll and the steps on a melodic one, the
    /// steps alone on a drum's.
    fn of(kind: TrackType) -> &'static [UiPatternTab] {
        match kind {
            TrackType::Kit => &[UiPatternTab::Details, UiPatternTab::Kit],
            TrackType::Normal => &[UiPatternTab::Details, UiPatternTab::Roll, UiPatternTab::Grid],
            TrackType::Drum => &[UiPatternTab::Details, UiPatternTab::Grid],
        }
    }

    /// The view of the pattern the tab draws, its steps' view for Details, which draws none.
    fn view(self, visit: &UiPageVisit) -> PatternView {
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
    let layout = UiLayoutPage {
        address: &PatternRef { name: name.to_string() },
        stripe: UiPageStripe { color: UiPageColor::Patterns, caption: caption(&page) },
        tabs: placed,
        chosen,
        head: Some(UiHeadFields::name(name)),
    };
    let mut described = describe_layout_page(&layout, document);
    let next = UiTargetId(described.places().iter().map(|(target, _)| target.0).max().unwrap_or(0));
    if tab == UiPatternTab::Details {
        add_size(&mut described, &page, next);
    } else {
        described.groups.clear();
        draw(&mut described, &page, next);
    }
    Some(described)
}

/// The pattern's count of steps, a field under its name that Size changes.
fn add_size(described: &mut UiDetailsDescription, page: &PatternPage<'_>, last: UiTargetId) {
    let field = UiFieldDescription {
        target: UiTargetId(last.0 + 1),
        label: ActionTitle::SIZE.to_string(),
        value_text: page.step_count().to_string(),
        control: UiFieldControl::Prompted,
        source_text: None,
        is_locked: false,
        edit: Some(UiFieldEdit::Size),
    };
    if let Some(column) = described.groups.first_mut().and_then(|group| group.columns.first_mut()) {
        column.fields.push(field);
    }
}

/// The pattern's drawing in the view the tab shows: the steps with every section under its heading, each numbered after
/// the last target, or the piano roll or a kit's grid.
fn draw(described: &mut UiDetailsDescription, page: &PatternPage<'_>, last: UiTargetId) {
    if page.shown() != PatternShown::Steps {
        let laid_out = page.laid_out(BODY, BODY.height);
        let drawn = PatternPage { view: &laid_out, ..*page }.drawn(BODY, None);
        described.grid = Some(character_grid(&drawn.lines));
        return;
    }
    let steps = page.steps_sections(BODY.width);
    described.grid = Some(character_grid(&steps.above));
    described.sections = (last.0 + 1..)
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
    let name = shown_pattern_name(page.name);
    if page.shown() == PatternShown::KitGrid {
        let words = [(fill::NAME, name.as_str().into()), (fill::COUNT, page.voice_count().into())];
        return named(MSG_WINDOW_KIT_PATTERN_CAPTION, &words);
    }
    named(MSG_WINDOW_PATTERN_CAPTION, &[(fill::NAME, name.as_str().into())])
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
