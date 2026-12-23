// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether a made song plays a rhythm: the rhythm's bar looked for in the song's patterns, its strokes and Styles in
//! the clips' Accompaniments, and its lean in the tracks' Timings, in the sections at the rhythm's level.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{AccompanimentStyle, PatternRowWords};
use llamatron_model::objects::clip::{ClipSlot, PATTERNS};
use llamatron_model::objects::generators::accompaniment::{BAR, LOOSE_TIMING, SPREAD, STYLE};
use llamatron_model::objects::generators::constants::generators::{ACCOMPANIMENT, TIMING};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;

use crate::band::{Intensity, RhythmPlayer, StrokeBar, Way};
use crate::chart::{Chart, Section, SectionKind};
use crate::drums::{DrumFeel, DrumTrack, FillStyle, KitPieceKind, DRUM_TRACKS};
use crate::loudness::{state_loudness, struck_harder};
use crate::testing::GivenRhythm;
use crate::touch::{Touch, TouchBar};
use crate::traits::rhythm::{RhythmContent, Strum};
use crate::writing::figure::{drum_rows, StepFigure};
use crate::writing::fills::{fill_bar, PlayedFill};
use crate::writing::guitarist::strokes_on;
use crate::writing::players::way_figure;
use crate::writing::timing::{drum_lean, timing_for};
use crate::writing::{drum_bars_of, fill_in_style, switched_on};

/// The rows of a pattern that say what a step sounds and how.
const STEP_ROWS: [&str; 8] = [
    PatternRowWords::VELOCITY,
    PatternRowWords::DEGREE,
    PatternRowWords::OCTAVE,
    PatternRowWords::ACCIDENTAL,
    PatternRowWords::CHORD,
    PatternRowWords::OMIT,
    PatternRowWords::TIE,
    PatternRowWords::GATE,
];
/// The rows that say which piece of the kit a step strikes.
const PIECE_ROWS: [&str; 3] =
    [PatternRowWords::DEGREE, PatternRowWords::OCTAVE, PatternRowWords::ACCIDENTAL];
/// The tracks of the cymbals that keep time, and of the pieces played beside the kit.
const CYMBAL_TRACKS: [DrumTrack; 2] = [DrumTrack::Hats, DrumTrack::Ride];
const BESIDE_THE_KIT: [DrumTrack; 4] =
    [DrumTrack::Hats, DrumTrack::Clap, DrumTrack::Tambourine, DrumTrack::Cowbell];

/// A made song with the chart it was written from.
pub struct MadeFrom<'s> {
    pub chart: &'s Chart,
    pub set: &'s Setlist,
    pub song: &'s Song,
}

/// A step's values in some rows of a pattern.
fn step_values(pattern: &Pattern, step: usize, rows: &[&str]) -> Vec<Option<Data>> {
    rows.iter().map(|row| value(pattern, row, step).cloned()).collect()
}

/// Whether two generators' settings hold the same.
fn are_same(one: Option<GeneratorSettings>, other: Option<GeneratorSettings>) -> bool {
    let data = |settings: GeneratorSettings| settings.to_data();
    one.map(data) == other.map(data)
}

