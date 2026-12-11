// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The musicians of a band: each plays a track's part as a player of that
//! instrument would in the song, by the kind of section its scene is, round the tune another track carries and along the
//! chords another plays, with the player's own touch. Every note is one the clip wrote, moved to the chord, left out, held,
//! shortened, struck again or made louder or softer; nothing is drawn by chance but a loose player's loudness.

use llamatron_math::constants::units::PAIR;
use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::musician::MusicianSettings;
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

/// Each player's range, lowest and highest note, how it gives way to the tune and how it plays its notes where its
/// settings leave that out; and a player's range that none names.
const PLAYERS: [(&str, (i64, i64), &str, &str); 12] = [
    (generators::BACKING_PIANO, (36, 96), generators::SOME, generators::AS_WRITTEN),
    (generators::BACKING_ORGAN, (36, 84), generators::SOME, generators::HELD),
    (generators::BACKING_SYNTH, (36, 96), generators::SOME, generators::HELD),
    (generators::LEAD_GUITARIST, (52, 88), generators::PLAYS_IN_THE_GAPS, generators::AS_WRITTEN),
    (generators::LEAD_ORGAN, (48, 91), generators::PLAYS_IN_THE_GAPS, generators::HELD),
    (generators::LEAD_PIANO, (48, 100), generators::PLAYS_IN_THE_GAPS, generators::AS_WRITTEN),
    (generators::LEAD_SYNTH, (48, 100), generators::PLAYS_IN_THE_GAPS, generators::AS_WRITTEN),
    (generators::ANSWERING_PLAYER, (48, 88), generators::PLAYS_IN_THE_GAPS, generators::AS_WRITTEN),
    (generators::BACKUP_SINGERS, (48, 79), generators::SOME, generators::HELD),
    (generators::HORN_SECTION, (46, 82), generators::SOME, generators::SHORT),
    (generators::STRING_SECTION, (36, 96), generators::SOME, generators::HELD),
    (generators::RHYTHM_GUITARIST, (40, 76), generators::SOME, generators::AS_WRITTEN),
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

/// An instrument's player: the pitches it can play, None for a drum, and how it gives way and plays its notes when its
/// settings leave that out.
struct MusicianProfile {
    range: Option<(i64, i64)>,
    gives_way: &'static str,
    notes: &'static str,
}

fn instrument(name: &str) -> MusicianProfile {
    let (range, gives_way, notes) = match name {
        generators::BASSIST => (Some(BASS_RANGE), generators::NONE, generators::AS_WRITTEN),
        generators::DRUMMER | generators::PERCUSSIONIST => {
            (None, generators::NONE, generators::AS_WRITTEN)
        }
        _ => match PLAYERS.iter().find(|(player, ..)| *player == name) {
            Some((_, range, gives_way, notes)) => (Some(*range), *gives_way, *notes),
            None => (Some(DEFAULT_RANGE), generators::SOME, generators::AS_WRITTEN),
        },
    };
    MusicianProfile { range, gives_way, notes }
}

/// What a musician hears round its clip: the kind of section the scene is, the chords of the track it reads them from, and
/// when the tune sounds on another track.
pub struct MusicianContext {
    pub section: Option<String>,
    pub chords: Option<ChordSource>,
    pub tune: Option<TuneSource>,
}

/// One stage of how a musician plays a part: what it does to the parts that are notes as it reaches them.
type MusicianPass = fn(&Musician, &mut [ClipEvent], &[usize]);

pub struct Musician {
    instrument: MusicianProfile,
    bar: Rational,
    beat: Rational,
    surroundings: MusicianContext,
    activity: String,
    loudness: i64,
    looseness: i64,
    gives_way: String,
    accents: String,
    notes: String,
    range: String,
    plays: bool,
    form: String,
    seed: Option<i128>,
}

impl Musician {
    pub fn of(
        settings: &GeneratorSettings,
        place: &GeneratorContext,
        surroundings: MusicianContext,
    ) -> Musician {
        let GeneratorContext { bar, beat, seed } = *place;
        let player = instrument(&settings.player_name());
        let section = surroundings.section.as_deref();
        let plays = section.is_none_or(|section| settings.plays_in_section(section));
        let form = section.map_or_else(
            || generators::WHOLE.to_string(),
            |section| settings.played_in_section(section),
        );
        Musician {
            gives_way: settings.own_gives_way().unwrap_or_else(|| player.gives_way.to_string()),
            notes: settings.own_notes().unwrap_or_else(|| player.notes.to_string()),
            instrument: player,
            bar,
            beat,
            surroundings,
            activity: settings.activity(),
            loudness: settings.loudness(),
            looseness: settings.looseness(),
            accents: settings.accents(),
            range: settings.range(),
            plays,
            form,
            seed,
        }
    }

    pub fn generate(&self, clip: &Clip) -> Rendered<Clip> {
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
        if let (Some(_), Some(chords)) = (self.instrument.range, &self.surroundings.chords) {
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
            match self.form.as_str() {
                generators::SOFTER => part.louder_by(-SOFTER_BY),
                generators::THINNED if !self.on_grid(part, self.beat) => part.silence(),
                generators::HEAD_ONLY if (part.start / self.bar).floor() % EVERY_OTHER != 0 => {
                    part.silence();
                }
                generators::MUTED => {
                    part.heard = part.heard.min(Rational::new(1, MUTED_DIVISOR));
                    part.louder_by(-MUTED_SOFTER);
                }
                generators::HITS => {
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
            match self.activity.as_str() {
                generators::SPARSE | generators::LIGHT => {
                    let half_bar = self.bar / Rational::whole(HALVES);
                    let grid = if self.activity == generators::SPARSE
                        && (half_bar / self.beat).is_whole()
                    {
                        half_bar
                    } else {
                        self.beat
                    };
                    if part.heard < self.beat && !self.on_grid(part, grid) {
                        part.silence();
                    }
                }
                generators::BUSY | generators::VERY_BUSY => {
                    let longest = if self.activity == generators::BUSY {
                        Rational::new(1, BUSY_DIVISOR)
                    } else {
                        Rational::new(1, LIGHT_DIVISOR)
                    };
                    if part.heard >= longest {
                        part.strikes = STRUCK_AGAIN;
                    }
                }
                _ => {}
            }
        }
    }

    /// Room made for the tune while it sounds on another track.
    fn give_way(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        let Some(tune) = &self.surroundings.tune else {
            return;
        };
        if self.gives_way == generators::NONE {
            return;
        }
        for place in notes {
            let part = &mut parts[*place];
            if !tune.sounds_at(part.start) {
                continue;
            }
            if self.gives_way == generators::PLAYS_IN_THE_GAPS {
                part.silence();
                continue;
            }
            part.louder_by(if self.gives_way == generators::SOME {
                -GIVES_WAY_SOME_SOFTER
            } else {
                -GIVES_WAY_OFTEN_SOFTER
            });
            if self.gives_way == generators::OFTEN
                && part.heard < self.beat
                && !self.on_grid(part, self.beat)
            {
                part.silence();
            }
        }
    }

    /// Each note held until the next starts, or cut short.
    fn hold_notes(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        if self.notes == generators::HELD {
            for pair in notes.windows(PAIR) {
                let after = parts[pair[1]].start;
                let part = &mut parts[pair[0]];
                if part.strikes == 1 {
                    part.heard = part.heard.max(after - part.start);
                }
            }
        } else if self.notes == generators::SHORT {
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
        if self.accents == generators::NONE {
            return;
        }
        for place in notes {
            let in_bar = self.in_bar(&parts[*place]);
            let on_beat = (in_bar / self.beat).is_whole();
            let leaned = match self.accents.as_str() {
                generators::DOWNBEAT => in_bar == Rational::ZERO,
                file_format::ReadyBarWords::BACKBEAT => {
                    on_beat && (in_bar / self.beat).floor() % BEATS_A_BACKBEAT == 1
                }
                _ => !on_beat,
            };
            if leaned {
                parts[*place].louder_by(LEANED_LOUDER);
            }
        }
    }

    /// The part moved an octave lower or higher, each note then brought by octaves inside what the instrument plays.
    fn play_in_range(&self, parts: &mut [ClipEvent], notes: &[usize]) {
        let Some((lowest, highest)) = self.instrument.range else {
            return;
        };
        let shift = match self.range.as_str() {
            generators::LOW => -HALF_STEPS_PER_OCTAVE,
            generators::HIGH => HALF_STEPS_PER_OCTAVE,
            _ => return,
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
