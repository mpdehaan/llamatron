// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the drums shape a section bar by bar (WIZ-26.24, WIZ-26.25, from the drumming lessons, Summach 2011 and Geary
//! 2024), the state's bar placed on the subgenre's grid and changed where the section asks: a pre-chorus builds, the
//! riding hand on the tom groove and the kick on every beat, after the drums are out for its first half in a song whose
//! pre-choruses drop; a bridge plays half-time, the backbeat on the third beat alone, on the hats or the ride, or on
//! triplets the half-time shuffle; an intro of four bars or more adds a piece every two bars, the tom groove, then the
//! kick, then the rest; a solo follows its stages, the riding cymbal on the beats alone under the statement and on the
//! ride from the climb; and every other section lifts the end of each four-bar phrase but its last, the closed hat
//! opening on the phrase's last eighth. A person may give any section another of these shapes.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::band::Intensity;
use crate::chart::{PreChorusDrums, Section, SectionKind};
use crate::drums::{DrumBar, DrumStyle, DrumTrack, KitPieceKind};
use crate::grid::RhythmGrid;
use crate::loudness::state_loudness;
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::Touch;
use crate::writing::figure::{StepFigure, StepSound, Stroke};

/// Every shape, in the order a person picks among them, each by the name a person sees.
impl ClosedSet for DrumShape {
    const ALL: &'static [DrumShape] = &[
        DrumShape::Plain,
        DrumShape::Build,
        DrumShape::DropThenBuild,
        DrumShape::HalfTime,
        DrumShape::StaggeredEntry,
        DrumShape::SoloStages,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_DRUMS_PLAIN,
        labels::MSG_WIZARD_DRUMS_BUILD,
        labels::MSG_WIZARD_DRUMS_DROP_THEN_BUILD,
        labels::MSG_WIZARD_DRUMS_HALF_TIME,
        labels::MSG_WIZARD_DRUMS_STAGGERED_ENTRY,
        labels::MSG_WIZARD_DRUMS_SOLO_STAGES,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The bars of a drummer's figure, the second adding its pieces.
const BARS_IN_A_FIGURE: usize = 2;
/// A solo's statement is its first quarter, and its climb starts halfway (the solo's stages).
const SOLO_STATEMENT_SHARE: usize = 4;
const SOLO_CLIMB_FROM: usize = 2;
/// The bars at a section's end that build into the next section where it enters on a build.
const BUILD_BARS: usize = 2;
/// The bars of a phrase, at whose end a section lifts.
const PHRASE_BARS: usize = 4;
/// The bars each layer of an intro lasts, and the fewest bars of an intro that adds its pieces in layers.
const LAYER_BARS: usize = 2;
const STAGGERED_ENTRY_BARS: usize = 4;
/// The intro's layers, counted from 0: the kick joins the riding cymbal at the second, every piece at the third.
const KICK_LAYER: usize = 1;
const EVERY_PIECE_LAYER: usize = 2;
/// The eighth of beat 3, where a half-time backbeat falls.
const BEAT_THREE: usize = 4;
/// The half-time kick's eighths, the second tom's in a tom groove, and the states a drummer plays loudly.
const HALF_TIME_KICK: [usize; 3] = [0, 3, 7];
const SECOND_TOM_EIGHTHS: [usize; 2] = [3, 7];
/// The hat pedal's eighths in a tom groove: every beat.
const PEDAL_EIGHTHS: [usize; 4] = [0, 2, 4, 6];
const LOUD_STATES: [Intensity; 2] = [Intensity::Strong, Intensity::Peak];
/// The half-time shuffle's triplets: the backbeat, the ghost notes around it, and the kick's pickup.
const SHUFFLE_BACKBEAT: usize = 6;
const SHUFFLE_GHOSTS: [usize; 4] = [1, 4, 7, 10];
const SHUFFLE_PICKUP: usize = 5;
/// The last eighth of a bar, where a lift opens the hat.
const LAST_EIGHTH: usize = EIGHTHS_IN_A_BAR - 1;

/// A piece's touches on each step of a bar on the grid, silent where None.
type TouchSteps = Vec<Option<Touch>>;

/// The bars a section's drums play and are shaped over: the section's bars, the bar the drums come in at, and the bars
/// before and after it of the solos it is one of, whose stages go over them all.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShapedBars {
    pub(crate) bars: usize,
    pub(crate) from_bar: usize,
    pub(crate) solo_bars_before: usize,
    pub(crate) solo_bars_after: usize,
}

/// How the drums shape a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrumShape {
    Plain,
    Build,
    DropThenBuild,
    HalfTime,
    StaggeredEntry,
    SoloStages,
}

