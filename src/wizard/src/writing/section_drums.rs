// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the drums shape a section bar by bar (WIZ-26.24, WIZ-26.25, from the drumming lessons, Summach 2011 and Geary
//! 2024), the state's bar changed where the section asks: a pre-chorus builds, the riding hand on the floor tom and the
//! kick on every beat, after the drums are out for its first half in a song whose pre-choruses drop; a bridge plays
//! half-time, the kick on the first beat and the backbeat on the third alone, the riding hand on the floor tom; an
//! intro of four bars or more adds a piece every two bars, the riding cymbal, then the kick, then the rest; and every
//! other section lifts the end of each four-bar phrase but its last, the closed hat opening on the phrase's last eighth.

use crate::chart::{Part, PreChorusDrums, Section};
use crate::drums::{Drum, DrumBar, DrumTrack};
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::{Beats, Touch};
use crate::writing::figure::{Figure, Sound, Stroke};

/// The bars of a phrase, at whose end a section lifts.
const PHRASE_BARS: usize = 4;
/// The bars each layer of an intro lasts, and the fewest bars of an intro that adds its pieces in layers.
const LAYER_BARS: usize = 2;
const LAYERED_INTRO_BARS: usize = 4;
/// The intro's layers, counted from 0: the kick joins the riding cymbal at the second, every piece at the third.
const KICK_LAYER: usize = 1;
const EVERY_PIECE_LAYER: usize = 2;
/// The eighths of a beat, where a building kick strikes, and the eighth of beat 3, where a half-time backbeat falls.
const EIGHTHS_IN_A_BEAT: usize = 2;
const BEAT_THREE: usize = 4;
/// The last eighth of a bar, where a lift opens the hat.
const LAST_EIGHTH: usize = EIGHTHS_IN_A_BAR - 1;
const SILENT: Beats = [None; EIGHTHS_IN_A_BAR];

/// How the drums shape a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DrumShape {
    Plain,
    Build,
    DropThenBuild,
    HalfTime,
    LayeredIntro,
}

impl DrumShape {
    /// The shape of a section's drums, by its part and, for a pre-chorus, how the song's pre-choruses start.
    pub(crate) fn of(section: &Section, pre_chorus: PreChorusDrums) -> DrumShape {
        match section.part {
            Part::PreChorus if pre_chorus == PreChorusDrums::DropThenBuild => {
                DrumShape::DropThenBuild
            }
            Part::PreChorus => DrumShape::Build,
            Part::Bridge => DrumShape::HalfTime,
            Part::Intro if section.bars() >= LAYERED_INTRO_BARS => DrumShape::LayeredIntro,
            _ => DrumShape::Plain,
        }
    }

    /// Whether the section opens with the drums out, and so on no crash.
    pub(crate) fn opens_silent(self) -> bool {
        self == DrumShape::DropThenBuild
    }

    /// Each bar of a section of this shape, made from the state's bar.
    pub(crate) fn bars_of(self, bar: &DrumBar, bars: usize) -> Vec<SectionBar> {
        let plain = SectionBar::of(bar);
        (0..bars)
            .map(|index| self.bar_at(&plain, index, bars))
            .collect()
    }

    /// One bar of the section, by its place.
    fn bar_at(self, plain: &SectionBar, index: usize, bars: usize) -> SectionBar {
        match self {
            DrumShape::Build => plain.building(),
            DrumShape::DropThenBuild if index < bars / 2 => SectionBar::silent(plain),
            DrumShape::DropThenBuild => plain.building(),
            DrumShape::HalfTime => plain.half_time(),
            DrumShape::LayeredIntro => plain.layered(index / LAYER_BARS),
            DrumShape::Plain if ends_a_phrase(index, bars) => plain.lifted(),
            DrumShape::Plain => plain.clone(),
        }
    }
}

/// Whether a bar ends a phrase of four, the section's last bar aside, which its fill or the next section ends.
fn ends_a_phrase(index: usize, bars: usize) -> bool {
    let count = index + 1;
    count.is_multiple_of(PHRASE_BARS) && count < bars
}

/// One bar as a section plays it: the kick's eighths, the backbeat's and the riding cymbal's, each on its piece, and
/// any other pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SectionBar {
    kick: Beats,
    backbeat: (Drum, Beats),
    cymbal: (Drum, Beats),
    others: Vec<(Drum, Beats)>,
}