impl MadeFrom<'_> {
    /// Whether some section of the song is at a rhythm's level.
    pub fn reaches(&self, given: &GivenRhythm) -> bool {
        !self.scenes_at(given).is_empty()
    }

    /// Whether the song plays a rhythm somewhere at its level.
    pub fn plays(&self, given: &GivenRhythm) -> bool {
        let scenes = self.scenes_at(given);
        match given.rhythm.played {
            RhythmContent::Fills(style) => self.fills_as(&scenes, style),
            RhythmContent::Feel(feel) => self.leans_as(feel),
            _ => scenes.iter().any(|scene| self.plays_in(*scene, given)),
        }
    }

    /// Whether a scene plays a rhythm that one scene holds whole, as every rhythm but a drummer's fills and feel is.
    fn plays_in(&self, scene: usize, given: &GivenRhythm) -> bool {
        let playing = given.playing;
        match given.rhythm.played {
            RhythmContent::Drum(_) if given.rhythm.is_rest() => {
                self.rests_on(scene, &CYMBAL_TRACKS)
            }
            RhythmContent::Drum(part) => self.strikes(scene, (part.piece, part.bar)),
            RhythmContent::Percussion([]) => self.strikes_nothing_beside(scene),
            RhythmContent::Percussion(pieces) => {
                pieces.iter().all(|piece| self.strikes(scene, *piece))
            }
            RhythmContent::Strokes(bar) => {
                self.strokes_in(playing, scene) == Some(self.strokes(bar))
            }
            RhythmContent::Strum(strum) => self.strum_in(playing, scene) == Some(strum),
            RhythmContent::Voicing(way) => self.writes(playing, scene, &way),
            RhythmContent::Line(way, style) => {
                self.writes(playing, scene, &way) && self.style_in(playing, scene) == style
            }
            RhythmContent::Silent => self.member_clip(playing, scene).is_none(),
            RhythmContent::Fills(_) | RhythmContent::Feel(_) => false,
        }
    }

    /// A bar of strokes as an Accompaniment holds it on the song's grid.
    fn strokes(&self, bar: StrokeBar) -> Data {
        let strokes = strokes_on(&bar, self.chart.frame.drummer.grid);
        Data::List(strokes.into_iter().map(Data::text).collect())
    }

    /// The strokes of a member's Accompaniment in a scene, where it has some of its own.
    fn strokes_in(&self, playing: RhythmPlayer, scene: usize) -> Option<Data> {
        self.accompaniment(playing, scene)?.own(&BAR)
    }

    /// How a member's Accompaniment strums in a scene.
    fn strum_in(&self, playing: RhythmPlayer, scene: usize) -> Option<Strum> {
        let settings = self.accompaniment(playing, scene)?;
        let (spread, loose_timing) = (settings.get(&SPREAD), settings.get(&LOOSE_TIMING));
        Some(Strum { spread, loose_timing })
    }

    /// The Style of a member's Accompaniment in a scene.
    fn style_in(&self, playing: RhythmPlayer, scene: usize) -> Option<AccompanimentStyle> {
        Some(self.accompaniment(playing, scene)?.get(&STYLE))
    }

    /// The places of the scenes whose sections are at a rhythm's level, the ending's last chord aside; a rhythm of
    /// silence is at the sections its player is out of.
    fn scenes_at(&self, given: &GivenRhythm) -> Vec<usize> {
        let is_silence = matches!(given.rhythm.played, RhythmContent::Silent);
        let is_at = |section: &Section| {
            let level = self.chart.level_of(given.playing, section);
            let is_its_level = is_silence || given.level.is_none() || given.level == level;
            section.part != SectionKind::Ending && level.is_none() == is_silence && is_its_level
        };
        let sections = &self.chart.sections;
        (0..sections.len()).filter(|scene| is_at(&sections[*scene])).collect()
    }

    fn track(&self, name: &str) -> Option<&Track> {
        self.song.tracks().iter().find(|track| track.name() == name)
    }

    fn clip(&self, scene: usize, track: &str) -> Option<&ClipSlot> {
        self.song.scenes().get(scene)?.clip_slot(self.track(track)?.id())
    }

    /// The pattern a track plays in a scene, once its player has come in.
    fn pattern(&self, scene: usize, track: &str) -> Option<&Pattern> {
        self.set.pattern(self.clip(scene, track)?.get(&PATTERNS).last()?)
    }

    /// How much harder than its touches say a player strikes in a scene, by its state.
    fn loudness_of(&self, playing: RhythmPlayer, scene: usize) -> i64 {
        let state = self.chart.level_of(playing, &self.chart.sections[scene]);
        state.map_or(0, state_loudness)
    }

    fn member_track(&self, playing: RhythmPlayer) -> &'static str {
        match playing {
            RhythmPlayer::Member(place) => self.chart.band[place].style.track,
            RhythmPlayer::Drummer => DrumTrack::Kick.track_name(),
        }
    }

    fn member_clip(&self, playing: RhythmPlayer, scene: usize) -> Option<&ClipSlot> {
        self.clip(scene, self.member_track(playing))
    }

    fn accompaniment(&self, playing: RhythmPlayer, scene: usize) -> Option<GeneratorSettings> {
        self.member_clip(playing, scene)?.built_in(ACCOMPANIMENT)
    }

    /// Whether a member's clip in a scene is a way of playing, written over the home chord.
    fn writes(&self, playing: RhythmPlayer, scene: usize, way: &Way) -> bool {
        let RhythmPlayer::Member(place) = playing else {
            return false;
        };
        let octave = self.chart.band[place].style.octave;
        let written = way_figure(way, octave, self.chart.frame.drummer.grid)
            .louder_by(self.loudness_of(playing, scene));
        let written = written.to_pattern(self.member_track(playing), TrackType::Normal);
        let played = self.pattern(scene, self.member_track(playing));
        let data = |pattern: &Pattern| pattern.to_data();
        played.map(data) == written.ok().as_ref().map(data)
    }

    /// The first step of each bar of a pattern.
    fn bar_starts(&self, pattern: &Pattern) -> Vec<usize> {
        let steps = usize::try_from(pattern.step_count()).unwrap_or(0);
        (0..steps).step_by(self.chart.frame.drummer.grid.steps_in_a_bar()).collect()
    }

    /// The bars of a scene, each by its first step, on some drum tracks: those that hold for every track that has a
    /// clip there.
    fn some_bar(
        &self,
        scene: usize,
        tracks: &[DrumTrack],
        holds: impl Fn(&Pattern, usize) -> bool,
    ) -> bool {
        let patterns: Vec<&Pattern> =
            tracks.iter().filter_map(|track| self.pattern(scene, track.track_name())).collect();
        let Some(longest) = patterns.iter().max_by_key(|pattern| pattern.step_count()) else {
            return true;
        };
        let start_in = |pattern: &Pattern, start: usize| {
            start % usize::try_from(pattern.step_count()).unwrap_or(1).max(1)
        };
        self.bar_starts(longest)
            .into_iter()
            .any(|start| patterns.iter().all(|pattern| holds(pattern, start_in(pattern, start))))
    }

    /// Whether some bar of a scene has some drum tracks rest.
    fn rests_on(&self, scene: usize, tracks: &[DrumTrack]) -> bool {
        let steps = self.chart.frame.drummer.grid.steps_in_a_bar();
        self.some_bar(scene, tracks, |pattern, start| {
            (start..start + steps).all(|step| !pattern.has_sound(step))
        })
    }

    /// Whether some bar of a scene strikes no piece beside the state's snare and cymbal.
    fn strikes_nothing_beside(&self, scene: usize) -> bool {
        let steps = self.chart.frame.drummer.grid.steps_in_a_bar();
        let drums = &self.chart.drummer.style;
        let state = self.chart.sections[scene].entries.of(RhythmPlayer::Drummer);
        let state = state.map_or(Intensity::Quiet, |entry| entry.state);
        let bar = drums.bar_in(state);
        let kit = [bar.backbeat, bar.cymbal].map(piece_values);
        self.some_bar(scene, &BESIDE_THE_KIT, |pattern, start| {
            let mut struck = (start..start + steps).filter(|step| pattern.has_sound(*step));
            struck.all(|step| kit.contains(&step_values(pattern, step, &PIECE_ROWS)))
        })
    }

    /// Whether some bar of a scene strikes a piece on a rhythm's steps, each as hard as the rhythm says, and on no
    /// others; a step may have been given to another piece of the same track.
    fn strikes(&self, scene: usize, (piece, bar): (KitPieceKind, TouchBar)) -> bool {
        let placed = self.chart.frame.drummer.grid.placed(bar);
        let name = piece_values(piece);
        let Some(pattern) = self.pattern(scene, piece.track().track_name()) else {
            return false;
        };
        let struck_at = |step: usize| {
            let is_piece = step_values(pattern, step, &PIECE_ROWS) == name;
            let velocity = value(pattern, PatternRowWords::VELOCITY, step).and_then(Data::as_i64);
            velocity.filter(|_| is_piece && pattern.has_sound(step))
        };
        let harder = self.loudness_of(RhythmPlayer::Drummer, scene);
        let is_as_written = |step: usize, touch: &Option<Touch>| {
            let struck = struck_at(step);
            let is_given_away = touch.is_some() && pattern.has_sound(step);
            struck == touch.map(|touch| struck_harder(touch.velocity(), harder))
                || (struck.is_none() && is_given_away)
        };
        self.bar_starts(pattern).into_iter().any(|start| {
            let mut steps = (start..).zip(&placed);
            let is_struck = (start..start + placed.len()).any(|step| struck_at(step).is_some());
            is_struck && steps.all(|(step, touch)| is_as_written(step, touch))
        })
    }

    /// Whether every drum track leans against the beat as a feel says.
    fn leans_as(&self, feel: DrumFeel) -> bool {
        let tracks =
            DRUM_TRACKS.iter().filter_map(|drum| Some((drum, self.track(drum.track_name())?)));
        let mut leans = tracks.map(|(drum, track)| {
            let lean = drum_lean(feel, *drum, self.chart.frame.tempo);
            let timing = lean.and_then(|lean| timing_for(lean).ok());
            are_same(track.built_in(TIMING), timing.and_then(|timing| switched_on(&timing).ok()))
        });
        leans.all(|is_right| is_right)
    }

    /// Whether every scene that ends in a fill ends in one a style of filling plays, and one does.
    fn fills_as(&self, scenes: &[usize], style: FillStyle) -> bool {
        let filled =
            |scene: &usize| Some((*scene, fill_in_style(self.chart, *scene, *scene, style)?));
        let filled: Vec<(usize, PlayedFill)> = scenes.iter().filter_map(filled).collect();
        !filled.is_empty() && filled.into_iter().all(|(scene, fill)| self.ends_filled(scene, fill))
    }

    /// Whether a scene's last bar is a fill.
    fn ends_filled(&self, scene: usize, fill: PlayedFill) -> bool {
        self.last_grooves(scene).iter().all(|(track, groove)| {
            fill_bar(*track, groove, fill)
                .is_none_or(|expected| self.ends_in(scene, *track, &expected))
        })
    }

    /// The last bar of a scene's groove on each drum track the song has, before any fill.
    fn last_grooves(&self, scene: usize) -> Vec<(DrumTrack, StepFigure)> {
        let bars = drum_bars_of(self.chart, scene, self.chart.frame.drummer.grid);
        let tracks = DRUM_TRACKS.iter().filter(|drum| self.track(drum.track_name()).is_some());
        let last = bars.last();
        tracks.filter_map(|track| Some((*track, last?.on_track(*track)))).collect()
    }

    /// Whether a drum track's last bar in a scene is a figure of a bar.
    fn ends_in(&self, scene: usize, track: DrumTrack, expected: &StepFigure) -> bool {
        let Some(played) = self.pattern(scene, track.track_name()) else {
            return expected.is_silent();
        };
        let Ok(expected) = expected.to_pattern(track.track_name(), TrackType::Drum) else {
            return false;
        };
        let steps = self.chart.frame.drummer.grid.steps_in_a_bar();
        let start = self.bar_starts(played).last().copied().unwrap_or(0);
        (0..steps).all(|step| {
            step_values(played, start + step, &STEP_ROWS)
                == step_values(&expected, step, &STEP_ROWS)
        })
    }
}

/// How a pattern names a piece of the kit, in the rows that say which piece a step strikes.
fn piece_values(piece: KitPieceKind) -> Vec<Option<Data>> {
    let rows = drum_rows(piece.piece());
    let value_in =
        |row: &&str| rows.iter().find(|(name, _)| name == row).map(|(_, value)| value.clone());
    PIECE_ROWS.iter().map(value_in).collect()
}
