// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The musicians of a band: each plays a track's part as a player of that
//! instrument would in the song, by the kind of section its scene is, round the tune another track carries and along the
//! chords another plays, with the player's own touch. Every note is one the clip wrote, moved to the chord, left out, held,
//! shortened, struck again or made louder or softer; nothing is drawn by chance but a loose player's loudness.

use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::file::data::Data;
use llamatron_names::units::{HALF_STEPS_PER_OCTAVE, PAIR};
use llamatron_names::{file_format, generator_names, spec};

use crate::chord_source::ChordSource;
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::chords::follow;
use crate::generators::parts::{parts_of, Part};
use crate::generators::GeneratorPlace;
use crate::sound::{scale_sound, Sound};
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
    (
        generator_names::BACKING_PIANO,
        (36, 96),
        generator_names::SOME,
        generator_names::AS_WRITTEN,
    ),
    (
        generator_names::BACKING_ORGAN,
        (36, 84),
        generator_names::SOME,
        generator_names::HELD,
    ),
    (
        generator_names::BACKING_SYNTH,
        (36, 96),
        generator_names::SOME,
        generator_names::HELD,
    ),
    (
        generator_names::LEAD_GUITARIST,
        (52, 88),
        generator_names::PLAYS_IN_THE_GAPS,
        generator_names::AS_WRITTEN,
    ),
    (
        generator_names::LEAD_ORGAN,
        (48, 91),
        generator_names::PLAYS_IN_THE_GAPS,
        generator_names::HELD,
    ),
    (
        generator_names::LEAD_PIANO,
        (48, 100),
        generator_names::PLAYS_IN_THE_GAPS,
        generator_names::AS_WRITTEN,
    ),
    (
        generator_names::LEAD_SYNTH,
        (48, 100),
        generator_names::PLAYS_IN_THE_GAPS,
        generator_names::AS_WRITTEN,
    ),
    (
        generator_names::ANSWERING_PLAYER,
        (48, 88),
        generator_names::PLAYS_IN_THE_GAPS,
        generator_names::AS_WRITTEN,
    ),
    (
        generator_names::BACKUP_SINGERS,
        (48, 79),
        generator_names::SOME,
        generator_names::HELD,
    ),
    (
        generator_names::HORN_SECTION,
        (46, 82),
        generator_names::SOME,
        generator_names::SHORT,
    ),
    (
        generator_names::STRING_SECTION,
        (36, 96),
        generator_names::SOME,
        generator_names::HELD,
    ),
    (
        generator_names::RHYTHM_GUITARIST,
        (40, 76),
        generator_names::SOME,
        generator_names::AS_WRITTEN,
    ),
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
struct Instrument {
    range: Option<(i64, i64)>,
    gives_way: &'static str,
    notes: &'static str,
}

fn instrument(name: &str) -> Instrument {
    let (range, gives_way, notes) = match name {
        generator_names::BASSIST => (
            Some(BASS_RANGE),
            generator_names::NONE,
            generator_names::AS_WRITTEN,
        ),
        generator_names::DRUMMER | generator_names::PERCUSSIONIST => {
            (None, generator_names::NONE, generator_names::AS_WRITTEN)
        }
        _ => match PLAYERS.iter().find(|(player, ..)| *player == name) {
            Some((_, range, gives_way, notes)) => (Some(*range), *gives_way, *notes),
            None => (
                Some(DEFAULT_RANGE),
                generator_names::SOME,
                generator_names::AS_WRITTEN,
            ),
        },
    };
    Instrument {
        range,
        gives_way,
        notes,
    }
}

/// What a musician hears round its clip: the kind of section the scene is, the chords of the track it reads them from, and
/// when the tune sounds on another track.
pub struct Surroundings {
    pub section: Option<String>,
    pub chords: Option<ChordSource>,
    pub tune: Option<TuneSource>,
}

/// One stage of how a musician plays a part: what it does to the parts that are notes as it reaches them.
type Stage = fn(&Musician, &mut [Part], &[usize]);