impl SectionBar {
    pub(crate) fn of(bar: &DrumBar) -> SectionBar {
        SectionBar {
            kick: bar.kick,
            backbeat: (bar.backbeat, bar.backbeat_beats),
            cymbal: (bar.cymbal, bar.cymbal_beats),
            others: bar.others.to_vec(),
        }
    }

    /// A bar of the same pieces struck nowhere.
    fn silent(like: &SectionBar) -> SectionBar {
        SectionBar {
            kick: SILENT,
            backbeat: (like.backbeat.0, SILENT),
            cymbal: (like.cymbal.0, SILENT),
            others: Vec::new(),
        }
    }

    /// Every piece the bar strikes, each with its eighths.
    fn pieces(&self) -> Vec<(Drum, &Beats)> {
        let mut pieces = vec![
            (Drum::Kick, &self.kick),
            (self.backbeat.0, &self.backbeat.1),
            (self.cymbal.0, &self.cymbal.1),
        ];
        pieces.extend(self.others.iter().map(|(drum, beats)| (*drum, beats)));
        pieces
    }

    /// The bar's strokes on one track, as a bar of eighths.
    pub(crate) fn on_track(&self, track: DrumTrack) -> Figure {
        let mut figure = Figure::silent(EIGHTHS_IN_A_BAR);
        let pieces = self.pieces();
        for (drum, beats) in pieces.iter().filter(|(drum, _)| drum.track() == track) {
            strike(&mut figure, *drum, beats);
        }
        figure
    }

    /// The bar building: the riding hand on the floor tom, the kick on every beat.
    fn building(&self) -> SectionBar {
        let mut built = self.clone();
        built.cymbal.0 = Drum::LowTom;
        built.kick = on_every_beat(&self.kick);
        built
    }

    /// The bar in half-time: the kick on the first beat, the backbeat on the third alone, the riding hand on the
    /// floor tom.
    fn half_time(&self) -> SectionBar {
        let mut halved = self.clone();
        halved.cymbal.0 = Drum::LowTom;
        halved.kick = only_at(0, first_touch(&self.kick));
        halved.backbeat.1 = only_at(BEAT_THREE, first_touch(&self.backbeat.1));
        halved
    }

    /// The bar with only an intro's first layers: the riding cymbal alone at the first, the kick joining at the
    /// second, every piece from the third.
    fn layered(&self, layer: usize) -> SectionBar {
        if layer >= EVERY_PIECE_LAYER {
            return self.clone();
        }
        let mut layered = SectionBar::silent(self);
        layered.cymbal = self.cymbal;
        if layer >= KICK_LAYER {
            layered.kick = self.kick;
        }
        layered
    }

    /// The bar lifting a phrase's end: a closed hat opening on the last eighth, the closed stroke there given up.
    fn lifted(&self) -> SectionBar {
        if self.cymbal.0 != Drum::ClosedHat {
            return self.clone();
        }
        let mut lifted = self.clone();
        let touch = self.cymbal.1[LAST_EIGHTH].unwrap_or(Touch::Soft);
        lifted.cymbal.1[LAST_EIGHTH] = None;
        lifted
            .others
            .push((Drum::OpenHat, only_at(LAST_EIGHTH, touch)));
        lifted
    }
}

/// A kick on every beat, each struck as the kick's own stroke there, or plainly where it had none.
fn on_every_beat(kick: &Beats) -> Beats {
    let mut beats = *kick;
    for place in (0..EIGHTHS_IN_A_BAR).step_by(EIGHTHS_IN_A_BEAT) {
        beats[place] = Some(kick[place].unwrap_or(Touch::Plain));
    }
    beats
}

/// The touch of a piece's first stroke in a bar, or a plain one where it strikes nothing.
fn first_touch(beats: &Beats) -> Touch {
    beats
        .iter()
        .flatten()
        .next()
        .copied()
        .unwrap_or(Touch::Plain)
}

/// A bar struck once, at one eighth.
fn only_at(place: usize, touch: Touch) -> Beats {
    let mut beats = SILENT;
    beats[place] = Some(touch);
    beats
}

/// A piece struck on its eighths of a bar.
fn strike(figure: &mut Figure, drum: Drum, beats: &Beats) {
    for (place, touch) in beats.iter().enumerate() {
        if let Some(touch) = touch {
            figure.steps[place] = Some(Stroke::struck(Sound::Drum(drum.piece()), touch.velocity()));
        }
    }
}
