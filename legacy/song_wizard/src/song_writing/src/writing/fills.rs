// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fill that ends a section into the next (WIZ-26, WIZ-58), sized by the join (WIZ-26.17, WIZ-26.22, WIZ-26.24,
//! from the drumming research's verified table and the drumming lessons): into the ending a full bar down the kit;
//! into the last chorus a stop from a bridge or a solo, else a full bar; from a pre-chorus into a chorus a full bar of
//! the snare and the floor tom struck together on every eighth, growing louder; into any other chorus a beat, on beat 4, or two
//! beats from a bridge or a solo; out of a chorus two beats into a bridge or a solo and none into a verse, the drop in
//! loudness enough; elsewhere a beat where the music grows louder, else none. In the section's last bar each drum plays
//! its groove until the fill, then the snare and the toms play it, growing louder, the kick keeping its stroke on the
//! fill's first eighth (and in a full bar striking every beat) while the cymbals and the hand percussion stop. A stop is
//! a fill of silence: the crash and the kick on the bar's first beat, then nothing until two snare strokes pick up the
//! next section. Two fills take turns, so that the same fill never comes twice running.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::drums::{DrumTrack, FillStyle};
use crate::grid::RhythmGrid;
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::Touch;
use crate::writing::figure::{StepFigure, StepSound, Stroke};
use crate::writing::kit::{KitPiece, CRASH, HIGH_TOM, KICK, LOW_TOM, MIDDLE_TOM, SNARE};

/// Funk's fill: the snare on a beat's eighths, struck loud, ghost, plain, loud on its sixteenths.
const SNARE_ALONE: [KitPiece; ONE_BEAT] = [SNARE; ONE_BEAT];
const SNARE_ALONE_TOUCHES: [Touch; SIXTEENTHS_IN_A_BEAT] =
    [Touch::Accent, Touch::Ghost, Touch::Plain, Touch::Accent];
const SIXTEENTHS_IN_A_BEAT: usize = 4;
/// The eighths of a fill of two beats, and of one.
const TWO_BEATS: usize = 4;
const ONE_BEAT: usize = 2;
/// How hard each eighth of the longest fill, a bar, is struck, growing into the next section; a shorter fill is struck
/// as the end of it.
const FILL_STRENGTH: [i64; EIGHTHS_IN_A_BAR] = [64, 72, 80, 88, 96, 104, 112, 122];
/// The two fills of two beats, each the piece struck on each of its eighths; a fill of a beat is the end of one.
const SNARE_INTO_TOMS: [KitPiece; TWO_BEATS] = [SNARE, SNARE, HIGH_TOM, LOW_TOM];
const DOWN_THE_TOMS: [KitPiece; TWO_BEATS] = [SNARE, HIGH_TOM, MIDDLE_TOM, LOW_TOM];
/// The same two fills over a whole bar.
const SNARE_INTO_TOMS_BAR: [KitPiece; EIGHTHS_IN_A_BAR] =
    [SNARE, SNARE, SNARE, SNARE, HIGH_TOM, HIGH_TOM, LOW_TOM, LOW_TOM];
const DOWN_THE_TOMS_BAR: [KitPiece; EIGHTHS_IN_A_BAR] =
    [SNARE, SNARE, HIGH_TOM, HIGH_TOM, MIDDLE_TOM, MIDDLE_TOM, LOW_TOM, LOW_TOM];
/// The pre-chorus's fill: the snare on every eighth, the floor tom struck with it.
const SNARE_WITH_FLOOR_TOM: [KitPiece; EIGHTHS_IN_A_BAR] = [SNARE; EIGHTHS_IN_A_BAR];
/// How hard the stop's crash and kick land, and the strengths of the snare's pickup on the bar's last steps.
const STOP_HIT: i64 = 112;
const PICKUP_STRENGTH: [i64; 2] = [100, 118];

/// How long a fill lasts, or the stop, a fill of silence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FillSize {
    OneBeat,
    TwoBeats,
    OneBar,
    Stop,
}

impl FillSize {
    fn eighths(self) -> usize {
        match self {
            FillSize::OneBeat => ONE_BEAT,
            FillSize::TwoBeats => TWO_BEATS,
            FillSize::OneBar | FillSize::Stop => EIGHTHS_IN_A_BAR,
        }
    }

    /// The eighth of the bar the fill starts on.
    fn start(self) -> usize {
        EIGHTHS_IN_A_BAR - self.eighths()
    }
}

/// Whether the music grows louder across a join.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LoudnessChange {
    Rising,
    Level,
    Falling,
}

