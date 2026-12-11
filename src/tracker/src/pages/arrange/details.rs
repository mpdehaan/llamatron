// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Lists the chains and the changed settings of Arrange's tracks, scenes and clips, and the space that the lines need.

use std::collections::HashMap;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_engine::shapes::{ShapeParts, StoredLoudness, StoredRampParts};
use llamatron_engine::units::percent_of;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_math::rational::Rational;
use llamatron_model::file::constants::file_format::{SetSectionWords, TrackWords, PLACED_SHAPES};
use llamatron_model::objects::choices::follow_action::FOLLOW_ACTION_NAMES;
use llamatron_model::objects::choices::shape::Shape;
use llamatron_model::objects::choices::step_direction::{StepDirection, STEP_DIRECTION_NAMES};
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_model::objects::scene::{self, Scene};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_model::schema::tables::defaults::DEFAULT_REPEAT;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_strings::shown;
use llamatron_strings::template::shortest_float;
use llamatron_strings::utils::pairs::lookup;

use crate::pages::arrange::arrange_page::shown_name;
use crate::prelude::*;
use crate::screen::drawing::fit;
use crate::screen::text::cell_width;
use crate::screen::themes::{self, Color};
use crate::widgets::grids::arrange_grid::TextKind;

pub const DETAIL_WIDTH: usize = 24;
pub const ADD_CHAIN: &str = "add chain";

/// The item that a line of details opens. `place` is a chain's index among the cell's chains.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub kind: &'static str,
    pub name: String,
    pub place: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct DetailLine {
    pub text: String,
    pub kind: TextKind,
    pub target: Option<Target>,
}

