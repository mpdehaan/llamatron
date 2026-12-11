// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Band tab: a tree of the band, a node a player by its track, and the drums, which hold a node a
//! drum track, beside the panel of the node under the cursor. A player's panel holds whether it plays, its type, its
//! sound and its Musician's touch.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::band::{Intensity, Job, MemberStyle, MemberType, STATES};
use llamatron_song_writing::band_choices::BandMember;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::member::{PLAYS, SOUND, TYPE};
use llamatron_song_writing::drums::DrumTrack;
use llamatron_song_writing::writing::drummer::tracks_needed;
use llamatron_strings::messages;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_FULL_STATE, MSG_WIZARD_LIGHT_STATE, MSG_WIZARD_MEDIUM_STATE, MSG_WIZARD_STRONG_STATE,
};

use super::double_field::double_field;
use super::drummer_fields::drummer_fields;
use super::names::{from, job_name, listed};
use super::state::TreeTab;
use super::touch::MemberTouch;
use super::tree::{NodeEntry, TreeRows};
use super::SharedState;
use crate::fields::field::{Clearing, Edit, Field};
use crate::fields::marked_choice::MarkedChoice;
use crate::fields::question::Question;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::pages::set::instrument::gm_sounds::{gm_sound_text, sound_families};
use crate::prelude::*;
use crate::widgets::controls::toggle_mark::toggle_mark;

/// The answer of the Sound picker's first entry, which gives the sound back to the subgenre.
const SUBGENRE_SOUND: usize = 0;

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
        chart.band.iter().map(|member| job_name(member.style.job).to_string()).collect();
    jobs.push(labels::MSG_WIZARD_JOB_TIME.to_string());
    let summary = named(
        labels::MSG_WIZARD_BAND_SUMMARY,
        &[(fill::COUNT, jobs.len().into()), (fill::WHAT, listed(&jobs).as_str().into())],
    );
    TabColumn::panel(labels::MSG_WIZARD_BAND_HEADING, Vec::new()).with_remarks(vec![summary])
}

fn plays_field(state: &SharedState, player: usize, member: &BandMember) -> Field {
    let chosen = state.borrow().choices().players()[player].own(&PLAYS);
    let shown = match chosen {
        Some(_) => toggle_mark(member.is_in).to_string(),
        None => from(InheritedFrom::Subgenre, toggle_mark(member.is_in)),
    };
    let turned = Some(!member.is_in);
    let pressed = state.clone();
    let cleared = state.clone();
    let field = Field::toggle_from(PLAYS.label(), member.is_in, &shown)
        .on_press(move |_| {
            pressed.borrow_mut().change_player(player, |own| own.set(&PLAYS, turned));
        })
        .on_clear(move |_| cleared.borrow_mut().change_player(player, |own| own.set(&PLAYS, None)));
    match chosen {
        Some(_) => field.with_clear(Clearing::Reset),
        None => field,
    }
}

fn type_field(state: &SharedState, player: usize, style: &MemberStyle) -> Field {
    let chosen = state.borrow().choices().players()[player].own(&TYPE);
    let changed = state.clone();
    MarkedChoice::of_set(
        &TYPE,
        InheritedFrom::Subgenre,
        (style.player_type, chosen),
        MemberType::ALL,
    )
    .writing(move |kind| changed.borrow_mut().change_player(player, |own| own.set(&TYPE, kind)))
}

fn choose_sound(state: &SharedState, player: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let Ok(sound) = chosen.parse::<usize>() else {
        return;
    };
    let sound = (sound != SUBGENRE_SOUND).then_some(sound as i64);
    state.borrow_mut().change_player(player, |own| own.set(&SOUND, sound));
}

fn sound_field(state: &SharedState, player: usize, member: &BandMember) -> Field {
    let chosen = state.borrow().choices().players()[player].own(&SOUND);
    let given = from(InheritedFrom::Subgenre, &gm_sound_text(member.style.sound));
    let shown = match chosen {
        Some(sound) => gm_sound_text(sound),
        None => given.clone(),
    };
    let current = chosen.map_or(SUBGENRE_SOUND, |sound| sound as usize);
    let changed = state.clone();
    let cleared = state.clone();
    let field = Field::picker(labels::MSG_WIZARD_SOUND_LABEL, &shown)
        .with_question(move |_| Question::Sound {
            title: messages::MSG_GM_SOUND_TITLE.to_string(),
            top: vec![(given.clone(), SUBGENRE_SOUND)],
            groups: sound_families(),
            current,
        })
        .on_change(move |_, edit| choose_sound(&changed, player, edit))
        .on_clear(move |_| cleared.borrow_mut().change_player(player, |own| own.set(&SOUND, None)));
    match chosen {
        Some(_) => field.with_clear(Clearing::Reset),
        None => field,
    }
}

/// What a player's panel sums up: its job, and the Energy at which it enters each state it plays.
fn player_summary(style: &MemberStyle) -> Vec<String> {
    let job = named(labels::MSG_WIZARD_JOB_SUMMARY, &[(fill::WHAT, job_name(style.job).into())]);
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
    let states =
        named(labels::MSG_WIZARD_STATES_SUMMARY, &[(fill::WHAT, listed(&entries).as_str().into())]);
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

fn player_panel(state: &SharedState, chart: &Chart, player: usize) -> Option<TabColumn> {
    let member = chart.band.get(player)?;
    let choice = state.borrow().choices().players()[player].clone();
    let mut fields = vec![
        plays_field(state, player, member),
        type_field(state, player, member.style),
        sound_field(state, player, member),
    ];
    let from_type = member.player_type.touch();
    let touch = MemberTouch { state, player, choice: &choice, from_type: &from_type };
    fields.extend(touch.fields());
    if member.style.job == Job::Lead {
        fields.extend(double_field(state, chart, player));
    }
    let heading = member.style.track.to_uppercase();
    Some(TabColumn::panel(&heading, fields).with_remarks(player_summary(member.style)))
}

/// What the drums' panel sums up: the tracks the kit is split into.
fn drums_panel(state: &SharedState, chart: &Chart) -> TabColumn {
    let tracks: Vec<String> = tracks_needed(&chart.subgenre.drums)
        .iter()
        .map(|track| track.track_name().to_string())
        .collect();
    let summary = named(
        labels::MSG_WIZARD_DRUMS_SUMMARY,
        &[(fill::COUNT, tracks.len().into()), (fill::WHAT, listed(&tracks).as_str().into())],
    );
    let heading = labels::MSG_WIZARD_DRUMS_NODE.to_uppercase();
    TabColumn::panel(&heading, drummer_fields(state, chart)).with_remarks(vec![summary])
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
        Some(BandNode::Player(player)) => player_panel(view.state, view.chart, *player),
        Some(BandNode::Drums) => Some(drums_panel(view.state, view.chart)),
        Some(BandNode::DrumTrack(track)) => Some(drum_track_panel(*track)),
        Some(BandNode::Band) | None => Some(band_panel(view.chart)),
    };
    rows.tab(labels::MSG_WIZARD_BAND_TAB, entries, panel)
}