/// Whether the section after a join is the song's last chorus, the biggest arrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LastChorusLeadIn {
    LastChorus,
    Other,
}

/// How the band crosses into a section: directly, on a fill of a beat, two beats or a bar, on the stop, or on a
/// build, the drums of the section before building through its last two bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionTransition {
    Direct,
    OneBeatFill,
    TwoBeatFill,
    OneBarFill,
    Stop,
    Build,
}

/// Every transition, in the order a person picks among them, each by the name a person sees.
impl ClosedSet for SectionTransition {
    const ALL: &'static [SectionTransition] = &[
        SectionTransition::Direct,
        SectionTransition::OneBeatFill,
        SectionTransition::TwoBeatFill,
        SectionTransition::OneBarFill,
        SectionTransition::Stop,
        SectionTransition::Build,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_TRANSITION_DIRECT,
        labels::MSG_WIZARD_TRANSITION_ONE_BEAT,
        labels::MSG_WIZARD_TRANSITION_TWO_BEAT,
        labels::MSG_WIZARD_TRANSITION_ONE_BAR,
        labels::MSG_WIZARD_TRANSITION_STOP,
        labels::MSG_WIZARD_TRANSITION_BUILD,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl SectionTransition {
    /// The transition a join's fill makes: direct where it asks for none.
    pub(crate) fn of_fill(size: Option<FillSize>) -> SectionTransition {
        match size {
            None => SectionTransition::Direct,
            Some(FillSize::OneBeat) => SectionTransition::OneBeatFill,
            Some(FillSize::TwoBeats) => SectionTransition::TwoBeatFill,
            Some(FillSize::OneBar) => SectionTransition::OneBarFill,
            Some(FillSize::Stop) => SectionTransition::Stop,
        }
    }

    /// The fill the section before plays into it; none for a direct transition or a build.
    pub(crate) fn fill_size(self) -> Option<FillSize> {
        match self {
            SectionTransition::Direct | SectionTransition::Build => None,
            SectionTransition::OneBeatFill => Some(FillSize::OneBeat),
            SectionTransition::TwoBeatFill => Some(FillSize::TwoBeats),
            SectionTransition::OneBarFill => Some(FillSize::OneBar),
            SectionTransition::Stop => Some(FillSize::Stop),
        }
    }
}

/// Whether a song's choruses are twelve-bar choruses, which turn around into each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChorusForm {
    TwelveBar,
    Other,
}

/// A join between two sections: the part that ends, the part that follows, how the loudness moves, whether the
/// last chorus follows, and whether the choruses are twelve-bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SectionJoin {
    pub(crate) from: SectionKind,
    pub(crate) to: SectionKind,
    pub(crate) loudness: LoudnessChange,
    pub(crate) arrival: LastChorusLeadIn,
    pub(crate) choruses: ChorusForm,
}

impl SectionJoin {
    /// The fill the join asks for, or none.
    pub(crate) fn fill_size(self) -> Option<FillSize> {
        if self.to == SectionKind::Ending {
            return Some(FillSize::OneBar);
        }
        if self.is_a_turnaround() {
            return Some(FillSize::OneBeat);
        }
        if self.from == SectionKind::Chorus {
            return is_a_detour(self.to).then_some(FillSize::TwoBeats);
        }
        if self.from == SectionKind::PreChorus && self.to == SectionKind::Chorus {
            return Some(FillSize::OneBar);
        }
        if self.arrival == LastChorusLeadIn::LastChorus {
            return Some(into_the_last_chorus_from(self.from));
        }
        if self.to == SectionKind::Chorus {
            return Some(into_a_chorus_from(self.from));
        }
        (self.loudness == LoudnessChange::Rising).then_some(FillSize::OneBeat)
    }
}

impl SectionJoin {
    /// Whether the join turns one twelve-bar chorus around into the next, as the blues drummer does on bar 12 (the
    /// drumming styles), whatever the loudness.
    pub(crate) fn is_a_turnaround(self) -> bool {
        self.choruses == ChorusForm::TwelveBar
            && self.from == SectionKind::Chorus
            && self.to == SectionKind::Chorus
            && self.arrival == LastChorusLeadIn::Other
    }
}

/// Whether a part detours from the song's verses and choruses: a bridge or a solo.
fn is_a_detour(part: SectionKind) -> bool {
    matches!(part, SectionKind::Bridge | SectionKind::Solo)
}

/// The fill into a chorus: two beats from a bridge or a solo, a beat from anything else.
fn into_a_chorus_from(from: SectionKind) -> FillSize {
    if is_a_detour(from) {
        FillSize::TwoBeats
    } else {
        FillSize::OneBeat
    }
}