impl DrumShape {
    /// The shape of a section's drums: a person's where chosen, else the subgenre's.
    pub(crate) fn of(section: &Section, pre_chorus: PreChorusDrums) -> DrumShape {
        section.drums.unwrap_or_else(|| DrumShape::given(section.part, section.bars(), pre_chorus))
    }

    /// The shape the subgenre gives a section's drums, by its part, its bars and, for a pre-chorus, how the song's
    /// pre-choruses start.
    pub(crate) fn given(part: SectionKind, bars: usize, pre_chorus: PreChorusDrums) -> DrumShape {
        match part {
            SectionKind::PreChorus if pre_chorus == PreChorusDrums::DropThenBuild => {
                DrumShape::DropThenBuild
            }
            SectionKind::PreChorus => DrumShape::Build,
            SectionKind::Bridge => DrumShape::HalfTime,
            SectionKind::Solo => DrumShape::SoloStages,
            SectionKind::Intro if bars >= STAGGERED_ENTRY_BARS => DrumShape::StaggeredEntry,
            _ => DrumShape::Plain,
        }
    }

    /// Whether the section opens with the drums out, and so on no crash.
    pub(crate) fn opens_silent(self) -> bool {
        self == DrumShape::DropThenBuild
    }

    /// Each bar of a section of this shape, made from the state's bars, the first and the second taking turns, the shape
    /// starting where the drums come in and no drum struck before it.
    pub(crate) fn bars_of(self, state: &StateBars, over: ShapedBars) -> Vec<SectionBar> {
        let ShapedBars { bars, from_bar, solo_bars_before: before, solo_bars_after: after } = over;
        let silent = (0..from_bar.min(bars)).map(|index| SectionBar::silent(state.at(index)));
        let shaped = bars.saturating_sub(from_bar);
        let bar = |index| self.bar_at(state.at(index), before + index, before + shaped + after);
        silent.chain((0..shaped).map(bar)).collect()
    }

    /// One bar of the section, by its place.
    fn bar_at(self, plain: &SectionBar, index: usize, bars: usize) -> SectionBar {
        match self {
            DrumShape::Build => plain.building(),
            DrumShape::DropThenBuild if index < bars / 2 => SectionBar::silent(plain),
            DrumShape::DropThenBuild => plain.building(),
            DrumShape::HalfTime => plain.half_time(),
            DrumShape::StaggeredEntry => plain.layered(index / LAYER_BARS),
            DrumShape::SoloStages if index < bars / SOLO_STATEMENT_SHARE => plain.on_the_beats(),
            DrumShape::SoloStages if index >= bars / SOLO_CLIMB_FROM => plain.on_the_ride(),
            DrumShape::SoloStages => plain.clone(),
            DrumShape::Plain if ends_a_phrase(index, bars) => plain.lifted(),
            DrumShape::Plain => plain.clone(),
        }
    }
}

/// A drummer's bars in a state, placed on the subgenre's grid: the state's bar, and the same with the pieces the
/// drummer adds to every second bar.
pub(crate) struct StateBars {
    first: SectionBar,
    second: SectionBar,
}

impl StateBars {
    pub(crate) fn of(drums: &DrumStyle, state: Intensity, grid: RhythmGrid) -> StateBars {
        let bar = drums.bar_in(state);
        let mut first = SectionBar::of(&bar, grid);
        first.loud = LOUD_STATES.contains(&state);
        first.harder = state_loudness(state);
        let mut second = first.clone();
        second.others.extend(bar.added.iter().map(|(drum, beats)| (*drum, grid.placed(beats))));
        StateBars { first, second }
    }

    /// The state's bar on one track, as a section plays it where nothing shapes it.
    pub(crate) fn groove(&self, track: DrumTrack) -> StepFigure {
        self.first.on_track(track)
    }

    /// A section's last bars made to build into the next section, each the state's bar building.
    pub(crate) fn build_through_the_end(&self, bars: &mut [SectionBar]) {
        let from = bars.len().saturating_sub(BUILD_BARS);
        for (index, bar) in bars.iter_mut().enumerate().skip(from) {
            *bar = self.at(index).building();
        }
    }

    /// The bar a section plays at a place: the first of each pair, or the second.
    fn at(&self, index: usize) -> &SectionBar {
        if index.is_multiple_of(BARS_IN_A_FIGURE) {
            &self.first
        } else {
            &self.second
        }
    }
}

/// Whether a bar ends a phrase of four, the section's last bar aside, which its fill or the next section ends.
fn ends_a_phrase(index: usize, bars: usize) -> bool {
    let count = index + 1;
    count.is_multiple_of(PHRASE_BARS) && count < bars
}

