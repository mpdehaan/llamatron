// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The musicians of a band: each plays a track's part as its settings say, by the kind of section its scene is, round
//! the tune another track carries and along the chords another plays. Every note is one the clip wrote, moved to the
//! chord, left out, held, shortened, struck again or made louder or softer; nothing is drawn by chance but a loose
//! player's loudness.

use std::cmp::Reverse;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::objects::choices::musician::{
    AccentedBeats, Activity, GivingWay, NoteLength, PlayingRange, SectionForm,
};
use llamatron_model::objects::generators::musician::{
    self as settings_of, ACCENTS, ACTIVITY, GIVES_WAY, LOOSENESS, LOUDNESS, NOTES, PLAYED, PLAYS,
    RANGE,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::chord_source::ChordSource;
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::chords::follow;
use crate::generators::parts::{parts_of, ClipEvent};
use crate::generators::GeneratorContext;
use crate::tune_source::TuneSource;
use crate::units::{HALVES, PERCENT, QUARTERS_A_WHOLE_NOTE};

/// The velocity a note one step softer has left, in percent: about 6 dB under it, between the 4 dB of a built-in synth,
/// whose level follows velocity evenly, and the 7 dB of a General MIDI sound. And what two steps leave, about 12 dB under.
const ONE_STEP_SOFTER: i128 = 60;
const TWO_STEPS_SOFTER: i128 = ONE_STEP_SOFTER * ONE_STEP_SOFTER / PERCENT;
/// Of each bar's notes, the share a sparse and a light part play, in percent, rounded up to a whole note.
const SPARSE_SHARE: i128 = 50;
const LIGHT_SHARE: i128 = 75;
/// How often a busy and a very busy part strike a long note again, every quarter and every eighth, and the fewest strikes
/// of a note as long as that.
const BUSY_DIVISOR: i128 = 4;
const VERY_BUSY_DIVISOR: i128 = 8;
const FEWEST_STRIKES: i128 = 2;
/// A muted note's longest, a sixteenth, and how much softer it plays; a hit's longest, a quarter; and a short note's, an
/// eighth.
const MUTED_DIVISOR: i128 = 16;
const MUTED_SOFTER: i64 = 10;
const HIT_DIVISOR: i128 = 4;
const SHORT_DIVISOR: i128 = 8;
/// How much louder a note leaned on plays, how far each step of looseness lets a note's velocity wander, and how much
/// each step of loudness moves it.
const LEANED_LOUDER: i64 = 12;
const LOOSE_REACH: i64 = 4;
const LOUDNESS_STEP: i64 = 7;
/// Every second beat, a backbeat, and every other bar, which head-only plays.
const BEATS_A_BACKBEAT: i128 = 2;
const EVERY_OTHER: i128 = 2;
/// The places in a bar by how strong they are, the bar's start the strongest.
const BAR_START: i64 = 0;
const BAR_MIDDLE: i64 = 1;
const ON_A_BEAT: i64 = 2;
const ON_AN_EIGHTH: i64 = 3;
const ON_A_SIXTEENTH: i64 = 4;
const FINER: i64 = 5;
/// The stages a part is played through, in order.
const STAGES: usize = 8;

/// What a musician hears round its clip: the kind of section the scene is, whether the clip plays drums, the chords of the
/// track it reads them from, and when the tune sounds on another track.
pub(crate) struct MusicianContext {
    pub(crate) section: Option<String>,
    pub(crate) plays_drums: bool,
    pub(crate) chords: Option<ChordSource>,
    pub(crate) tune: Option<TuneSource>,
}

/// One stage of how a musician plays a part: the parts as it leaves them. A note a stage silences is a rest to the next.
type MusicianPass = fn(&Musician, Vec<ClipEvent>) -> Vec<ClipEvent>;

pub(crate) struct Musician {
    bar: Rational,
    beat: Rational,
    surroundings: MusicianContext,
    activity: Activity,
    loudness: i64,
    looseness: i64,
    gives_way: GivingWay,
    accents: AccentedBeats,
    notes: NoteLength,
    range: PlayingRange,
    plays: bool,
    form: SectionForm,
    seed: Option<i128>,
}

impl Musician {
    pub(crate) fn of(
        settings: &GeneratorSettings,
        place: &GeneratorContext,
        surroundings: MusicianContext,
    ) -> Musician {
        let GeneratorContext { bar, beat, seed } = *place;
        let kind = surroundings.section.as_deref();
        let section = kind.map(|kind| settings_of::section(settings, kind));
        let plays = section.as_ref().is_none_or(|section| section.get(&PLAYS));
        let form = section.map_or(SectionForm::Whole, |section| section.get(&PLAYED));
        Musician {
            gives_way: settings.get(&GIVES_WAY),
            notes: settings.get(&NOTES),
            bar,
            beat,
            surroundings,
            activity: settings.get(&ACTIVITY),
            loudness: settings.get(&LOUDNESS),
            looseness: settings.get(&LOOSENESS),
            accents: settings.get(&ACCENTS),
            range: settings.get(&RANGE),
            plays,
            form,
            seed,
        }
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let finished = |parts: Vec<ClipEvent>| Clip {
            sounds: parts.iter().flat_map(ClipEvent::sounds).collect(),
            time_signature: None,
            looping: true,
            ..clip.clone()
        };
        if !self.plays {
            let parts = parts_of(&clip.resolved_sounds()?);
            return Ok(finished(each_note(parts, ClipEvent::silence)));
        }
        let mut clip = clip.clone();
        if let Some(chords) = &self.surroundings.chords {
            clip = follow(&clip, Some(chords))?;
        }
        let stages: [MusicianPass; STAGES] = [
            Musician::play_form,
            Musician::play_activity,
            Musician::give_way,
            Musician::join_notes,
            Musician::stop_for_the_tune,
            Musician::lean_on,
            Musician::move_octave,
            Musician::play_loud,
        ];
        let written = parts_of(&clip.resolved_sounds()?);
        Ok(finished(stages.iter().fold(written, |parts, stage| stage(self, parts))))
    }

    fn in_bar(&self, part: &ClipEvent) -> Rational {
        part.start - Rational::whole((part.start / self.bar).floor()) * self.bar
    }

    fn is_on_a_beat(&self, part: &ClipEvent) -> bool {
        (self.in_bar(part) / self.beat).is_whole()
    }

    /// The places of the notes of each bar that has any, each bar's in order.
    fn notes_by_bar(&self, parts: &[ClipEvent]) -> Vec<Vec<usize>> {
        let bar_of = |place: &usize| (parts[*place].start / self.bar).floor();
        let notes = note_places(parts);
        notes.chunk_by(|one, next| bar_of(one) == bar_of(next)).map(<[usize]>::to_vec).collect()
    }

    /// The part played as a kind of section asks: softer, thinned to the beats, its head alone, muted, or as hits.
    fn play_form(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        match self.form {
            SectionForm::Whole => parts,
            SectionForm::Softer => {
                each_note(parts, |part| part.scale_velocity(Rational::whole(ONE_STEP_SOFTER)))
            }
            SectionForm::Thinned => silenced(parts, |part| !self.is_on_a_beat(part)),
            SectionForm::HeadOnly => {
                silenced(parts, |part| (part.start / self.bar).floor() % EVERY_OTHER != 0)
            }
            SectionForm::Muted => each_note(parts, |part| {
                part.heard = part.heard.min(Rational::new(1, MUTED_DIVISOR));
                part.louder_by(-MUTED_SOFTER);
            }),
            SectionForm::Hits => self.play_hits(parts),
        }
    }

    /// Each bar's first note, wherever in the bar it falls, no longer than a hit.
    fn play_hits(&self, mut parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        for bar in self.notes_by_bar(&parts) {
            let (first, rest) = bar.split_at(1);
            for place in first {
                let part = &mut parts[*place];
                part.heard = part.heard.min(Rational::new(1, HIT_DIVISOR));
            }
            for place in rest {
                parts[*place].silence();
            }
        }
        parts
    }

    /// Fewer of the part's notes, or its long notes struck again.
    fn play_activity(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        match self.activity {
            Activity::Sparse => self.thin(parts, Rational::new(SPARSE_SHARE, PERCENT)),
            Activity::Light => self.thin(parts, Rational::new(LIGHT_SHARE, PERCENT)),
            Activity::AsWritten => parts,
            Activity::Busy => strike_again(parts, Rational::new(1, BUSY_DIVISOR)),
            Activity::VeryBusy => strike_again(parts, Rational::new(1, VERY_BUSY_DIVISOR)),
        }
    }

    /// A share of each bar's notes, rounded up, those at the strongest places in the bar: the bar's first note before all,
    /// then those on a beat, then the rest, and of two places as strong the earlier.
    fn thin(&self, mut parts: Vec<ClipEvent>, share: Rational) -> Vec<ClipEvent> {
        for bar in self.notes_by_bar(&parts) {
            let count = (Rational::whole(bar.len() as i128) * share).ceil() as usize;
            let mut strongest = bar.clone();
            strongest.sort_by_key(|place| {
                let part = &parts[*place];
                let level = strength(part.start, self.bar, self.beat);
                let is_first = bar.first() == Some(place);
                (Reverse(is_first), Reverse(self.is_on_a_beat(part)), level, *place)
            });
            for place in &strongest[count..] {
                parts[*place].silence();
            }
        }
        parts
    }

    /// Room made for the tune while it sounds on another track: each note softer, those off the beat left out, or none.
    fn give_way(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        let Some(tune) = &self.surroundings.tune else {
            return parts;
        };
        let softer = |parts, percent| {
            each_note(parts, |part| {
                if tune.sounds_at(part.start) {
                    part.scale_velocity(Rational::whole(percent));
                }
            })
        };
        match self.gives_way {
            GivingWay::None => parts,
            GivingWay::Some => softer(parts, ONE_STEP_SOFTER),
            GivingWay::Often => {
                let is_dropped =
                    |part: &ClipEvent| tune.sounds_at(part.start) && !self.is_on_a_beat(part);
                softer(silenced(parts, is_dropped), TWO_STEPS_SOFTER)
            }
            GivingWay::PlaysInTheGaps => silenced(parts, |part| tune.sounds_at(part.start)),
        }
    }

    /// Each note held until the next starts, or cut short.
    fn join_notes(&self, mut parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        match self.notes {
            NoteLength::AsWritten => parts,
            NoteLength::Held => {
                for pair in note_places(&parts).windows(PAIR) {
                    let after = parts[pair[1]].start;
                    let part = &mut parts[pair[0]];
                    part.heard = part.heard.max(after - part.start);
                }
                parts
            }
            NoteLength::Short => each_note(parts, |part| {
                part.heard = part.heard.min(Rational::new(1, SHORT_DIVISOR));
            }),
        }
    }

    /// Where the part plays in the tune's gaps, each note stopped where the tune next comes in.
    fn stop_for_the_tune(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        let tune = self.surroundings.tune.as_ref();
        let Some(tune) = tune.filter(|_| self.gives_way == GivingWay::PlaysInTheGaps) else {
            return parts;
        };
        each_note(parts, |part| {
            if let Some(next) = tune.next_start_after(part.start) {
                part.heard = part.heard.min(next - part.start);
            }
        })
    }

    /// The notes the musician leans on played louder, and accented.
    fn lean_on(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        each_note(parts, |part| {
            if self.is_leaned_on(part) {
                part.louder_by(LEANED_LOUDER);
                part.accent();
            }
        })
    }

    /// Whether a note falls on one of the beats the musician accents.
    fn is_leaned_on(&self, part: &ClipEvent) -> bool {
        let in_bar = self.in_bar(part);
        let on_beat = self.is_on_a_beat(part);
        match self.accents {
            AccentedBeats::None => false,
            AccentedBeats::Downbeat => in_bar == Rational::ZERO,
            AccentedBeats::Backbeat => {
                on_beat && (in_bar / self.beat).floor() % BEATS_A_BACKBEAT == 1
            }
            AccentedBeats::Offbeats => !on_beat,
        }
    }

    /// The part moved an octave lower or higher, unless it plays drums, whose notes are not pitches.
    fn move_octave(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        let shift = match self.range {
            PlayingRange::Low => -HALF_STEPS_PER_OCTAVE,
            PlayingRange::High => HALF_STEPS_PER_OCTAVE,
            PlayingRange::AsWritten => 0,
        };
        if shift == 0 || self.surroundings.plays_drums {
            return parts;
        }
        each_note(parts, |part| part.moved_by(shift))
    }

    /// Every note louder or softer by the musician's loudness, a loose one's each a little more by chance from the seed.
    fn play_loud(&self, parts: Vec<ClipEvent>) -> Vec<ClipEvent> {
        let mut dice = MersenneTwister::new(Seed::Whole(self.seed.unwrap_or_default()));
        let reach = i128::from(self.looseness * LOOSE_REACH);
        each_note(parts, |part| {
            let wander = if reach == 0 { 0 } else { dice.randint(-reach, reach) as i64 };
            part.louder_by(self.loudness * LOUDNESS_STEP + wander);
        })
    }
}

/// How strong a start's place in the bar is, the bar's start the strongest.
fn strength(start: Rational, bar: Rational, beat: Rational) -> i64 {
    let within = start - bar * Rational::whole((start / bar).floor());
    if within == Rational::ZERO {
        return BAR_START;
    }
    if within == bar / Rational::whole(HALVES) {
        return BAR_MIDDLE;
    }
    for (level, unit) in [
        (ON_A_BEAT, beat),
        (ON_AN_EIGHTH, beat / Rational::whole(HALVES)),
        (ON_A_SIXTEENTH, beat / Rational::whole(QUARTERS_A_WHOLE_NOTE)),
    ] {
        if (within / unit).is_whole() {
            return level;
        }
    }
    FINER
}

/// The places of the parts that are notes.
fn note_places(parts: &[ClipEvent]) -> Vec<usize> {
    (0..parts.len()).filter(|place| parts[*place].is_note()).collect()
}

/// The parts, each that is a note changed.
fn each_note(mut parts: Vec<ClipEvent>, change: impl FnMut(&mut ClipEvent)) -> Vec<ClipEvent> {
    parts.iter_mut().filter(|part| part.is_note()).for_each(change);
    parts
}

/// The parts, each note that is left out a rest.
fn silenced(parts: Vec<ClipEvent>, is_left_out: impl Fn(&ClipEvent) -> bool) -> Vec<ClipEvent> {
    each_note(parts, |part| {
        if is_left_out(part) {
            part.silence();
        }
    })
}

/// The parts, each note at least as long as a length struck again as often as the length fits in the time it is heard
/// within its place.
fn strike_again(parts: Vec<ClipEvent>, every: Rational) -> Vec<ClipEvent> {
    let struck = |part: ClipEvent| {
        if !part.is_note() || part.heard < every {
            return vec![part];
        }
        let strikes = (part.heard.min(part.place) / every).floor();
        part.struck_again(strikes.max(FEWEST_STRIKES))
    };
    parts.into_iter().flat_map(struck).collect()
}