/// The fill into the last chorus: the stop from a bridge or a solo, a full bar from anything else.
fn into_the_last_chorus_from(from: SectionKind) -> FillSize {
    if is_a_detour(from) {
        FillSize::Stop
    } else {
        FillSize::OneBar
    }
}

/// A fill the drums play into the next section: two that take turns, and the pre-chorus's own, the snare and the floor
/// tom struck together on every eighth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fill {
    SnareIntoToms,
    DownTheToms,
    SnareWithFloorTom,
    /// Funk's fill: one beat of snare, loud, ghost, plain, loud.
    SnareAlone,
    /// The twelve-bar turnaround: the snare on the beat's steps, the floor tom on its last.
    Turnaround,
    /// A ballad's beat of silence: every drum resting through the fill's beat.
    Silence,
}

const FILLS: [Fill; 2] = [Fill::SnareIntoToms, Fill::DownTheToms];

impl Fill {
    /// The fill at the end of a section, by the section's place in the song: the two take turns.
    pub(crate) fn at(place: usize) -> Fill {
        FILLS[place % FILLS.len()]
    }

    /// The fill that ends a section of a part, by the drummer's style: funk's snare alone; a ballad's beat of silence
    /// in place of every other beat's fill; the pre-chorus's own; else the two taking turns by the scene's place.
    pub(crate) fn ending(
        part: SectionKind,
        scene: usize,
        style: FillStyle,
        size: FillSize,
    ) -> Fill {
        if style == FillStyle::OneBeatSnare {
            return Fill::SnareAlone;
        }
        let one_beat = size == FillSize::OneBeat;
        if style == FillStyle::OneBeatRest && one_beat && scene.is_multiple_of(FILLS.len()) {
            return Fill::Silence;
        }
        if part == SectionKind::PreChorus {
            Fill::SnareWithFloorTom
        } else {
            Fill::at(scene)
        }
    }

    /// The pieces the fill strikes over a size's longest form: a bar for a fill of a bar, else two beats.
    fn pieces(self, size: FillSize) -> &'static [KitPiece] {
        let whole_bar = size.eighths() == EIGHTHS_IN_A_BAR;
        match self {
            Fill::SnareIntoToms if whole_bar => &SNARE_INTO_TOMS_BAR,
            Fill::SnareIntoToms => &SNARE_INTO_TOMS,
            Fill::DownTheToms if whole_bar => &DOWN_THE_TOMS_BAR,
            Fill::DownTheToms => &DOWN_THE_TOMS,
            Fill::SnareWithFloorTom => &SNARE_WITH_FLOOR_TOM,
            Fill::SnareAlone | Fill::Turnaround | Fill::Silence => &SNARE_ALONE,
        }
    }

    /// The piece a track strikes on an eighth of the fill, counted in the fill's pieces, or None.
    fn piece_on(self, track: DrumTrack, pieces: &[KitPiece], index: usize) -> Option<KitPiece> {
        if self == Fill::SnareWithFloorTom {
            return together(track);
        }
        let piece = pieces[index];
        strikes(track, piece).then_some(piece)
    }
}

/// A fill as played: which of the two, and how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlayedFill {
    pub(crate) fill: Fill,
    pub(crate) size: FillSize,
    pub(crate) grid: RhythmGrid,
    pub(crate) style: FillStyle,
}

/// The bar a drum track plays to end a section in a fill: its groove until the fill, then its own strokes of the
/// fill; for the crash, only the stop's, the crash otherwise waiting for the next section's first beat.
pub(crate) fn fill_bar(
    track: DrumTrack,
    groove: &StepFigure,
    played: PlayedFill,
) -> Option<StepFigure> {
    let grid = played.grid;
    if played.size == FillSize::Stop {
        return Some(StepFigure::of_steps(grid, |place| stop_stroke(track, place, grid)));
    }
    if track == DrumTrack::Crash {
        return None;
    }
    Some(StepFigure::of_steps(grid, |place| stroke_at(track, groove, played, place)))
}

/// A drum's stroke at a step of the stop's bar: the crash and the kick on the first, the snare's pickup on the last two.
fn stop_stroke(track: DrumTrack, place: usize, grid: RhythmGrid) -> Option<Stroke> {
    let from_the_end = grid.steps_in_a_bar() - place;
    let pickup = PICKUP_STRENGTH.len().checked_sub(from_the_end);
    match track {
        DrumTrack::Crash if place == 0 => Some(Stroke::struck(StepSound::Drum(CRASH), STOP_HIT)),
        DrumTrack::Kick if place == 0 => Some(Stroke::struck(StepSound::Drum(KICK), STOP_HIT)),
        DrumTrack::Snare => {
            pickup.map(|at| Stroke::struck(StepSound::Drum(SNARE), PICKUP_STRENGTH[at]))
        }
        _ => None,
    }
}

