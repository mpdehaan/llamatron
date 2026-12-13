// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages Arrange opens, from the tracker's own: every track's, both its sides; every scene's; and every clip's, led
//! by a tab of its patterns.

use llamatron_ux::description::arrange::ArrangeDescription;
use llamatron_ux::description::details::{DetailsDescription, PageColor, TabId, TabLabel};
use llamatron_ux::description::list::{GlassRow, ListCell, ListDescription, ListHeading};
use llamatron_ux::keys::constants::{DOWN, ENTER, RIGHT, TAB, UP};
use llamatron_ux::window::page_address::PageAddress;
use llamatron_ux::window::targets::TargetId;

use crate::columns::cells;
use crate::constants::{
    ARRANGE, BLANK_TEXT, BODY_LINE, BOX_TOP, CAPTION_LINE, CLIP_BOX_ROWS, CLIP_FILE,
    CLIP_PATTERNS_TAB, CURSOR, NEW_ROW, PATTERNS_TITLE, SCENE_FILE, TO_INSTRUMENT, TRACK_FILE,
};
use crate::maker::{same_box, SampleMaker, Samples};

/// Write every track's, scene's and clip's page of Arrange.
pub fn write_arrange_pages(
    maker: &mut SampleMaker,
    arrange: &ArrangeDescription,
) -> Result<(), String> {
    let tracks = tracks_by_place(arrange);
    for (track, rights) in &tracks {
        let mut keys = vec![ARRANGE, UP];
        keys.extend(vec![RIGHT; *rights]);
        keys.push(ENTER);
        let mut samples = maker.tabs(&keys, PageColor::Arrange)?;
        keys.extend(TO_INSTRUMENT);
        samples.extend(maker.tabs(&keys, PageColor::Instruments)?);
        let address = PageAddress::Track { track: track.clone() };
        maker.write_page(&[TRACK_FILE, track], address, Samples::Tabs(same_box(samples)))?;
    }
    for (row, scene) in arrange.scenes.iter().enumerate() {
        let scene_name = &scene.header.name;
        let mut keys = vec![ARRANGE];
        keys.extend(vec![DOWN; row]);
        let address = PageAddress::Scene { scene: scene_name.clone() };
        let samples = maker.tabs(&[keys.as_slice(), &[ENTER]].concat(), PageColor::Arrange)?;
        maker.write_page(&[SCENE_FILE, scene_name], address, Samples::Tabs(samples))?;
        for ((track, rights), cell) in tracks.iter().zip(&scene.cells) {
            if cell.clip.is_some() {
                let clip_keys = [keys.as_slice(), &vec![RIGHT; *rights], &[ENTER]].concat();
                write_clip_page(maker, &clip_keys, (track, scene_name))?;
            }
        }
    }
    Ok(())
}

/// Each track's name with the presses of Right that reach it from the corner: past the tracks before it and the
/// column that adds a track after each group before its own.
fn tracks_by_place(arrange: &ArrangeDescription) -> Vec<(String, usize)> {
    let mut rights = 0;
    let mut tracks = Vec::new();
    for group in &arrange.track_groups {
        for track in &group.tracks {
            rights += 1;
            tracks.push((track.name.clone(), rights));
        }
        rights += 1;
    }
    tracks
}

/// Write a clip's page: its tabs, led by a tab of its patterns, where the keys reach that clip's page.
fn write_clip_page(
    maker: &mut SampleMaker,
    keys: &[&str],
    (track, scene): (&str, &str),
) -> Result<(), String> {
    let lines = maker.screen(keys);
    let shows_the_clip =
        lines.get(CAPTION_LINE).is_some_and(|line| line.contains(&format!("({scene}, {track})")));
    if !shows_the_clip {
        return Err(format!("{keys:?}"));
    }
    let tabs = maker.tabs(&[keys, &[TAB]].concat(), PageColor::Arrange)?;
    let samples = with_patterns_tab(tabs, &clip_patterns(&lines));
    let address = PageAddress::Clip { track: track.to_string(), scene: scene.to_string() };
    maker.write_page(&[CLIP_FILE, scene, track], address, Samples::Tabs(same_box(samples)))
}

/// The names in a clip's list of patterns, above its tabs, the row that adds one last.
fn clip_patterns(lines: &[String]) -> Vec<String> {
    let above_tabs = lines.iter().skip(BODY_LINE).take_while(|line| !line.starts_with(BOX_TOP));
    let names = above_tabs.map(|line| {
        let unmarked = line.replace(CURSOR, BLANK_TEXT);
        unmarked.replacen(PATTERNS_TITLE, "", 1).trim().to_string()
    });
    names.filter(|name| !name.is_empty()).collect()
}

/// A clip's tabs led by its Patterns tab, which holds its list of patterns in a box of four rows, beside Settings.
fn with_patterns_tab(
    mut tabs: Vec<DetailsDescription>,
    names: &[String],
) -> Vec<DetailsDescription> {
    let patterns_tab = TabLabel {
        target: TargetId(CLIP_PATTERNS_TAB),
        id: TabId::Patterns,
        title: PATTERNS_TITLE.to_string(),
        is_chosen: false,
        is_group_start: true,
        is_on: None,
    };
    for tab in &mut tabs {
        if let Some(first) = tab.tabs.first_mut() {
            first.is_group_start = false;
        }
        tab.tabs.insert(0, patterns_tab.clone());
    }
    let Some(mut first) = tabs.first().cloned() else {
        return tabs;
    };
    for label in &mut first.tabs {
        label.is_chosen = label.target == TargetId(CLIP_PATTERNS_TAB);
    }
    let rows: Vec<GlassRow> = names
        .iter()
        .zip(CLIP_PATTERNS_TAB + 1..)
        .map(|(name, target)| GlassRow {
            target: TargetId(target),
            cells: vec![ListCell { text: name.clone() }],
            light: None,
            is_new_item: name == NEW_ROW,
        })
        .collect();
    let widest = names
        .iter()
        .map(|name| name.chars().count())
        .chain([PATTERNS_TITLE.len()])
        .max()
        .unwrap_or_default();
    first.cursor = rows.first().map(|row| row.target);
    first.list = Some(ListDescription {
        headings: vec![ListHeading { title: PATTERNS_TITLE.to_string(), cells: cells(widest) }],
        rows,
        shown_rows: Some(CLIP_BOX_ROWS),
        cursor: None,
        chosen: None,
    });
    first.grid = None;
    first.groups.clear();
    [vec![first], tabs].concat()
}