impl DetailLine {
    pub fn color(&self) -> Option<Color> {
        let kind = self.target.as_ref()?.kind;
        if kind == SetSectionWords::CHAINS
            || GENERATOR_REGISTRY.iter().any(|entry| entry.section == kind || entry.name == kind)
        {
            return Some(themes::GENERATORS);
        }
        match kind {
            SetSectionWords::SCALES => Some(themes::SCALES),
            SetSectionWords::GROOVES => Some(themes::GROOVES),
            TrackWords::INSTRUMENT => Some(themes::INSTRUMENTS),
            SetSectionWords::PATTERNS => Some(themes::PATTERNS),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CellPlace {
    Track(String),
    Scene(usize),
    Clip(usize, String),
}

pub struct DetailsLayout {
    pub track_details: Vec<Vec<DetailLine>>,
    pub track_widths: Vec<usize>,
    pub scene_details: Vec<Vec<DetailLine>>,
    pub clip_details: HashMap<(usize, String), Vec<DetailLine>>,
    pub clip_names: HashMap<(usize, String), String>,
    pub scene_extra_lines: Vec<usize>,
    pub header_extra_lines: usize,
    pub cell_widths: HashMap<CellPlace, usize>,
}

fn detail(text: String, kind: TextKind, target: Option<Target>) -> DetailLine {
    let text = if cell_width(&text) > DETAIL_WIDTH {
        fit(&text, DETAIL_WIDTH).trim_end().to_string()
    } else {
        text
    };
    DetailLine { text, kind, target }
}

fn plain(text: String) -> DetailLine {
    detail(text, TextKind::Plain, None)
}

/// A line for each chain named, then the line that adds one.
fn chain_names_lines(names: Vec<String>) -> Vec<DetailLine> {
    let mut lines: Vec<DetailLine> = names
        .into_iter()
        .enumerate()
        .map(|(place, name)| {
            let shown = named(marks::MSG_DETAILS_CHAIN, &[(fill::NAME, name.as_str().into())]);
            detail(
                shown,
                TextKind::Plain,
                Some(Target { kind: SetSectionWords::CHAINS, name, place: Some(place) }),
            )
        })
        .collect();
    lines.push(detail(
        marks::MSG_DETAILS_ADD_CHAIN.to_string(),
        TextKind::Faint,
        Some(Target { kind: ADD_CHAIN, name: String::new(), place: None }),
    ));
    lines
}

/// A percentage as a whole number, as the details show it.
fn whole_percent(percent: Option<Rational>) -> i64 {
    percent.map_or(UNCHANGED_PERCENT, |percent| percent.floor() as i64)
}

/// Whether a loudness ramp sets anything.
fn sets_a_ramp(ramp: &StoredRampParts) -> bool {
    ramp.start.is_some() || ramp.end.is_some() || ramp.over.is_some()
}

fn velocity_lines(velocity: &StoredLoudness) -> Vec<DetailLine> {
    let ramps = sets_a_ramp(&velocity.ramp_in) || sets_a_ramp(&velocity.ramp_out);
    if velocity.level.is_none() && !ramps {
        return Vec::new();
    }
    let line = if ramps { marks::MSG_DETAILS_VELOCITY_RAMPS } else { marks::MSG_DETAILS_VELOCITY };
    let percent = shown::percent(whole_percent(velocity.level));
    vec![plain(named(line, &[(fill::PERCENT, percent.as_str().into())]))]
}

/// A line for each shape that sets a start or an end, each shape with its parts.
fn shape_lines(shapes: &[(&str, ShapeParts)]) -> Vec<DetailLine> {
    let mut lines = Vec::new();
    for (shape, parts) in shapes {
        if parts.start.is_none() && parts.end.is_none() {
            continue;
        }
        let shape_name = Shape::named(shape).map_or(*shape, |known| known.details_name());
        lines.push(plain(named(
            marks::MSG_DETAILS_SHAPE,
            &[
                (fill::SHAPE, shape_name.into()),
                (fill::START, whole_percent(parts.start).into()),
                (fill::END, whole_percent(parts.end).into()),
            ],
        )));
    }
    lines
}

/// A scene's or a track's groove as the details show it.
fn choice_groove_lines(choice: Option<GrooveChoice>) -> Vec<DetailLine> {
    let written = choice.map(|choice| match choice {
        GrooveChoice::Named(name) => Data::text(&name),
        GrooveChoice::Without => Data::Bool(false),
    });
    groove_lines(written.as_ref())
}

fn groove_lines(choice: Option<&Data>) -> Vec<DetailLine> {
    match choice {
        None | Some(Data::Null) => Vec::new(),
        Some(Data::Bool(false)) => vec![plain(marks::MSG_DETAILS_NO_GROOVE.to_string())],
        Some(value) => {
            let name = value.as_str().unwrap_or("").to_string();
            let shown = named(marks::MSG_DETAILS_GROOVE, &[(fill::NAME, name.as_str().into())]);
            vec![detail(
                shown,
                TextKind::Plain,
                Some(Target { kind: SetSectionWords::GROOVES, name, place: None }),
            )]
        }
    }
}

fn scale_lines(song: &Song, name: Option<String>) -> Vec<DetailLine> {
    match name {
        Some(name) if Some(&name) != song.own(&song::SCALE).as_ref() => {
            let shown = named(marks::MSG_DETAILS_SCALE, &[(fill::NAME, name.as_str().into())]);
            vec![detail(
                shown,
                TextKind::Plain,
                Some(Target { kind: SetSectionWords::SCALES, name, place: None }),
            )]
        }
        _ => Vec::new(),
    }
}

pub fn clip_lines(setlist: &Setlist, song: &Song, clip: &ClipSlot) -> Vec<DetailLine> {
    let mut lines = chain_names_lines(clip.get(&clip::CHAINS));
    lines.extend(scale_lines(song, clip.own(&clip::SCALE)));
    if let Some(pattern) = clip.own(&clip::MORPH_TO) {
        lines.push(plain(named(
            marks::MSG_DETAILS_MORPH,
            &[(fill::PATTERN, pattern.as_str().into())],
        )));
    }
    let direction = clip.own(&clip::DIRECTION).filter(|own| *own != StepDirection::Forward);
    if let Some(shown) = direction.and_then(|own| lookup(STEP_DIRECTION_NAMES, &own.word())) {
        lines.push(plain(named(
            marks::MSG_DETAILS_DIRECTION,
            &[(fill::DIRECTION, (*shown).into())],
        )));
    }
    if let Some(track) = clip.own(&clip::GRAB_TRACK) {
        lines.push(plain(named(marks::MSG_DETAILS_GRAB, &[(fill::TRACK, track.as_str().into())])));
    }
    if let Some(action) = clip.own(&clip::FOLLOW_ACTION).map(ClosedSet::word) {
        let default = setlist.default_follow_action();
        if action != default {
            let shown = lookup(FOLLOW_ACTION_NAMES, &action).copied().unwrap_or(action);
            lines.push(plain(named(marks::MSG_DETAILS_ADVANCE, &[(fill::ACTION, shown.into())])));
        }
    }
    lines.extend(velocity_lines(&StoredLoudness::of(clip)));
    let shapes: Vec<(&str, ShapeParts)> =
        PLACED_SHAPES.iter().map(|shape| (*shape, ShapeParts::of(clip, shape))).collect();
    lines.extend(shape_lines(&shapes));
    lines
}

fn tempo_text(tempo: Rational) -> String {
    if tempo.denominator() == 1 {
        tempo.numerator().to_string()
    } else {
        shortest_float(tempo.to_float())
    }
}

fn scene_lines(song: &Song, scene: &Scene) -> Vec<DetailLine> {
    let mut lines = chain_names_lines(scene.get(&scene::CHAINS));
    lines.extend(scale_lines(song, scene.own(&scene::SCALE)));
    let song_tempo = song.get(&song::TEMPO);
    let own = scene.own(&scene::TEMPO);
    let tempo = tempo_text(own.map_or(song_tempo, |percent| percent_of(song_tempo, percent)));
    let ramps = ramps_tempo_in(scene) || ramps_tempo_out(scene);
    if ramps {
        lines.push(plain(named(
            marks::MSG_DETAILS_TEMPO_RAMPS,
            &[(fill::TEMPO, tempo.as_str().into())],
        )));
    } else if own.is_some() {
        lines.push(plain(named(marks::MSG_DETAILS_TEMPO, &[(fill::TEMPO, tempo.as_str().into())])));
    }
    lines.extend(choice_groove_lines(scene.own(&scene::GROOVE)));
    lines.extend(velocity_lines(&StoredLoudness::of(scene)));
    let shapes: Vec<(&str, ShapeParts)> =
        PLACED_SHAPES.iter().map(|shape| (*shape, ShapeParts::of(scene, shape))).collect();
    lines.extend(shape_lines(&shapes));
    lines
}

/// Whether the scene's tempo ramp in has its bars and an end.
fn ramps_tempo_in(scene: &Scene) -> bool {
    scene.own(&scene::TEMPO_IN.over).is_some()
        && (scene.own(&scene::TEMPO_IN.start).is_some()
            || scene.own(&scene::TEMPO_IN.end).is_some())
}

/// Whether the scene's tempo ramp out has its bars and an end.
fn ramps_tempo_out(scene: &Scene) -> bool {
    scene.own(&scene::TEMPO_OUT.over).is_some()
        && (scene.own(&scene::TEMPO_OUT.start).is_some()
            || scene.own(&scene::TEMPO_OUT.end).is_some())
}

pub fn track_lines(track: &Track) -> Vec<DetailLine> {
    let mut lines = chain_names_lines(track.get(&track::CHAINS));
    if let Some(other_track) = track.own_instrument().other_track() {
        let shown =
            named(marks::MSG_DETAILS_INSTRUMENT, &[(fill::NAME, other_track.as_str().into())]);
        lines.push(detail(
            shown,
            TextKind::Plain,
            Some(Target { kind: TrackWords::INSTRUMENT, name: other_track, place: None }),
        ));
    }
    let transpose = track.get(&track::TRANSPOSE);
    if transpose != 0 {
        lines.push(plain(named(marks::MSG_DETAILS_TRANSPOSE, &[(fill::AMOUNT, transpose.into())])));
    }
    lines.extend(choice_groove_lines(track.own(&track::GROOVE)));
    if track.get(&track::MUTE) {
        lines.push(plain(marks::MSG_DETAILS_MUTED.to_string()));
    }
    lines
}

/// Adds a line that says "stock" if there is nothing but the line that adds a chain.
pub fn or_stock(lines: Vec<DetailLine>) -> Vec<DetailLine> {
    if lines.iter().all(|line| line.target.as_ref().is_some_and(|target| target.kind == ADD_CHAIN))
    {
        let mut stocked = vec![detail(marks::MSG_DETAILS_STOCK.to_string(), TextKind::Stock, None)];
        stocked.extend(lines);
        return stocked;
    }
    lines
}

pub fn detailed_clip_text(clip: &ClipSlot) -> String {
    let mut shown = Vec::new();
    if clip.get(&clip::LOOP) {
        shown.push(marks::MSG_LOOP_MARK.to_string());
    }
    if clip.get(&clip::REPEAT) > DEFAULT_REPEAT {
        shown.push(shown::repeat_mark(clip.get(&clip::REPEAT)));
    }
    let name = shown_name(&clip.display_name());
    if shown.is_empty() {
        return name;
    }
    named(
        marks::MSG_CLIP_WITH_MARKS,
        &[
            (fill::NAME, name.as_str().into()),
            (fill::MARKS, shown.join(marks::MSG_DETAILS_MARKS_SEPARATOR).as_str().into()),
        ],
    )
}

pub struct CellPadding {
    pub min_width: usize,
    pub name_padding: usize,
    pub detail_padding: usize,
    pub track_name_padding: usize,
}

pub fn details_layout(app: &App, padding: &CellPadding) -> DetailsLayout {
    let setlist = app.document.setlist();
    let song = app.document.song();
    let names: Vec<String> = song.shown_tracks().iter().map(|(name, _)| name.clone()).collect();
    let in_tracks: Vec<Vec<DetailLine>> =
        song.shown_tracks().iter().map(|(_, track)| or_stock(track_lines(track))).collect();
    let in_scenes: Vec<Vec<DetailLine>> =
        song.scenes().iter().map(|scene| or_stock(scene_lines(song, scene))).collect();
    let longest = |lines: &[DetailLine]| {
        lines.iter().map(|line| cell_width(&line.text) + padding.detail_padding).max().unwrap_or(0)
    };
    let mut cells = HashMap::new();
    for (name, lines) in names.iter().zip(&in_tracks) {
        let width = padding
            .min_width
            .max(cell_width(name).min(DETAIL_WIDTH) + padding.track_name_padding)
            .max(longest(lines));
        cells.insert(CellPlace::Track(name.clone()), width);
    }
    let mut widths: Vec<usize> =
        names.iter().map(|name| cells[&CellPlace::Track(name.clone())]).collect();
    let mut clip_details = HashMap::new();
    let mut clip_names = HashMap::new();
    let mut extra = Vec::new();
    for (index, scene) in song.scenes().iter().enumerate() {
        let mut tallest = in_scenes[index].len();
        for (place, name) in names.iter().enumerate() {
            let Some(clip) = scene.clip_slot(name) else {
                continue;
            };
            let lines = or_stock(clip_lines(setlist, song, clip));
            let shown = detailed_clip_text(clip);
            tallest = tallest.max(lines.len());
            let width = padding
                .min_width
                .max(cell_width(&shown) + padding.name_padding)
                .max(longest(&lines));
            cells.insert(CellPlace::Clip(index, name.clone()), width);
            widths[place] = widths[place].max(width);
            clip_details.insert((index, name.clone()), lines);
            clip_names.insert((index, name.clone()), shown);
        }
        extra.push(tallest);
    }
    let header = in_tracks.iter().map(Vec::len).max().unwrap_or(0);
    DetailsLayout {
        track_details: in_tracks,
        track_widths: widths,
        scene_details: in_scenes,
        clip_details,
        clip_names,
        scene_extra_lines: extra,
        header_extra_lines: header,
        cell_widths: cells,
    }
}
