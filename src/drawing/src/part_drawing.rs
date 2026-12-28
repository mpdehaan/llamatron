// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a part of an instrument or a mixer shows, one way for each kind of part: its pictures, a figure made from its
//! settings, the Mod Matrix's routes, or its output; and those that need no picture made and so are described at once.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{Instrument, PAN, SOUND_ENGINE};
use llamatron_model::pages::artwork::Artwork;
use llamatron_model::pages::matrix_table::named_routes;
use llamatron_model::pages::part_tiles::{MATRIX_PART, OUTPUT_PART};
use llamatron_strings::synths::{MSG_LEFT_SPEAKER_MARK, MSG_RIGHT_SPEAKER_MARK};
use llamatron_synthesis::instrument_spec::RIGHTMOST_PAN;
use llamatron_synthesis::pictures::figure::{BlockShade, Figure, Portrait};
use llamatron_synthesis::pictures::FREQUENCY;
use serde::Serialize;
use ts_rs::TS;

use crate::part_picture::{marks_of, PartPicture, PartPictureMark, PART_PICTURE_SIDE};
use crate::part_picture_request::synth_parts;
use crate::route_flows::RouteFlows;

/// What a part shows: its pictures, each on its tile or in the panel; or, on its tile alone, a figure, the routes or the
/// output.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", content = "drawn")]
pub enum PartDrawing {
    Pictures(PartPictures),
    Figure(PartFigure),
    Flows(RouteFlows),
    Output(OutputPicture),
}

/// The pictures of a part that are made so far, and whether any of all its pictures is in the panel, which is known
/// before they are made, so that the settings beside it never move.
#[derive(Serialize, TS, Clone, Debug, Default, PartialEq, Eq)]
pub struct PartPictures {
    pub has_panel_picture: bool,
    pub made: Vec<PartPicture>,
}

/// A figure made from a part's settings: the artwork of what the part stands for, and the shade of each block, a row
/// after another.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct PartFigure {
    pub portrait: Artwork,
    pub blocks: Vec<Vec<FigureShade>>,
}

/// The shade of a figure's block, a clear one the ground under it.
#[derive(Serialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigureShade {
    Clear,
    Light,
    Middle,
    Dark,
}

/// The output of an instrument or a mixer: the marks under the frequencies it plays, which arrive apart as they change
/// many times a second; and where an instrument is between the speakers.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct OutputPicture {
    pub marks: Vec<PartPictureMark>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub between_speakers: Option<SpeakersPicture>,
}

/// Where an instrument is between the speakers, from the left, with the speakers' marks.
#[derive(Serialize, TS, Clone, Debug, PartialEq, Eq)]
pub struct SpeakersPicture {
    pub pan: u16,
    pub left: &'static str,
    pub right: &'static str,
}

impl PartDrawing {
    /// Its pictures, none for one of another kind.
    pub fn pictures(&self) -> &[PartPicture] {
        match self {
            PartDrawing::Pictures(pictures) => &pictures.made,
            PartDrawing::Figure(_) | PartDrawing::Flows(_) | PartDrawing::Output(_) => &[],
        }
    }
}

impl PartFigure {
    fn new(figure: Figure) -> PartFigure {
        let portrait = match figure.portrait {
            Portrait::TalkingComputer => Artwork::TalkingComputer,
            Portrait::RobotWithAntenna => Artwork::RobotWithAntenna,
            Portrait::WindUpRobot => Artwork::WindUpRobot,
        };
        let shade = |shade: BlockShade| match shade {
            BlockShade::Clear => FigureShade::Clear,
            BlockShade::Light => FigureShade::Light,
            BlockShade::Middle => FigureShade::Middle,
            BlockShade::Dark => FigureShade::Dark,
        };
        let row = |row: Vec<BlockShade>| row.into_iter().map(shade).collect();
        PartFigure { portrait, blocks: figure.blocks.into_iter().map(row).collect() }
    }
}

impl OutputPicture {
    fn new(between_speakers: Option<SpeakersPicture>) -> OutputPicture {
        OutputPicture { marks: marks_of(&FREQUENCY), between_speakers }
    }
}

impl SpeakersPicture {
    fn new(instrument: &Instrument) -> SpeakersPicture {
        let share = instrument.get(&PAN) as f64 / RIGHTMOST_PAN as f64;
        SpeakersPicture {
            pan: (share * f64::from(PART_PICTURE_SIDE)).round() as u16,
            left: MSG_LEFT_SPEAKER_MARK,
            right: MSG_RIGHT_SPEAKER_MARK,
        }
    }
}

/// The drawings of the parts of an instrument or a mixer that need no picture made, each with its part's: a built-in
/// synth's figures, its routes and its output, the output of a mixer and of any other instrument that plays into one,
/// and none for one that does not.
pub fn ready_drawings(scope: ReadScope<'_>, owner: &SoundOwner) -> Vec<(String, PartDrawing)> {
    let (mut drawings, between_speakers) = match owner {
        SoundOwner::Mixer(_) => (Vec::new(), None),
        SoundOwner::Instrument(key) => {
            let played = scope.setlist().instrument(key);
            let is_heard =
                |played: &&Instrument| played.plays_into_a_submixer(scope.global().midi_devices());
            let Some(played) = played.filter(is_heard) else { return Vec::new() };
            let drawings = match played.get(&SOUND_ENGINE) {
                SoundEngine::Synth => synth_drawings(&Sound::of(played)),
                _ => Vec::new(),
            };
            (drawings, Some(SpeakersPicture::new(played)))
        }
    };
    let output = PartDrawing::Output(OutputPicture::new(between_speakers));
    drawings.push((OUTPUT_PART.to_string(), output));
    drawings
}

/// The figures of a built-in synth's parts and its Mod Matrix's routes.
fn synth_drawings(sound: &Sound) -> Vec<(String, PartDrawing)> {
    let figures = synth_parts(sound.synth()).into_iter().filter_map(|(place, part)| {
        Some((place.key(), PartDrawing::Figure(PartFigure::new(part.figure()?))))
    });
    let flows = RouteFlows::new(&named_routes(sound));
    figures.chain([(MATRIX_PART.to_string(), PartDrawing::Flows(flows))]).collect()
}
