// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Band tab: a tree of the band, a node a player by its track, and the drums, which hold a node a
//! drum track, beside the panel of the node under the cursor. A player's panel holds whether it plays, its type, its
//! sound and its Musician's touch, and the drums' panel the drummer's choices, each drawn from its object's layout.

use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::band::{Intensity, MemberStyle, STATES};
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::drums::DrumTrack;
use llamatron_song_writing::writing::drummer::tracks_needed;
use llamatron_strings::messages;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_FULL_STATE, MSG_WIZARD_LIGHT_STATE, MSG_WIZARD_MEDIUM_STATE, MSG_WIZARD_STRONG_STATE,
};

use super::state::TreeTab;
use super::tree::{NodeEntry, TreeRows};
use super::wizard_ref::{WizardPlace, WizardRef};
use super::SharedState;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

/// What the Band tab shows: the page's state and the chart of the song as chosen.
pub(super) struct BandTabInputs<'a> {
    pub(super) state: &'a SharedState,
    pub(super) chart: &'a Chart,
}

/// A node of the tree, as the panel beside it is chosen by.
enum BandNode {
    Band,
    Player(usize),
    Drums,
    DrumTrack(DrumTrack),
}

/// The tree's nodes, in order, with what each is.
fn band_nodes(app: &App, chart: &Chart) -> Vec<(NodeEntry, BandNode)> {
    let mut nodes = vec![(NodeEntry::leaf(labels::MSG_WIZARD_BAND_NODE), BandNode::Band)];
    for (place, member) in chart.band.iter().enumerate() {
        nodes.push((NodeEntry::leaf(member.style.track), BandNode::Player(place)));
    }
    let drums = NodeEntry::holder(labels::MSG_WIZARD_DRUMS_NODE);
    nodes.push((drums, BandNode::Drums));
    if !app.session.open_field_sections.is_open(labels::MSG_WIZARD_DRUMS_NODE) {
        return nodes;
    }
    for track in tracks_needed(&chart.subgenre.drums) {
        nodes.push((NodeEntry::under(track.track_name()), BandNode::DrumTrack(track)));
    }
    nodes
}

/// What the band's panel sums up: how many play, and each one's job, the drums keeping time.
fn band_panel(chart: &Chart) -> TabColumn {
    let mut jobs: Vec<String> =
        chart.band.iter().map(|member| member.style.job.word().to_string()).collect();
    jobs.push(labels::MSG_WIZARD_JOB_TIME.to_string());
    let summary = named(
        labels::MSG_WIZARD_BAND_SUMMARY,
        &[
            (fill::COUNT, jobs.len().into()),
            (fill::WHAT, jobs.join(messages::MSG_LIST_JOIN).as_str().into()),
        ],
    );
    TabColumn::panel(labels::MSG_WIZARD_BAND_HEADING, Vec::new()).with_remarks(vec![summary])
}

/// What a player's panel sums up: its job, and the Energy at which it enters each state it plays.
fn player_summary(style: &MemberStyle) -> Vec<String> {
    let job = named(labels::MSG_WIZARD_JOB_SUMMARY, &[(fill::WHAT, style.job.word().into())]);
    let mut entries = Vec::new();
    for state in STATES {
        if style.way_in(state).is_none() {
            continue;
        }
        entries.push(named(
            labels::MSG_WIZARD_STATE_ENTRY,
            &[
                (fill::STATE, state_name(state).into()),
                (fill::NUMBER, style.enters[state.index()].into()),
            ],
        ));
    }
    let states = named(
        labels::MSG_WIZARD_STATES_SUMMARY,
        &[(fill::WHAT, entries.join(messages::MSG_LIST_JOIN).as_str().into())],
    );
    vec![job, states]
}

fn state_name(state: Intensity) -> &'static str {
    match state {
        Intensity::Light => MSG_WIZARD_LIGHT_STATE,
        Intensity::Medium => MSG_WIZARD_MEDIUM_STATE,
        Intensity::Strong => MSG_WIZARD_STRONG_STATE,
        Intensity::Full => MSG_WIZARD_FULL_STATE,
    }
}

fn player_panel(app: &App, view: &BandTabInputs<'_>, player: usize) -> Option<TabColumn> {
    let member = view.chart.band.get(player)?;
    let place = WizardRef::at(view.state, WizardPlace::Player(player));
    let fields = place.fields(app, labels::MSG_WIZARD_BAND_TAB);
    let heading = member.style.track.to_uppercase();
    Some(TabColumn::panel(&heading, fields).with_remarks(player_summary(member.style)))
}

/// What the drums' panel sums up: the tracks the kit is split into.
fn drums_panel(app: &App, view: &BandTabInputs<'_>) -> TabColumn {
    let tracks: Vec<String> = tracks_needed(&view.chart.subgenre.drums)
        .iter()
        .map(|track| track.track_name().to_string())
        .collect();
    let summary = named(
        labels::MSG_WIZARD_DRUMS_SUMMARY,
        &[
            (fill::COUNT, tracks.len().into()),
            (fill::WHAT, tracks.join(messages::MSG_LIST_JOIN).as_str().into()),
        ],
    );
    let heading = labels::MSG_WIZARD_DRUMS_NODE.to_uppercase();
    let drummer = WizardRef::at(view.state, WizardPlace::Drummer);
    let fields = drummer.fields(app, labels::MSG_WIZARD_BAND_TAB);
    TabColumn::panel(&heading, fields).with_remarks(vec![summary])
}

/// What a drum track's panel says: whether it holds the kit's sound or plays through the track that does.
fn drum_track_panel(track: DrumTrack) -> TabColumn {
    let summary = match track {
        DrumTrack::Kick => labels::MSG_WIZARD_KIT_TRACK_SUMMARY.to_string(),
        _ => named(
            labels::MSG_WIZARD_THROUGH_KIT_SUMMARY,
            &[(fill::TRACK, DrumTrack::Kick.track_name().into())],
        ),
    };
    let heading = track.track_name().to_uppercase();
    TabColumn::panel(&heading, Vec::new()).with_remarks(vec![summary])
}

pub(super) fn band_tab(app: &App, view: &BandTabInputs<'_>) -> FieldTab {
    let rows = TreeRows { state: view.state, tab: TreeTab::Band, carried: None };
    let (entries, nodes): (Vec<NodeEntry>, Vec<BandNode>) =
        band_nodes(app, view.chart).into_iter().unzip();
    let chosen = rows.chosen(entries.len());
    let panel = match nodes.get(chosen) {
        Some(BandNode::Player(player)) => player_panel(app, view, *player),
        Some(BandNode::Drums) => Some(drums_panel(app, view)),
        Some(BandNode::DrumTrack(track)) => Some(drum_track_panel(*track)),
        Some(BandNode::Band) | None => Some(band_panel(view.chart)),
    };
    rows.tab(labels::MSG_WIZARD_BAND_TAB, entries, panel)
}
