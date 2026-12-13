// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists, from the tracker's own list pages, and the page each row opens: a pattern's in its two views,
//! the scale's, each groove's, each mixer's, each draw section's; and the set's songs, each song's page and the set's
//! own, which the top bar opens.

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{MSG_HIDE_VISUALIZERS_LABEL, MSG_VISUALIZER_LABEL};
use llamatron_strings::text::window::{
    ERR_WINDOW_STEPS_SECTIONS, MSG_WINDOW_ACTION_HINT, MSG_WINDOW_ALL_PATTERNS,
    MSG_WINDOW_FILE_SETTINGS_CAPTION, MSG_WINDOW_PIANO_ROLL, MSG_WINDOW_STEPS,
    MSG_WINDOW_UNGROUPED_PATTERNS,
};

/// The set's own page's settings the window leaves out: the tracker's visualizers, which the window does not draw.
const LEFT_OUT_OF_SET_FILE: [&str; 2] = [MSG_VISUALIZER_LABEL, MSG_HIDE_VISUALIZERS_LABEL];
use llamatron_ux::captured_pages::page_capture::UiPageView;
use llamatron_ux::captured_pages::sidebar_capture::{UiModeList, UiRowGroup, UiSidebarCapture};
use llamatron_ux::description::details::{UiDetailsDescription, UiPageColor, UiPageSection};
use llamatron_ux::description::grid::UiCharacterGrid;
use llamatron_ux::description::sidebar::{UiModeId, UiSidebarMode};
use llamatron_ux::keys::constants::{DOWN, ENTER, PAGEDOWN, TAB};
use llamatron_ux::window::page_address::UiPageAddress;
use llamatron_ux::window::targets::UiTargetId;

use crate::constants::{
    BLANK, BLANK_TEXT, BOXES, BOX_BOTTOM, CURSOR, DRAWS, DRAW_END, DRAW_FILE, DRAW_MARKS,
    DRAW_NAME_CELLS, FILTER_TARGET, FIRST_MODE_TARGET, FIRST_SHOWN_MODE, GENERATORS,
    GENERATORS_HEADING, GROOVES, GROOVES_HEADING, GROOVE_FILE, MIXERS, MIXER_FILE, MODES,
    NEW_GROUP, NEW_ROW, OPEN_MARK, PATTERNS, PATTERNS_HEADING, PATTERN_FILE, SCALES,
    SCALES_HEADING, SCALE_FILE, SET_FILE, SET_FILE_NAME, SONGS, SONGS_HEADING, SONG_FILE, TAB_EDGE,
    TITLES_JOINED, USE_MARK,
};
use crate::maker::{UiCaptureMaker, UiCaptures};
use crate::screen_pages::{body_lines, drawn_page, list_names, tab_titles};
use crate::targets::UiTargets;

/// The sidebar's capture, every row's page written on the way.
pub fn sidebar_capture(maker: &mut UiCaptureMaker) -> Result<UiSidebarCapture, String> {
    let songs = songs(maker)?;
    let lists = vec![
        scales_list(maker)?,
        patterns_list(maker)?,
        drawn_list(
            maker,
            (UiModeId::Grooves, GROOVES, GROOVES_HEADING),
            (GROOVE_FILE, UiPageColor::Grooves),
        )?,
        mixers_list(maker)?,
        one_group(
            UiModeId::Generators,
            list_names(&maker.screen(&[GENERATORS]), Some(GENERATORS_HEADING), NEW_ROW),
        ),
        draws_list(maker)?,
    ];
    let modes = MODES.iter().zip(FIRST_MODE_TARGET..).map(|((letter, title, id), target)| {
        let words = [(fill::ACTION, (*title).into()), (fill::KEY, (*letter).into())];
        UiSidebarMode {
            target: UiTargetId(target),
            id: *id,
            title: (*title).to_string(),
            hint: named(MSG_WINDOW_ACTION_HINT, &words),
            is_chosen: *id == FIRST_SHOWN_MODE,
            color: id.color(),
        }
    });
    Ok(UiSidebarCapture { modes: modes.collect(), filter: UiTargetId(FILTER_TARGET), lists, songs })
}