/// One bar as a section plays it on its grid: the kick's steps, the backbeat's and the riding cymbal's, each on its
/// piece, and any other pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SectionBar {
    grid: RhythmGrid,
    /// Whether the drummer plays the state loudly, so that a half-time bridge rides the ride.
    loud: bool,
    /// How much harder than its touches say the state's strokes are, in velocity.
    harder: i64,
    kick: TouchSteps,
    backbeat: (KitPieceKind, TouchSteps),
    cymbal: (KitPieceKind, TouchSteps),
    others: Vec<(KitPieceKind, TouchSteps)>,
}

impl SectionBar {
    /// A state's bar of eighths placed on a grid.
    pub(crate) fn of(bar: &DrumBar, grid: RhythmGrid) -> SectionBar {
        SectionBar {
            grid,
            loud: false,
            harder: 0,
            kick: grid.placed(bar.kick),
            backbeat: (bar.backbeat, grid.placed(bar.backbeat_beats)),
            cymbal: (bar.cymbal, grid.placed(bar.cymbal_beats)),
            others: bar.others.iter().map(|(drum, beats)| (*drum, grid.placed(beats))).collect(),
        }
    }

    /// A bar of the same pieces struck nowhere.
    fn silent(like: &SectionBar) -> SectionBar {
        let silent = like.silent_steps();
        SectionBar {
            grid: like.grid,
            loud: like.loud,
            harder: like.harder,
            kick: silent.clone(),
            backbeat: (like.backbeat.0, silent.clone()),
            cymbal: (like.cymbal.0, silent),
            others: Vec::new(),
        }
    }

    fn silent_steps(&self) -> TouchSteps {
        vec![None; self.grid.steps_in_a_bar()]
    }

    /// Every piece the bar strikes, each with its steps.
    fn pieces(&self) -> Vec<(KitPieceKind, &TouchSteps)> {
        let mut pieces = vec![
            (KitPieceKind::Kick, &self.kick),
            (self.backbeat.0, &self.backbeat.1),
            (self.cymbal.0, &self.cymbal.1),
        ];
        pieces.extend(self.others.iter().map(|(drum, steps)| (*drum, steps)));
        pieces
    }

    /// The bar's strokes on one track, as a bar on its grid.
    pub(crate) fn on_track(&self, track: DrumTrack) -> StepFigure {
        let mut figure = StepFigure::silent(self.grid, 1);
        let pieces = self.pieces();
        for (drum, steps) in pieces.iter().filter(|(drum, _)| drum.track() == track) {
            strike(&mut figure, *drum, steps);
        }
        figure.louder_by(self.harder)
    }

    /// The bar building: the riding hand on the floor tom, the kick on every beat.
    fn building(&self) -> SectionBar {
        let mut built = self.tom_groove();
        built.kick = self.on_every_beat(&self.kick);
        built
    }

    /// The bar's tom groove (the drumming styles): the riding hand on the floor tom, the hat pedal on every beat, and
    /// a second tom on the "and" of two and of four.
    fn tom_groove(&self) -> SectionBar {
        let mut grooved = self.clone();
        grooved.cymbal.0 = KitPieceKind::LowTom;
        let pedal = self.at_eighths(&PEDAL_EIGHTHS, Touch::Plain);
        let pedal = self.accented_on_one_and_three(&pedal);
        let second_tom = self.at_eighths(&SECOND_TOM_EIGHTHS, Touch::Plain);
        grooved.others.push((KitPieceKind::PedalHat, pedal));
        grooved.others.push((KitPieceKind::MiddleTom, second_tom));
        grooved
    }

    /// The bar in half-time (the drumming styles): the backbeat on the third beat alone, the kick on eighths 0, 3 and
    /// 7, the hats accented on one and three, or the ride where the drummer plays loudly; on triplets, the half-time
    /// shuffle, ghost notes around the backbeat and the kick on the first beat and its last triplet.
    fn half_time(&self) -> SectionBar {
        if self.grid == RhythmGrid::Triplets {
            return self.half_time_shuffle();
        }
        let mut halved = self.clone();
        halved.kick = self.at_eighths(&HALF_TIME_KICK, first_touch(&self.kick));
        let beat_three = self.grid.step_of_eighth(BEAT_THREE);
        halved.backbeat.1 = self.only_at(beat_three, first_touch(&self.backbeat.1));
        halved.cymbal.1 = self.accented_on_one_and_three(&self.cymbal.1);
        if self.loud {
            halved.cymbal.0 = KitPieceKind::Ride;
        }
        halved
    }

