// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists, from the tracker's own list pages, and the page each row opens: a pattern's in its two views,
//! the song's, the scale's, each groove's, each mixer's, each draw section's, and the set's own.

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_ACTION_HINT;
use llamatron_ux::description::details::{PageColor, PageSection};
use llamatron_ux::description::grid::CharacterGrid;
use llamatron_ux::description::sidebar::{ModeId, SidebarMode};
use llamatron_ux::keys::constants::{DOWN, ENTER, PAGEDOWN, TAB};
use llamatron_ux::sample_pages::page_sample::PageView;
use llamatron_ux::sample_pages::sidebar_sample::{ModeList, RowGroup, SidebarSample};
use llamatron_ux::window::page_address::PageAddress;
use llamatron_ux::window::targets::TargetId;

use crate::constants::{
    BLANK, BLANK_TEXT, CURSOR, DRAWS, DRAW_END, DRAW_FILE, DRAW_MARKS, DRAW_NAME_CELLS,
    FILTER_TARGET, FIRST_MODE_TARGET, FIRST_SHOWN_MODE, GENERATORS, GENERATORS_HEADING, GROOVES,
    GROOVES_HEADING, GROOVE_FILE, MIXERS, MIXER_FILE, MODES, NEW_GROUP, NEW_ROW, PATTERNS,
    PATTERNS_HEADING, PATTERN_FILE, PIANO_ROLL, SCALES, SCALES_HEADING, SCALE_FILE, SET_FILE,
    SET_FILE_NAME, SET_ROW, SONGS, SONGS_HEADING, SONG_FILE, STEPS, USE_MARK,
};
use crate::maker::{SampleMaker, Samples};
use crate::screen_pages::{body_lines, drawn_page, list_names, tab_titles};
use crate::targets::Targets;

/// The sidebar's sample, every row's page written on the way.
pub fn sidebar_sample(maker: &mut SampleMaker) -> Result<SidebarSample, String> {
    let lists = vec![
        songs_list(maker)?,
        scales_list(maker)?,
        patterns_list(maker)?,
        drawn_list(
            maker,
            (ModeId::Grooves, GROOVES, GROOVES_HEADING),
            (GROOVE_FILE, PageColor::Grooves),
        )?,
        mixers_list(maker)?,
        one_group(
            ModeId::Generators,
            list_names(&maker.screen(&[GENERATORS]), Some(GENERATORS_HEADING), NEW_ROW),
        ),
        draws_list(maker)?,
    ];
    let modes = MODES.iter().zip(FIRST_MODE_TARGET..).map(|((letter, title, id), target)| {
        let words = [(fill::ACTION, (*title).into()), (fill::KEY, (*letter).into())];
        SidebarMode {
            target: TargetId(target),
            id: *id,
            title: (*title).to_string(),
            hint: named(MSG_WINDOW_ACTION_HINT, &words),
            is_chosen: *id == FIRST_SHOWN_MODE,
        }
    });
    Ok(SidebarSample { modes: modes.collect(), filter: TargetId(FILTER_TARGET), lists })
}

fn one_group(mode: ModeId, names: Vec<String>) -> ModeList {
    ModeList { mode, page: None, groups: vec![RowGroup { group: None, names }] }
}

fn item(mode: ModeId, name: &str) -> PageAddress {
    PageAddress::Item { mode, name: name.to_string() }
}

/// The keys that reach the page of a list page's row: the page's key, Down to the row, ENTER.
fn row_keys(page: &str, row: usize) -> Vec<&str> {
    [vec![page], vec![DOWN; row], vec![ENTER]].concat()
}

/// A list page's rows, each opening a page with tabs.
fn listed(
    maker: &mut SampleMaker,
    (mode, page, heading): (ModeId, &str, &str),
    (file, color): (&str, PageColor),
) -> Result<ModeList, String> {
    let names = list_names(&maker.screen(&[page]), Some(heading), NEW_ROW);
    for (row, name) in names.iter().enumerate() {
        let samples = maker.tabs(&row_keys(page, row), color)?;
        maker.write_page(&[file, name], item(mode, name), Samples::Tabs(samples))?;
    }
    Ok(one_group(mode, names))
}

/// A list page's rows, each opening a page the terminal draws.
fn drawn_list(
    maker: &mut SampleMaker,
    (mode, page, heading): (ModeId, &str, &str),
    (file, color): (&str, PageColor),
) -> Result<ModeList, String> {
    let names = list_names(&maker.screen(&[page]), Some(heading), NEW_ROW);
    for (row, name) in names.iter().enumerate() {
        let sample = drawn_page(&maker.screen(&row_keys(page, row)), color);
        maker.write_page(&[file, name], item(mode, name), Samples::Tabs(vec![sample]))?;
    }
    Ok(one_group(mode, names))
}