fn one_group(mode: UiModeId, names: Vec<String>) -> UiModeList {
    UiModeList { mode, groups: vec![UiRowGroup { group: None, names }] }
}

fn item(mode: UiModeId, name: &str) -> UiPageAddress {
    UiPageAddress::Item { mode, name: name.to_string() }
}

/// The keys that reach the page of a list page's row: the page's key, Down to the row, ENTER.
fn row_keys(page: &str, row: usize) -> Vec<&str> {
    [vec![page], vec![DOWN; row], vec![ENTER]].concat()
}

/// A list page's rows, each opening a page the terminal draws.
fn drawn_list(
    maker: &mut UiCaptureMaker,
    (mode, page, heading): (UiModeId, &str, &str),
    (file, color): (&str, UiPageColor),
) -> Result<UiModeList, String> {
    let names = list_names(&maker.screen(&[page]), Some(heading), NEW_ROW);
    for (row, name) in names.iter().enumerate() {
        let capture = drawn_page(&maker.screen(&row_keys(page, row)), color);
        maker.write_page(&[file, name], item(mode, name), UiCaptures::Tabs(vec![capture]))?;
    }
    Ok(one_group(mode, names))
}

/// The scales, each by its name without the mark of what uses it ("G Major (song)"), its page drawn.
fn scales_list(maker: &mut UiCaptureMaker) -> Result<UiModeList, String> {
    let names = list_names(&maker.screen(&[SCALES]), Some(SCALES_HEADING), NEW_ROW);
    let names: Vec<String> =
        names.iter().map(|name| name.split(USE_MARK).next().unwrap_or(name).to_string()).collect();
    for (row, name) in names.iter().enumerate() {
        let capture = drawn_page(&maker.screen(&row_keys(SCALES, row)), UiPageColor::Scales);
        let address = item(UiModeId::Scales, name);
        maker.write_page(&[SCALE_FILE, name], address, UiCaptures::Tabs(vec![capture]))?;
    }
    Ok(one_group(UiModeId::Scales, names))
}

/// Every pattern group's patterns, each pattern's page in its two views: the piano roll it opens on, the steps on
/// Tab.
fn patterns_list(maker: &mut UiCaptureMaker) -> Result<UiModeList, String> {
    let groups = tab_titles(&maker.screen(&[PATTERNS]));
    let mut found = Vec::new();
    for (at, group) in groups.into_iter().filter(|title| title != NEW_GROUP).enumerate() {
        let to_group = [vec![PATTERNS], vec![PAGEDOWN; at]].concat();
        let names = list_names(&maker.screen(&to_group), Some(PATTERNS_HEADING), NEW_ROW);
        for (row, name) in names.iter().enumerate() {
            let to_pattern = [to_group.clone(), vec![DOWN; row], vec![ENTER]].concat();
            let roll = drawn_page(&maker.pattern_screen(&to_pattern), UiPageColor::Patterns);
            let to_steps = [to_pattern.as_slice(), &[TAB]].concat();
            let steps = steps_page(maker, &to_steps)?;
            let views = vec![
                UiPageView { name: MSG_WINDOW_PIANO_ROLL.to_string(), page: roll },
                UiPageView { name: MSG_WINDOW_STEPS.to_string(), page: steps },
            ];
            let address = item(UiModeId::Patterns, name);
            maker.write_page(&[PATTERN_FILE, name], address, UiCaptures::Views(views))?;
        }
        found.push(UiRowGroup { group: Some(group), names });
    }
    Ok(UiModeList { mode: UiModeId::Patterns, groups: [filter_groups(&found), found].concat() })
}

/// The pattern group filter's first two choices, before the groups: every pattern, shown first, and the patterns in
/// no group, which the tracker's groups leave none of.
fn filter_groups(groups: &[UiRowGroup]) -> Vec<UiRowGroup> {
    let every = groups.iter().flat_map(|group| group.names.iter().cloned()).collect();
    vec![
        UiRowGroup { group: Some(MSG_WINDOW_ALL_PATTERNS.to_string()), names: every },
        UiRowGroup { group: Some(MSG_WINDOW_UNGROUPED_PATTERNS.to_string()), names: Vec::new() },
    ]
}

