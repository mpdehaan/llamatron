// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's lists, from the tracker's own list pages, and the page each row opens: a pattern's in its two views,
//! the song's, the scale's, each groove's, each mixer's, each draw section's, and the set's own.

use llamatron_ux::description::details::PageColor;
use llamatron_ux::description::sidebar::SidebarMode;
use llamatron_ux::sample_pages::page_sample::PageView;
use llamatron_ux::sample_pages::sidebar_sample::{ModeList, RowGroup, SidebarSample};
use llamatron_ux::window::page_address::PageAddress;
use llamatron_ux::window::targets::TargetId;

use crate::constants::{
    BLANK, BLANK_TEXT, CURSOR, DOWN, DRAWS, DRAWS_MODE, DRAW_END, DRAW_FILE, DRAW_MARKS,
    DRAW_NAME_CELLS, ENTER, FILTER_TARGET, FIRST_MODE_TARGET, GENERATORS, GENERATORS_HEADING,
    GENERATORS_MODE, GROOVES, GROOVES_HEADING, GROOVES_MODE, GROOVE_FILE, MIXERS, MIXERS_MODE,
    MIXER_FILE, MODES, NEW_GROUP, NEW_ROW, PAGEDOWN, PATTERNS, PATTERNS_HEADING, PATTERNS_MODE,
    PATTERN_FILE, PIANO_ROLL, SCALES, SCALES_HEADING, SCALES_MODE, SCALE_FILE, SET_FILE,
    SET_FILE_NAME, SET_MODE, SET_ROW, SONGS, SONGS_HEADING, SONG_FILE, SONG_MODE, STEPS, TAB,
    USE_MARK,
};
use crate::maker::{SampleMaker, Samples};
use crate::screen_pages::{body_lines, drawn_page, list_names};

/// The sidebar's sample, every row's page written on the way.
pub fn sidebar_sample(maker: &mut SampleMaker) -> Result<SidebarSample, String> {
    let lists = vec![
        set_list(maker)?,
        listed(maker, (SONG_MODE, SONGS, SONGS_HEADING), (SONG_FILE, PageColor::Songs))?,
        scales_list(maker)?,
        patterns_list(maker)?,
        drawn_list(
            maker,
            (GROOVES_MODE, GROOVES, GROOVES_HEADING),
            (GROOVE_FILE, PageColor::Grooves),
        )?,
        mixers_list(maker)?,
        one_group(
            GENERATORS_MODE,
            list_names(&maker.screen(&[GENERATORS]), Some(GENERATORS_HEADING), NEW_ROW),
        ),
        draws_list(maker)?,
    ];
    let modes =
        MODES.iter().zip(FIRST_MODE_TARGET..).map(|((letter, title), target)| SidebarMode {
            target: TargetId(target),
            letter: (*letter).to_string(),
            title: (*title).to_string(),
            is_chosen: *title == PATTERNS_MODE,
        });
    Ok(SidebarSample { modes: modes.collect(), filter: TargetId(FILTER_TARGET), lists })
}

fn one_group(mode: &str, names: Vec<String>) -> ModeList {
    ModeList { mode: mode.to_string(), groups: vec![RowGroup { group: None, names }] }
}

fn item(mode: &str, name: &str) -> PageAddress {
    PageAddress::Item { mode: mode.to_string(), name: name.to_string() }
}

/// The keys that reach the page of a list page's row: the page's key, Down to the row, ENTER.
fn row_keys(page: &str, row: usize) -> Vec<&str> {
    [vec![page], vec![DOWN; row], vec![ENTER]].concat()
}

/// A list page's rows, each opening a page with tabs.
fn listed(
    maker: &mut SampleMaker,
    (mode, page, heading): (&str, &str, &str),
    (file, color): (&str, PageColor),
) -> Result<ModeList, String> {
    let names = list_names(&maker.screen(&[page]), Some(heading), NEW_ROW);
    for (row, name) in names.iter().enumerate() {
        let samples = maker.tabs(&row_keys(page, row), color);
        maker.write_page(&[file, name], item(mode, name), Samples::Tabs(samples))?;
    }
    Ok(one_group(mode, names))
}