pub struct Musician {
    instrument: Instrument,
    bar: Rational,
    beat: Rational,
    surroundings: Surroundings,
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

/// The instrument and the tracks a Musician's settings name, for the Realizer to find what it hears.
pub fn plays_pitches(settings: &Data) -> bool {
    instrument(
        &settings
            .get(file_format::TrackSetting::INSTRUMENT)
            .map(Data::as_written)
            .unwrap_or_default(),
    )
    .range
    .is_some()
}

impl Musician {
    pub fn of(settings: &Data, place: &GeneratorPlace, surroundings: Surroundings) -> Musician {
        let GeneratorPlace { bar, beat, seed } = *place;
        let written = |name: &str| settings.get(name).filter(|value| !value.is_null());
        let text = |name: &str, default: &str| {
            written(name)
                .map(Data::as_written)
                .unwrap_or(default.to_string())
        };
        let whole = |name: &str| written(name).and_then(Data::as_i64).unwrap_or(0);
        let player = instrument(&text(
            file_format::TrackSetting::INSTRUMENT,
            generator_names::RHYTHM_GUITARIST,
        ));
        let own = surroundings
            .section
            .as_ref()
            .and_then(|section| {
                written(generator_names::BY_SECTION)
                    .and_then(|by_section| by_section.get(section))
                    .cloned()
            })
            .unwrap_or(Data::Map(Vec::new()));
        let plays = own.get(generator_names::PLAYS) != Some(&Data::Bool(false));
        let form = own
            .get(generator_names::PLAYED)
            .filter(|form| !form.is_null())
            .map(Data::as_written)
            .unwrap_or(generator_names::WHOLE.to_string());
        Musician {
            gives_way: text(generator_names::GIVES_WAY, player.gives_way),
            notes: text(file_format::SetlistSetting::NOTES, player.notes),
            instrument: player,
            bar,
            beat,
            surroundings,
            activity: text(generator_names::ACTIVITY, generator_names::AS_WRITTEN),
            loudness: whole(generator_names::LOUDNESS),
            looseness: whole(generator_names::LOOSENESS),
            accents: text(
                file_format::GuitarifySetting::ACCENTS,
                generator_names::NONE,
            ),
            range: text(spec::RANGE, generator_names::AS_WRITTEN),
            plays,
            form,
            seed,
        }
    }

    pub fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let finished = |sounds: Vec<Sound>| Clip {
            sounds,
            time_signature: None,
            looping: true,
            groove: None,
            ..clip.clone()
        };
        if !self.plays {
            let mut parts = parts_of(&clip.resolved_sounds()?);
            for part in parts.iter_mut().filter(|part| part.is_note()) {
                part.silence();
            }
            return Ok(finished(parts.iter().flat_map(Part::sounds).collect()));
        }
        let mut clip = clip.clone();
        if let (Some(_), Some(chords)) = (self.instrument.range, &self.surroundings.chords) {
            clip = follow(&clip, Some(chords))?;
        }
        let mut settled = Vec::new();
        for sound in clip.resolved_sounds()? {
            settled.push(match (&sound, clip.scale.as_ref()) {
                (
                    Sound::Degree {
                        length,
                        number,
                        octave,
                        scale_notes,
                        half_steps,
                    },
                    Some(scale),
                ) => Sound::Note(
                    scale_sound(
                        scale,
                        *number,
                        *scale_notes,
                        octave * HALF_STEPS_PER_OCTAVE + half_steps,
                        *length,
                        None,
                        false,
                    )
                    .map_err(|problem| crate::error::RenderError::Refused(problem.0))?,
                ),
                _ => sound,
            });
        }
        let mut parts = parts_of(&settled);
        // Each stage plays the parts that are notes as it reaches them, so that a note an earlier stage silenced is a rest to it.
        let stages: [Stage; STAGES] = [
            Musician::play_form,
            Musician::play_activity,
            Musician::give_way,
            Musician::hold_notes,
            Musician::lean_on,
            Musician::play_in_range,
            Musician::play_loud,
        ];
        for stage in stages {
            let notes: Vec<usize> = (0..parts.len())
                .filter(|place| parts[*place].is_note())
                .collect();
            stage(self, &mut parts, &notes);
        }
        Ok(finished(parts.iter().flat_map(Part::sounds).collect()))
    }

    fn in_bar(&self, part: &Part) -> Rational {
        part.start - Rational::whole((part.start / self.bar).floor()) * self.bar
    }

    fn on_grid(&self, part: &Part, grid: Rational) -> bool {
        (self.in_bar(part) / grid).is_whole()
    }