/// A pattern's steps, drawn on a screen tall enough for every row: the rows above the first section as the terminal
/// draws them, then each section the tracker lists, opening and closing, open where the tracker opens it at the start;
/// each section's lines are read with every section opened (PageDown to its heading, ENTER on one closed). Refused
/// where a section does not open so.
fn steps_page(maker: &UiCaptureMaker, to_steps: &[&str]) -> Result<UiDetailsDescription, String> {
    let shut = maker.steps_screen(to_steps);
    let body = body_lines(&shut);
    let headings: Vec<(usize, bool, String)> = body
        .iter()
        .enumerate()
        .filter_map(|(at, line)| section_heading(line).map(|(is_open, title)| (at, is_open, title)))
        .collect();
    let mut keys = to_steps.to_vec();
    for (_, is_open, _) in &headings {
        keys.push(PAGEDOWN);
        if !is_open {
            keys.push(ENTER);
        }
    }
    let opened_screen = maker.steps_screen(&keys);
    let opened = body_lines(&opened_screen);
    let starts: Vec<usize> = (0..opened.len())
        .filter(|at| section_heading(&opened[*at]).is_some_and(|(is_open, _)| is_open))
        .collect();
    if starts.len() != headings.len() {
        let titles: Vec<&str> = headings.iter().map(|(_, _, title)| title.as_str()).collect();
        let names = [(fill::NAMES, titles.join(TITLES_JOINED).into())];
        return Err(named(ERR_WINDOW_STEPS_SECTIONS, &names));
    }
    let mut targets = UiTargets::default();
    let mut sections = Vec::new();
    for (at, ((_, is_open, title), start)) in headings.iter().zip(&starts).enumerate() {
        let end = starts.get(at + 1).copied().unwrap_or_else(|| table_end(opened, *start));
        let lines = opened[start + 1..end].to_vec();
        let grid = UiCharacterGrid { lines };
        let target = targets.next_target();
        sections.push(UiPageSection { target, title: title.clone(), is_open: *is_open, grid });
    }
    let first = headings.first().map_or(body.len(), |(at, ..)| *at);
    let mut page = drawn_page(&shut, UiPageColor::Patterns);
    page.grid = Some(UiCharacterGrid { lines: body[..first].to_vec() });
    let every_line: usize = sections.iter().map(|section| section.grid.lines.len() + 1).sum();
    page.tab_box.rows = u32::try_from(first + every_line).unwrap_or(u32::MAX);
    page.sections = sections;
    Ok(page)
}

/// A section's heading in the steps, where a line is one: whether it is open by its mark, and its title.
fn section_heading(line: &str) -> Option<(bool, String)> {
    let text = line.trim_matches(|letter: char| letter == TAB_EDGE || letter.is_whitespace());
    let (mark, title) = text.split_once(BLANK)?;
    let is_mark = mark.chars().count() == 1 && mark.starts_with(DRAW_MARKS);
    let is_heading =
        is_mark && !title.is_empty() && !title.contains(|letter| BOXES.contains(letter));
    is_heading.then(|| (mark.starts_with(OPEN_MARK), title.trim().to_string()))
}

/// The line past a table's bottom edge, the first at or after a line; the lines' end where there is none.
fn table_end(lines: &[String], from: usize) -> usize {
    let bottom = lines[from..].iter().position(|line| line.trim_start().starts_with(BOX_BOTTOM));
    bottom.map_or(lines.len(), |at| from + at + 1)
}

/// The mixers, each its tab of the Mixers page, which opens on that tab.
fn mixers_list(maker: &mut UiCaptureMaker) -> Result<UiModeList, String> {
    let tabs = maker.tabs(&[MIXERS], UiPageColor::Mixers)?;
    let names: Vec<String> =
        tabs.iter().filter_map(|tab| tab.chosen_tab().map(|chosen| chosen.title.clone())).collect();
    for (at, name) in names.iter().enumerate() {
        let mut turned = tabs.clone();
        turned.rotate_left(at);
        let address = item(UiModeId::Mixers, name);
        maker.write_page(&[MIXER_FILE, name], address, UiCaptures::Tabs(turned))?;
    }
    Ok(one_group(UiModeId::Mixers, names))
}