/// A list page's rows, each opening a page the terminal draws.
fn drawn_list(
    maker: &mut SampleMaker,
    (mode, page, heading): (&str, &str, &str),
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
        maker.write_page(
            &[SCALE_FILE, name],
            item(SCALES_MODE, name),
            Samples::Tabs(vec![sample]),
        )?;
    }
    Ok(one_group(SCALES_MODE, names))
}

/// Every pattern group's patterns, each pattern's page in its two views: the piano roll it opens on, the steps on
/// Tab.
fn patterns_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let first = maker.tabs(&[PATTERNS], PageColor::Patterns);
    let groups =
        first.first().map(|page| page.tabs.iter().map(|tab| tab.title.clone()).collect::<Vec<_>>());
    let mut found = Vec::new();
    for (at, group) in
        groups.unwrap_or_default().into_iter().filter(|title| title != NEW_GROUP).enumerate()
    {
        let to_group = [vec![PATTERNS], vec![PAGEDOWN; at]].concat();
        let names = list_names(&maker.screen(&to_group), Some(PATTERNS_HEADING), NEW_ROW);
        for (row, name) in names.iter().enumerate() {
            let to_pattern = [to_group.clone(), vec![DOWN; row], vec![ENTER]].concat();
            let roll = drawn_page(&maker.screen(&to_pattern), PageColor::Patterns);
            let steps = drawn_page(
                &maker.screen(&[to_pattern.as_slice(), &[TAB]].concat()),
                PageColor::Patterns,
            );
            let views = vec![
                PageView { name: PIANO_ROLL.to_string(), page: roll },
                PageView { name: STEPS.to_string(), page: steps },
            ];
            maker.write_page(
                &[PATTERN_FILE, name],
                item(PATTERNS_MODE, name),
                Samples::Views(views),
            )?;
        }
        found.push(RowGroup { group: Some(group), names });
    }
    Ok(ModeList { mode: PATTERNS_MODE.to_string(), groups: found })
}

/// The mixers, each its tab of the Mixers page, which opens on that tab.
fn mixers_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let tabs = maker.tabs(&[MIXERS], PageColor::Mixers);
    let names: Vec<String> =
        tabs.iter().filter_map(|tab| tab.chosen_tab().map(|chosen| chosen.title.clone())).collect();
    for (at, name) in names.iter().enumerate() {
        let mut turned = tabs.clone();
        turned.rotate_left(at);
        maker.write_page(&[MIXER_FILE, name], item(MIXERS_MODE, name), Samples::Tabs(turned))?;
    }
    Ok(one_group(MIXERS_MODE, names))
}

/// The draw sections, each its page drawn open.
fn draws_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let lines = maker.screen(&[DRAWS]);
    let names: Vec<String> =
        body_lines(&lines).iter().filter_map(|line| draw_section(line)).collect();
    for (row, name) in names.iter().enumerate() {
        let sample = drawn_page(&maker.screen(&row_keys(DRAWS, row)), PageColor::Draws);
        maker.write_page(
            &[DRAW_FILE, name],
            item(DRAWS_MODE, name),
            Samples::Tabs(vec![sample]),
        )?;
    }
    Ok(one_group(DRAWS_MODE, names))
}

/// A draw section's name, where a line is its row: its open or closed mark, then its name of two letters ending in D.
fn draw_section(line: &str) -> Option<String> {
    let text = line.replace(CURSOR, BLANK_TEXT);
    let (mark, name) = text.trim().split_once(BLANK)?;
    let is_mark = mark.chars().count() == 1 && mark.starts_with(DRAW_MARKS);
    let is_name = name.chars().count() == DRAW_NAME_CELLS && name.ends_with(DRAW_END);
    (is_mark && is_name).then(|| name.to_string())
}

/// The set's own page, its one row.
fn set_list(maker: &mut SampleMaker) -> Result<ModeList, String> {
    let samples = maker.tabs(&[SET_FILE], PageColor::SetFile);
    maker.write_page(&[SET_FILE_NAME], item(SET_MODE, SET_ROW), Samples::Tabs(samples))?;
    Ok(one_group(SET_MODE, vec![SET_ROW.to_string()]))
}