/// The scales, each by its name without the mark of what uses it ("G Major (song)"), its page drawn.
fn scales_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let names = list_names(&maker.screen(&[SCALES]), Some(SCALES_HEADING), NEW_ROW);
    let names: Vec<String> =
        names.iter().map(|name| name.split(USE_MARK).next().unwrap_or(name).to_string()).collect();
    for (row, name) in names.iter().enumerate() {
        let sample = drawn_page(&maker.screen(&row_keys(SCALES, row)), PageColor::Scales);
        let address = item(ModeId::Scales, name);
        maker.write_page(&[SCALE_FILE, name], address, Samples::Tabs(vec![sample]))?;
    }
    Ok(one_group(ModeId::Scales, names))
}

/// Every pattern group's patterns, each pattern's page in its two views: the piano roll it opens on, the steps on
/// Tab.
fn patterns_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let groups = tab_titles(&maker.screen(&[PATTERNS]));
    let mut found = Vec::new();
    for (at, group) in groups.into_iter().filter(|title| title != NEW_GROUP).enumerate() {
        let to_group = [vec![PATTERNS], vec![PAGEDOWN; at]].concat();
        let names = list_names(&maker.screen(&to_group), Some(PATTERNS_HEADING), NEW_ROW);
        for (row, name) in names.iter().enumerate() {
            let to_pattern = [to_group.clone(), vec![DOWN; row], vec![ENTER]].concat();
            let roll = drawn_page(&maker.pattern_screen(&to_pattern), PageColor::Patterns);
            let to_steps = [to_pattern.as_slice(), &[TAB]].concat();
            let steps = drawn_page(&maker.pattern_screen(&to_steps), PageColor::Patterns);
            let views = vec![
                PageView { name: PIANO_ROLL.to_string(), page: roll },
                PageView { name: STEPS.to_string(), page: steps },
            ];
            let address = item(ModeId::Patterns, name);
            maker.write_page(&[PATTERN_FILE, name], address, Samples::Views(views))?;
        }
        found.push(RowGroup { group: Some(group), names });
    }
    Ok(ModeList { mode: ModeId::Patterns, page: None, groups: found })
}

/// The mixers, each its tab of the Mixers page, which opens on that tab.
fn mixers_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let tabs = maker.tabs(&[MIXERS], PageColor::Mixers)?;
    let names: Vec<String> =
        tabs.iter().filter_map(|tab| tab.chosen_tab().map(|chosen| chosen.title.clone())).collect();
    for (at, name) in names.iter().enumerate() {
        let mut turned = tabs.clone();
        turned.rotate_left(at);
        let address = item(ModeId::Mixers, name);
        maker.write_page(&[MIXER_FILE, name], address, Samples::Tabs(turned))?;
    }
    Ok(one_group(ModeId::Mixers, names))
}

/// The draw sections, each opening the Draws page with every section on it, that one open and the cursor on it; each
/// section's lines are the tracker's while it is open.
fn draws_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let lines = maker.screen(&[DRAWS]);
    let names: Vec<String> =
        body_lines(&lines).iter().filter_map(|line| draw_section(line)).collect();
    let mut targets = Targets::default();
    let mut sections = Vec::new();
    for (row, name) in names.iter().enumerate() {
        let opened = maker.screen(&row_keys(DRAWS, row));
        let lines = section_lines(body_lines(&opened), name);
        sections.push(PageSection {
            target: targets.next_target(),
            title: name.clone(),
            is_open: false,
            grid: CharacterGrid { lines },
        });
    }
    for (row, name) in names.iter().enumerate() {
        let mut page = drawn_page(&lines, PageColor::Draws);
        page.grid = None;
        page.sections = sections.clone();
        page.sections[row].is_open = true;
        page.tab_box.rows = section_rows(&page.sections);
        page.cursor = Some(page.sections[row].target);
        let address = item(ModeId::Draws, name);
        maker.write_page(&[DRAW_FILE, name], address, Samples::Tabs(vec![page]))?;
    }
    Ok(one_group(ModeId::Draws, names))
}

/// The rows the tab box keeps for sections: a row each, and the lines of the longest, so that it keeps its size as any
/// one opens.
fn section_rows(sections: &[PageSection]) -> u32 {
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

/// The Song mode's list: first the row of the set's own page, its File/Global page, then the songs, each opening its
/// page with tabs.
fn songs_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let samples = maker.tabs(&[SET_FILE], PageColor::SetFile)?;
    let address = item(ModeId::Song, SET_ROW);
    maker.write_page(&[SET_FILE_NAME], address.clone(), Samples::Tabs(samples))?;
    let mut songs =
        listed(maker, (ModeId::Song, SONGS, SONGS_HEADING), (SONG_FILE, PageColor::Songs))?;
    for group in &mut songs.groups {
        group.names.insert(0, SET_ROW.to_string());
    }
    Ok(ModeList { page: Some(address), ..songs })
}