/// The draw sections, each opening the Draws page with every section on it, that one open and the cursor on it; each
/// section's lines are the tracker's while it is open.
fn draws_list(maker: &mut UiCaptureMaker) -> Result<UiModeList, String> {
    let lines = maker.screen(&[DRAWS]);
    let names: Vec<String> =
        body_lines(&lines).iter().filter_map(|line| draw_section(line)).collect();
    let mut targets = UiTargets::default();
    let mut sections = Vec::new();
    for (row, name) in names.iter().enumerate() {
        let opened = maker.screen(&row_keys(DRAWS, row));
        let lines = section_lines(body_lines(&opened), name);
        sections.push(UiPageSection {
            target: targets.next_target(),
            title: name.clone(),
            is_open: false,
            grid: UiCharacterGrid { lines },
        });
    }
    for (row, name) in names.iter().enumerate() {
        let mut page = drawn_page(&lines, UiPageColor::Draws);
        page.grid = None;
        page.sections = sections.clone();
        page.sections[row].is_open = true;
        page.tab_box.rows = section_rows(&page.sections);
        page.cursor = Some(page.sections[row].target);
        let address = item(UiModeId::Draws, name);
        maker.write_page(&[DRAW_FILE, name], address, UiCaptures::Tabs(vec![page]))?;
    }
    Ok(one_group(UiModeId::Draws, names))
}

/// The rows the tab box keeps for sections: a row each, and the lines of the longest, so that it keeps its size as any
/// one opens.
fn section_rows(sections: &[UiPageSection]) -> u32 {
    let longest = sections.iter().map(|section| section.grid.lines.len()).max().unwrap_or_default();
    u32::try_from(sections.len() + longest).unwrap_or(u32::MAX)
}

/// The lines of an open draw section, from below its own row to the next section's row, the blank lines at its end
/// left out.
fn section_lines(lines: &[String], name: &str) -> Vec<String> {
    let start = lines.iter().position(|line| draw_section(line).as_deref() == Some(name));
    let after = start.map_or(lines.len(), |start| start + 1);
    let rest = &lines[after..];
    let end = rest.iter().position(|line| draw_section(line).is_some()).unwrap_or(rest.len());
    let mut section = rest[..end].to_vec();
    while section.last().is_some_and(|line| line.trim().is_empty()) {
        section.pop();
    }
    section
}

/// A draw section's name, where a line is its row: its open or closed mark, then its name of two letters ending in D.
fn draw_section(line: &str) -> Option<String> {
    let text = line.replace(CURSOR, BLANK_TEXT);
    let (mark, name) = text.trim().split_once(BLANK)?;
    let is_mark = mark.chars().count() == 1 && mark.starts_with(DRAW_MARKS);
    let is_name = name.chars().count() == DRAW_NAME_CELLS && name.ends_with(DRAW_END);
    (is_mark && is_name).then(|| name.to_string())
}

/// The set's songs by name, each song's settings page written with its tabs, and the set's own File/Global page,
/// captioned as the settings of every song of the set, its visualizers left out.
fn songs(maker: &mut UiCaptureMaker) -> Result<Vec<String>, String> {
    let mut captures = maker.tabs(&[SET_FILE], UiPageColor::SetFile)?;
    for capture in &mut captures {
        capture.stripe.caption = MSG_WINDOW_FILE_SETTINGS_CAPTION.to_string();
        capture.leave_out_fields(&LEFT_OUT_OF_SET_FILE);
    }
    maker.write_page(&[SET_FILE_NAME], UiPageAddress::SetFile, UiCaptures::Tabs(captures))?;
    let names = list_names(&maker.screen(&[SONGS]), Some(SONGS_HEADING), NEW_ROW);
    for (row, name) in names.iter().enumerate() {
        let captures = maker.tabs(&row_keys(SONGS, row), UiPageColor::Songs)?;
        let address = UiPageAddress::Song { name: name.clone() };
        maker.write_page(&[SONG_FILE, name], address, UiCaptures::Tabs(captures))?;
    }
    Ok(names)
}
