// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's Band tab: a tree of the band, a node a player by its track, and the drums, which hold a node a
//! drum track, beside the panel of the node under the cursor. A player's panel holds whether it plays, its type, its
//! sound and its Musician's touch.

use llamatron_names::fill;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_FULL_STATE, MSG_WIZARD_LIGHT_STATE, MSG_WIZARD_MEDIUM_STATE, MSG_WIZARD_STRONG_STATE,
};
use llamatron_strings::{labels, legends, messages, named, synths};
use llamatron_wizard::band::{Job, PlayerStyle, State, PLAYER_TYPES, STATES};
use llamatron_wizard::band_choices::BandMember;
use llamatron_wizard::chart::Chart;
use llamatron_wizard::drums::DrumTrack;
use llamatron_wizard::writing::drummer::tracks_needed;

use super::double_field::double_field;
use super::drummer_fields::drummer_fields;
use super::marked_choice::MarkedChoice;
use super::names::{from, job_name, listed, type_name};
use super::state::TreeTab;
use super::touch::PlayerTouch;
use super::tree::{NodeEntry, TreeRows};
use super::SharedState;
use crate::fields::field::{Edit, Field};
use crate::fields::question::Question;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;
use crate::pages::set::instrument::gm_sounds::{gm_sound_text, sound_families};
use crate::widgets::controls::from_above::Above;
use crate::widgets::controls::toggle_mark::toggle_mark;

/// The answer of the Sound picker's first entry, which gives the sound back to the subgenre.
const SUBGENRE_SOUND: usize = 0;

/// What the Band tab shows: the page's state and the chart of the song as chosen.
pub(super) struct BandView<'a> {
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
    let mut nodes = vec![(
        NodeEntry::leaf(labels::MSG_WIZARD_BAND_NODE),
        BandNode::Band,
    )];
    for (place, member) in chart.band.iter().enumerate() {
        nodes.push((NodeEntry::leaf(member.style.track), BandNode::Player(place)));
    }
    let drums = NodeEntry::holder(labels::MSG_WIZARD_DRUMS_NODE);
    nodes.push((drums, BandNode::Drums));
    if !app
        .session
        .open_field_sections
        .is_open(labels::MSG_WIZARD_DRUMS_NODE)
    {
        return nodes;
    }
    for track in tracks_needed(&chart.subgenre.drums) {
        nodes.push((
            NodeEntry::under(track.track_name()),
            BandNode::DrumTrack(track),
        ));
    }
    nodes
}

/// What the band's panel sums up: how many play, and each one's job, the drums keeping time.
fn band_panel(chart: &Chart) -> TabColumn {
    let mut jobs: Vec<String> = chart
        .band
        .iter()
        .map(|member| job_name(member.style.job).to_string())
        .collect();
    jobs.push(labels::MSG_WIZARD_JOB_TIME.to_string());
    let summary = named(
        labels::MSG_WIZARD_BAND_SUMMARY,
        &[
            (fill::COUNT, jobs.len().into()),
            (fill::WHAT, listed(&jobs).as_str().into()),
        ],
    );
    TabColumn::panel(labels::MSG_WIZARD_BAND_HEADING, Vec::new()).with_remarks(vec![summary])
}

fn plays_field(state: &SharedState, player: usize, member: &BandMember) -> Field {
    let chosen = state.borrow().choices().players()[player].is_in;
    let shown = match chosen {
        Some(_) => toggle_mark(member.is_in).to_string(),
        None => from(Above::Subgenre, toggle_mark(member.is_in)),
    };
    let turned = Some(!member.is_in);
    let pressed = state.clone();
    let cleared = state.clone();
    let field = Field::toggle_from(synths::MSG_PLAYS_LABEL, member.is_in, &shown)
        .on_press(move |_| pressed.borrow_mut().set_plays(player, turned))
        .on_clear(move |_| cleared.borrow_mut().set_plays(player, None));
    match chosen {
        Some(_) => field.with_clear(legends::MSG_FROM_SUBGENRE_WHAT),
        None => field,
    }
}

fn choose_type(state: &SharedState, player: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let found = PLAYER_TYPES
        .iter()
        .copied()
        .find(|kind| type_name(*kind) == chosen);
    if found.is_some() {
        state.borrow_mut().set_player_type(player, found);
    }
}

fn type_field(state: &SharedState, player: usize, style: &PlayerStyle) -> Field {
    let chosen = state.borrow().choices().players()[player].player_type;
    let values = PLAYER_TYPES
        .iter()
        .map(|kind| (type_name(*kind).to_string(), type_name(*kind).to_string()))
        .collect();
    let changed = state.clone();
    let cleared = state.clone();
    MarkedChoice {
        label: labels::MSG_WIZARD_TYPE_LABEL,
        above: Above::Subgenre,
        given: type_name(style.player_type).to_string(),
        given_name: type_name(style.player_type).to_string(),
        chosen: chosen.map(|kind| type_name(kind).to_string()),
        values,
    }
    .field()
    .on_change(move |_, edit| choose_type(&changed, player, edit))
    .on_clear(move |_| cleared.borrow_mut().set_player_type(player, None))
}

fn choose_sound(state: &SharedState, player: usize, edit: &Edit) {
    let Edit::Choice(chosen) = edit else { return };
    let Ok(sound) = chosen.parse::<usize>() else {
        return;
    };
    let sound = (sound != SUBGENRE_SOUND).then_some(sound as i64);
    state.borrow_mut().set_sound(player, sound);
}

fn sound_field(state: &SharedState, player: usize, member: &BandMember) -> Field {
    let chosen = state.borrow().choices().players()[player].sound;
    let given = from(Above::Subgenre, &gm_sound_text(member.style.sound));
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
        .on_clear(move |_| cleared.borrow_mut().set_sound(player, None));
    match chosen {
        Some(_) => field.with_clear(legends::MSG_FROM_SUBGENRE_WHAT),
        None => field,
    }
}

/// What a player's panel sums up: its job, and the Energy at which it enters each state it plays.
fn player_summary(style: &PlayerStyle) -> Vec<String> {
    let job = named(
        labels::MSG_WIZARD_JOB_SUMMARY,
        &[(fill::WHAT, job_name(style.job).into())],
    );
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
        &[(fill::WHAT, listed(&entries).as_str().into())],
    );
    vec![job, states]
}

fn state_name(state: State) -> &'static str {
    match state {
        State::Light => MSG_WIZARD_LIGHT_STATE,
        State::Medium => MSG_WIZARD_MEDIUM_STATE,
        State::Strong => MSG_WIZARD_STRONG_STATE,
        State::Full => MSG_WIZARD_FULL_STATE,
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
    let touch = PlayerTouch {
        state,
        player,
        choice: &choice,
        from_type: &from_type,
    };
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
        &[
            (fill::COUNT, tracks.len().into()),
            (fill::WHAT, listed(&tracks).as_str().into()),
        ],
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

pub(super) fn band_tab(app: &App, view: &BandView<'_>) -> Tab {
    let rows = TreeRows {
        state: view.state,
        tab: TreeTab::Band,
        carried: None,
    };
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