    /// The half-time shuffle (the drumming styles): the hats' shuffle kept, the snare on triplet 6 with ghost notes on
    /// 1, 4, 7 and 10, the kick on triplets 0 and 5.
    fn half_time_shuffle(&self) -> SectionBar {
        let mut halved = self.clone();
        let mut snare = self.only_at(SHUFFLE_BACKBEAT, Touch::Accent);
        for ghost in SHUFFLE_GHOSTS {
            snare[ghost] = Some(Touch::Ghost);
        }
        halved.backbeat.1 = snare;
        let mut kick = self.only_at(0, first_touch(&self.kick));
        kick[SHUFFLE_PICKUP] = Some(Touch::Soft);
        halved.kick = kick;
        halved
    }

    /// The bar with only an intro's first layers, on its tom groove: the floor tom and the hat pedal alone at the
    /// first, the kick joining at the second, every piece from the third.
    fn layered(&self, layer: usize) -> SectionBar {
        if layer >= EVERY_PIECE_LAYER {
            return self.clone();
        }
        let grooved = self.tom_groove();
        let mut layered = SectionBar::silent(self);
        layered.cymbal = grooved.cymbal;
        layered.others = grooved.others[self.others.len()..].to_vec();
        if layer >= KICK_LAYER {
            layered.kick = self.kick.clone();
        }
        layered
    }

    /// A riding cymbal's steps with the accents on one and three, its other strokes plain.
    fn accented_on_one_and_three(&self, steps: &TouchSteps) -> TouchSteps {
        let one_and_three = [0, self.grid.step_of_eighth(BEAT_THREE)];
        (0..steps.len())
            .map(|place| steps[place].and(Some(accent_at(place, &one_and_three))))
            .collect()
    }

    /// A bar struck on some eighths, each placed on the grid, the first with one touch and the rest plainly.
    fn at_eighths(&self, eighths: &[usize], first: Touch) -> TouchSteps {
        let mut steps = self.silent_steps();
        for eighth in eighths {
            steps[self.grid.step_of_eighth(*eighth)] = Some(Touch::Plain);
        }
        if let Some(opening) = eighths.first() {
            steps[self.grid.step_of_eighth(*opening)] = Some(first);
        }
        steps
    }

    /// The bar lighter under a solo's statement: its riding cymbal on the beats alone.
    fn on_the_beats(&self) -> SectionBar {
        let mut lighter = self.clone();
        let beat = self.grid.steps_in_a_beat();
        for (place, touch) in lighter.cymbal.1.iter_mut().enumerate() {
            *touch = touch.filter(|_| place.is_multiple_of(beat));
        }
        lighter
    }

    /// The bar under a solo's climb: the riding hand on the ride.
    fn on_the_ride(&self) -> SectionBar {
        let mut ridden = self.clone();
        ridden.cymbal.0 = KitPieceKind::Ride;
        ridden
    }

    /// The bar lifting a phrase's end: a closed hat opening on the last eighth, the closed stroke there given up.
    fn lifted(&self) -> SectionBar {
        if self.cymbal.0 != KitPieceKind::ClosedHat {
            return self.clone();
        }
        let last = self.grid.step_of_eighth(LAST_EIGHTH);
        let mut lifted = self.clone();
        let touch = self.cymbal.1[last].unwrap_or(Touch::Soft);
        lifted.cymbal.1[last] = None;
        lifted.others.push((KitPieceKind::OpenHat, self.only_at(last, touch)));
        lifted
    }

    /// A kick on every beat, each struck as the kick's own stroke there, or plainly where it had none.
    fn on_every_beat(&self, kick: &TouchSteps) -> TouchSteps {
        let mut steps = kick.clone();
        for place in (0..steps.len()).step_by(self.grid.steps_in_a_beat()) {
            steps[place] = Some(kick[place].unwrap_or(Touch::Plain));
        }
        steps
    }

    /// A bar struck once, on one step.
    fn only_at(&self, place: usize, touch: Touch) -> TouchSteps {
        let mut steps = self.silent_steps();
        steps[place] = Some(touch);
        steps
    }
}

/// The touch a riding cymbal strikes a step with in half-time: an accent on one and three, else plainly.
fn accent_at(place: usize, one_and_three: &[usize]) -> Touch {
    if one_and_three.contains(&place) {
        Touch::Accent
    } else {
        Touch::Plain
    }
}

/// The touch of a piece's first stroke in a bar, or a plain one where it strikes nothing.
fn first_touch(steps: &TouchSteps) -> Touch {
    steps.iter().flatten().next().copied().unwrap_or(Touch::Plain)
}

/// A piece struck on its steps of a bar.
fn strike(figure: &mut StepFigure, drum: KitPieceKind, steps: &TouchSteps) {
    for (place, touch) in steps.iter().enumerate() {
        if let Some(touch) = touch {
            figure.steps[place] =
                Some(Stroke::struck(StepSound::Drum(drum.piece()), touch.velocity()));
        }
    }
}
