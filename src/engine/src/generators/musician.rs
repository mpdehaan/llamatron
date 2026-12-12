// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The musicians of a band: each plays a track's part as a player of that
//! instrument would in the song, by the kind of section its scene is, round the tune another track carries and along the
//! chords another plays, with the player's own touch. Every note is one the clip wrote, moved to the chord, left out, held,
//! shortened, struck again or made louder or softer; nothing is drawn by chance but a loose player's loudness.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::objects::choices::musician::{
    AccentedBeats, Activity, GivingWay, NoteLength, PlayingRange, SectionForm,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::musician::{
    self as settings_of, ACCENTS, ACTIVITY, LOOSENESS, LOUDNESS, PLAYED, PLAYER, PLAYS, RANGE,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::chord_source::ChordSource;
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::chords::{follow, resolve_degree};
use crate::generators::parts::{parts_of, ClipEvent};
use crate::generators::GeneratorContext;
use crate::sound::Playable;
use crate::tune_source::TuneSource;
use crate::units::HALVES;

/// The bassist's range, in MIDI numbers; how much softer a softer form plays, in velocity; every second beat being a
/// backbeat; and an octave's semitones, by which a part moves lower or higher.
const BASS_RANGE: (i64, i64) = (28, 55);
const SOFTER_BY: i64 = 18;
const BEATS_A_BACKBEAT: i128 = 2;

/// Each pitched player's range, lowest and highest note; and a pitched player's range that none names.
const PLAYERS: [(&str, (i64, i64)); 12] = [
    (generators::BACKING_PIANO, (36, 96)),
    (generators::BACKING_ORGAN, (36, 84)),
    (generators::BACKING_SYNTH, (36, 96)),
    (generators::LEAD_GUITARIST, (52, 88)),
    (generators::LEAD_ORGAN, (48, 91)),
    (generators::LEAD_PIANO, (48, 100)),
    (generators::LEAD_SYNTH, (48, 100)),
    (generators::ANSWERING_PLAYER, (48, 88)),
    (generators::BACKUP_SINGERS, (48, 79)),
    (generators::HORN_SECTION, (46, 82)),
    (generators::STRING_SECTION, (36, 96)),
    (generators::RHYTHM_GUITARIST, (40, 76)),
];
const DEFAULT_RANGE: (i64, i64) = (40, 76);
/// A muted note's longest, a sixteenth, and how much softer it plays; a hit's longest, a quarter; the longest a busy and
/// a light part leaves a note, a quarter and an eighth; the strikes a long note is struck again in; how much softer a
/// player who gives way some, or often, plays; each strike's length, an eighth; how much louder a note leaned on plays;
/// and how far a loose player's velocity wanders, and how much each step of loudness moves it.
const MUTED_DIVISOR: i128 = 16;
const MUTED_SOFTER: i64 = 10;
const HIT_DIVISOR: i128 = 4;
const BUSY_DIVISOR: i128 = 4;
const LIGHT_DIVISOR: i128 = 8;
const STRUCK_AGAIN: i64 = 2;
const GIVES_WAY_SOME_SOFTER: i64 = 12;
const GIVES_WAY_OFTEN_SOFTER: i64 = 22;
const STRIKE_DIVISOR: i128 = 8;
const LEANED_LOUDER: i64 = 12;
const LOOSE_REACH: i64 = 4;
const LOUDNESS_STEP: i64 = 7;
/// Every other bar, which head-only plays.
const EVERY_OTHER: i128 = 2;
/// The stages a part is played through, in order.
const STAGES: usize = 7;

/// The pitches a Musician's player can play, lowest and highest; None for a player of drums.
fn pitches_of(settings: &GeneratorSettings) -> Option<(i64, i64)> {
    if !settings_of::plays_pitches(settings) {
        return None;
    }
    let player = settings.get(&PLAYER);
    if player == generators::BASSIST {
        return Some(BASS_RANGE);
    }
    let named = PLAYERS.iter().find(|(each, _)| *each == player);
    Some(named.map_or(DEFAULT_RANGE, |(_, range)| *range))
}

/// What a musician hears round its clip: the kind of section the scene is, the chords of the track it reads them from, and
/// when the tune sounds on another track.
pub(crate) struct MusicianContext {
    pub(crate) section: Option<String>,
    pub(crate) chords: Option<ChordSource>,
    pub(crate) tune: Option<TuneSource>,
}

/// One stage of how a musician plays a part: what it does to the parts that are notes as it reaches them.
type MusicianPass = fn(&Musician, &mut [ClipEvent], &[usize]);

pub(crate) struct Musician {
    pitches: Option<(i64, i64)>,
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
            gives_way: settings_of::gives_way(settings),
            notes: settings_of::note_length(settings),
            pitches: pitches_of(settings),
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
        let finished = |sounds: Vec<Playable>| Clip {
            sounds,
            time_signature: None,
            looping: true,
            ..clip.clone()
        };
        if !self.plays {
            let mut parts = parts_of(&clip.resolved_sounds()?);
            for part in parts.iter_mut().filter(|part| part.is_note()) {
                part.silence();
            }
            return Ok(finished(parts.iter().flat_map(ClipEvent::sounds).collect()));
        }
        let mut clip = clip.clone();
        if let (Some(_), Some(chords)) = (self.pitches, &self.surroundings.chords) {
            clip = follow(&clip, Some(chords))?;
        }
        let mut settled = Vec::new();
        for sound in clip.resolved_sounds()? {
            settled.push(resolve_degree(&sound, clip.scale.as_ref())?);
        }
        let mut parts = parts_of(&settled);
        // Each stage plays the parts that are notes as it reaches them, so that a note an earlier stage silenced is a rest to it.
        let stages: [MusicianPass; STAGES] = [
            Musician::play_form,
            Musician::play_activity,
            Musician::give_way,
            Musician::hold_notes,
            Musician::lean_on,
            Musician::play_in_range,
            Musician::play_loud,
        ];
        for stage in stages {
            let notes: Vec<usize> =
                (0..parts.len()).filter(|place| parts[*place].is_note()).collect();
            stage(self, &mut parts, &notes);
        }
        Ok(finished(parts.iter().flat_map(ClipEvent::sounds).collect()))
    }

    fn in_bar(&self, part: &ClipEvent) -> Rational {
        part.start - Rational::whole((part.start / self.bar).floor()) * self.bar
    }

    fn on_grid(&self, part: &ClipEvent, grid: Rational) -> bool {
        (self.in_bar(part) / grid).is_whole()
    }

    /// The part played as a kind of section asks: softer, thinned to the beats, its head alone, muted, or as hits.
    fn play_form(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        for place in notes {
            let part = &mut parts[*place];
            match self.form {
                SectionForm::Softer => part.louder_by(-SOFTER_BY),
                SectionForm::Thinned if !self.on_grid(part, self.beat) => part.silence(),
                SectionForm::HeadOnly if (part.start / self.bar).floor() % EVERY_OTHER != 0 => {
                    part.silence();
                }
                SectionForm::Muted => {
                    part.heard = part.heard.min(Rational::new(1, MUTED_DIVISOR));
                    part.louder_by(-MUTED_SOFTER);
                }
                SectionForm::Hits => {
                    if self.on_grid(part, self.bar) {
                        part.heard = part.heard.min(Rational::new(1, HIT_DIVISOR));
                    } else {
                        part.silence();
                    }
                }
                _ => {}
            }
        }
    }

    /// Fewer of the part's notes, or its long notes struck again.
    fn play_activity(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        for place in notes {
            let part = &mut parts[*place];
            match self.activity {
                Activity::Sparse | Activity::Light => {
                    let half_bar = self.bar / Rational::whole(HALVES);
                    let grid =
                        if self.activity == Activity::Sparse && (half_bar / self.beat).is_whole() {
                            half_bar
                        } else {
                            self.beat
                        };
                    if part.heard < self.beat && !self.on_grid(part, grid) {
                        part.silence();
                    }
                }
                Activity::Busy | Activity::VeryBusy => {
                    let longest = if self.activity == Activity::Busy {
                        Rational::new(1, BUSY_DIVISOR)
                    } else {
                        Rational::new(1, LIGHT_DIVISOR)
                    };
                    if part.heard >= longest {
                        part.strikes = STRUCK_AGAIN;
                    }
                }
                Activity::AsWritten => {}
            }
        }
    }

    /// Room made for the tune while it sounds on another track.
    fn give_way(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        let Some(tune) = &self.surroundings.tune else {
            return;
        };
        if self.gives_way == GivingWay::None {
            return;
        }
        for place in notes {
            let part = &mut parts[*place];
            if !tune.sounds_at(part.start) {
                continue;
            }
            if self.gives_way == GivingWay::PlaysInTheGaps {
                part.silence();
                continue;
            }
            part.louder_by(if self.gives_way == GivingWay::Some {
                -GIVES_WAY_SOME_SOFTER
            } else {
                -GIVES_WAY_OFTEN_SOFTER
            });
            if self.gives_way == GivingWay::Often
                && part.heard < self.beat
                && !self.on_grid(part, self.beat)
            {
                part.silence();
            }
        }
    }

    /// Each note held until the next starts, or cut short.
    fn hold_notes(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        if self.notes == NoteLength::Held {
            for pair in notes.windows(PAIR) {
                let after = parts[pair[1]].start;
                let part = &mut parts[pair[0]];
                if part.strikes == 1 {
                    part.heard = part.heard.max(after - part.start);
                }
            }
        } else if self.notes == NoteLength::Short {
            for place in notes {
                let part = &mut parts[*place];
                part.heard = part
                    .heard
                    .min(Rational::new(1, STRIKE_DIVISOR) * Rational::whole(part.strikes as i128));
            }
        }
    }

    /// The notes the musician leans on played louder.
    fn lean_on(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        if self.accents == AccentedBeats::None {
            return;
        }
        for place in notes {
            let in_bar = self.in_bar(&parts[*place]);
            let on_beat = (in_bar / self.beat).is_whole();
            let leaned = match self.accents {
                AccentedBeats::Downbeat => in_bar == Rational::ZERO,
                AccentedBeats::Backbeat => {
                    on_beat && (in_bar / self.beat).floor() % BEATS_A_BACKBEAT == 1
                }
                AccentedBeats::Offbeats | AccentedBeats::None => !on_beat,
            };
            if leaned {
                parts[*place].louder_by(LEANED_LOUDER);
            }
        }
    }

    /// The part moved an octave lower or higher, each note then brought by octaves inside what the instrument plays.
    fn play_in_range(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        let Some((lowest, highest)) = self.pitches else {
            return;
        };
        let shift = match self.range {
            PlayingRange::Low => -HALF_STEPS_PER_OCTAVE,
            PlayingRange::High => HALF_STEPS_PER_OCTAVE,
            PlayingRange::AsWritten => return,
        };
        for place in notes {
            let part = &mut parts[*place];
            part.moved_by(shift);
            while part.lowest().is_some_and(|low| low < lowest) {
                let before = part.lowest();
                part.moved_by(HALF_STEPS_PER_OCTAVE);
                if part.lowest() == before {
                    break;
                }
            }
            while part
                .lowest()
                .is_some_and(|low| part.pitch() > highest && low - HALF_STEPS_PER_OCTAVE >= lowest)
            {
                part.moved_by(-HALF_STEPS_PER_OCTAVE);
            }
        }
    }

    /// Every note louder or softer by the musician's loudness, a loose one's each a little more by chance from the seed.
    fn play_loud(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        let mut dice = match self.seed {
            Some(seed) => MersenneTwister::new(Seed::Whole(seed)),
            None => MersenneTwister::unseeded(),
        };
        let reach = self.looseness * LOOSE_REACH;
        for place in notes {
            let wander =
                if reach != 0 { dice.randint(-reach as i128, reach as i128) as i64 } else { 0 };
            if self.loudness != 0 || wander != 0 {
                parts[*place].louder_by(self.loudness * LOUDNESS_STEP + wander);
            }
        }
    }
}