/// A drum's stroke at a step of the fill's bar: its groove's before the fill starts, its piece of the fill after, on
/// every step of the grid, the kick keeping its groove's stroke on the fill's first step and, in a full bar, striking
/// every beat.
fn stroke_at(
    track: DrumTrack,
    groove: &StepFigure,
    played: PlayedFill,
    place: usize,
) -> Option<Stroke> {
    let grid = played.grid;
    let start = grid.step_of_eighth(played.size.start());
    let grooved = groove.steps.get(place).copied().flatten();
    if place < start || played.style.keeps_playing(track) {
        return grooved;
    }
    if played.fill == Fill::Silence {
        return None;
    }
    if track == DrumTrack::Kick && place == start {
        return grooved;
    }
    played.stroke_in_the_fill(track, place - start, place)
}

impl PlayedFill {
    /// A drum's stroke at a step inside the fill, by how far into the fill it is and its place in the bar: the kick
    /// driving every beat of a full bar, the turnaround's floor tom on the bar's last step, else the fill's own piece.
    fn stroke_in_the_fill(self, track: DrumTrack, into: usize, place: usize) -> Option<Stroke> {
        let (played, grid) = (self, self.grid);
        let eighth = grid.eighth_of_step(place);
        let strength = played.strength_at(into, eighth);
        if track == DrumTrack::Kick {
            let on_a_beat = place.is_multiple_of(grid.steps_in_a_beat());
            let drives = played.size == FillSize::OneBar && on_a_beat;
            return drives.then_some(Stroke::struck(StepSound::Drum(KICK), strength));
        }
        let last_step = place + 1 == grid.steps_in_a_bar();
        if played.fill == Fill::Turnaround && last_step {
            return (track == DrumTrack::Toms)
                .then_some(Stroke::struck(StepSound::Drum(LOW_TOM), strength));
        }
        let pieces = played.fill.pieces(played.size);
        let index = pieces.len() + eighth - EIGHTHS_IN_A_BAR;
        let piece = played.fill.piece_on(track, pieces, index)?;
        Some(Stroke::struck(StepSound::Drum(piece), strength))
    }

    /// How hard a step of the fill is struck, by its place in the fill and the eighth of the bar it falls in: funk's
    /// snare in its own pattern of touches, every other fill growing louder through the bar.
    fn strength_at(self, into: usize, eighth: usize) -> i64 {
        if self.fill == Fill::SnareAlone {
            return SNARE_ALONE_TOUCHES[into % SNARE_ALONE_TOUCHES.len()].velocity();
        }
        FILL_STRENGTH[eighth]
    }
}

impl FillStyle {
    /// How long a drummer of this style fills where a join asks for a fill: funk a beat at most, its stop kept.
    pub(crate) fn sized(self, size: FillSize) -> FillSize {
        let barely = self == FillStyle::OneBeatSnare && size != FillSize::Stop;
        if barely {
            FillSize::OneBeat
        } else {
            size
        }
    }

    /// Whether a track plays its groove on through a fill: the dance floor's kick, the sixties' tambourine.
    fn keeps_playing(self, track: DrumTrack) -> bool {
        match self {
            FillStyle::WithSteadyKick => track == DrumTrack::Kick,
            FillStyle::WithSteadyTambourine => track == DrumTrack::Tambourine,
            FillStyle::DownTheKit | FillStyle::OneBeatSnare | FillStyle::OneBeatRest => false,
        }
    }
}

/// The piece a track strikes where the snare and the floor tom play together: the snare its own, the toms the floor
/// tom, the rest nothing.
fn together(track: DrumTrack) -> Option<KitPiece> {
    match track {
        DrumTrack::Snare => Some(SNARE),
        DrumTrack::Toms => Some(LOW_TOM),
        _ => None,
    }
}

/// Whether a track strikes a piece of the kit in a fill: the snare its own, the toms theirs, the rest nothing.
fn strikes(track: DrumTrack, piece: KitPiece) -> bool {
    match track {
        DrumTrack::Snare => piece == SNARE,
        DrumTrack::Toms => piece != SNARE,
        DrumTrack::Kick
        | DrumTrack::Clap
        | DrumTrack::Hats
        | DrumTrack::Ride
        | DrumTrack::Crash
        | DrumTrack::Tambourine
        | DrumTrack::Cowbell => false,
    }
}