    /// The part played as a kind of section asks: softer, thinned to the beats, its head alone, muted, or as hits.
    fn play_form(&self, parts: &mut [Part], notes: &[usize]) {
        for place in notes {
            let part = &mut parts[*place];
            match self.form.as_str() {
                generator_names::SOFTER => part.louder_by(-SOFTER_BY),
                generator_names::THINNED if !self.on_grid(part, self.beat) => part.silence(),
                generator_names::HEAD_ONLY
                    if (part.start / self.bar).floor() % EVERY_OTHER != 0 =>
                {
                    part.silence();
                }
                generator_names::MUTED => {
                    part.heard = part.heard.min(Rational::new(1, MUTED_DIVISOR));
                    part.louder_by(-MUTED_SOFTER);
                }
                generator_names::HITS => {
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
    fn play_activity(&self, parts: &mut [Part], notes: &[usize]) {
        for place in notes {
            let part = &mut parts[*place];
            match self.activity.as_str() {
                generator_names::SPARSE | generator_names::LIGHT => {
                    let half_bar = self.bar / Rational::whole(HALVES);
                    let grid = if self.activity == generator_names::SPARSE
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
                generator_names::BUSY | generator_names::VERY_BUSY => {
                    let longest = if self.activity == generator_names::BUSY {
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
    fn give_way(&self, parts: &mut [Part], notes: &[usize]) {
        let Some(tune) = &self.surroundings.tune else {
            return;
        };
        if self.gives_way == generator_names::NONE {
            return;
        }
        for place in notes {
            let part = &mut parts[*place];
            if !tune.sounds_at(part.start) {
                continue;
            }
            if self.gives_way == generator_names::PLAYS_IN_THE_GAPS {
                part.silence();
                continue;
            }
            part.louder_by(if self.gives_way == generator_names::SOME {
                -GIVES_WAY_SOME_SOFTER
            } else {
                -GIVES_WAY_OFTEN_SOFTER
            });
            if self.gives_way == generator_names::OFTEN
                && part.heard < self.beat
                && !self.on_grid(part, self.beat)
            {
                part.silence();
            }
        }
    }

    /// Each note held until the next starts, or cut short.
    fn hold_notes(&self, parts: &mut [Part], notes: &[usize]) {
        if self.notes == generator_names::HELD {
            for pair in notes.windows(PAIR) {
                let after = parts[pair[1]].start;
                let part = &mut parts[pair[0]];
                if part.strikes == 1 {
                    part.heard = part.heard.max(after - part.start);
                }
            }
        } else if self.notes == generator_names::SHORT {
            for place in notes {
                let part = &mut parts[*place];
                part.heard = part
                    .heard
                    .min(Rational::new(1, STRIKE_DIVISOR) * Rational::whole(part.strikes as i128));
            }
        }
    }

    /// The notes the musician leans on played louder.
    fn lean_on(&self, parts: &mut [Part], notes: &[usize]) {
        if self.accents == generator_names::NONE {
            return;
        }
        for place in notes {
            let in_bar = self.in_bar(&parts[*place]);
            let on_beat = (in_bar / self.beat).is_whole();
            let leaned = match self.accents.as_str() {
                generator_names::DOWNBEAT => in_bar == Rational::ZERO,
                file_format::ReadyBar::BACKBEAT => {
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
    fn play_in_range(&self, parts: &mut [Part], notes: &[usize]) {
        let Some((lowest, highest)) = self.instrument.range else {
            return;
        };
        let shift = match self.range.as_str() {
            generator_names::LOW => -HALF_STEPS_PER_OCTAVE,
            generator_names::HIGH => HALF_STEPS_PER_OCTAVE,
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
    fn play_loud(&self, parts: &mut [Part], notes: &[usize]) {
        let mut dice = match self.seed {
            Some(seed) => MersenneTwister::new(Seed::Whole(seed)),
            None => MersenneTwister::unseeded(),
        };
        let reach = self.looseness * LOOSE_REACH;
        for place in notes {
            let wander = if reach != 0 {
                dice.randint(-reach as i128, reach as i128) as i64
            } else {
                0
            };
            if self.loudness != 0 || wander != 0 {
                parts[*place].louder_by(self.loudness * LOUDNESS_STEP + wander);
            }
        }
    }
}
