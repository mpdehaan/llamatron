// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator in guitar mode, fretted and struck: a clip's chords and notes played as a
//! guitar plays them. Shape is the fretting hand: a chord voiced again as a hand can hold it, one note a string, within a few
//! frets of a position, above a capo; a single note stays, or becomes a power chord, a scale chord, an octave, a third or a
//! double stop. Strokes is the other hand: a bar of strokes, one a cell, following the song's bars. A strum's strings start
//! a few milliseconds apart, fading, each gap a little loose, all on an exact grid; with Let ring a string sounds until it
//! is struck again or its chord ends. A struck string is a held note, so that the strings of a strum overlap as on a guitar.
//! Each note is given the string and fret the Guitar's fretting hand plays it at, in this guitar's own tuning, position
//! and capo, and a muted stroke marks its notes palm-muted, for a synth that plays notes at their places.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::{MersenneTwister, Number, Rational, Seed};
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_model::objects::choices::guitar::{
    Approach, ChordColor, SingleNotes, StrumDirection,
};
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::{
    accents, bar, cell, APPROACH, CAPO, COLOR, DIRECTION, FADE, LET_RING, LOOSE_TIMING, POSITION,
    SHAPE, SINGLE_NOTES, SPREAD, STRINGS, STROKES, TUNING, UPSTROKE,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::{
    HALF_STEPS_PER_OCTAVE, MAJOR_SECOND, MAJOR_THIRD, MINOR_THIRD, PERFECT_FIFTH, PERFECT_FOURTH,
};
use llamatron_strings::errors;
use llamatron_strings::utils::pairs::{lookup, push_onto};
use llamatron_synthesis::synth::note_details::{
    LanePlace, NoteMarks, NoteStyle, PickStroke, Techniques,
};
use llamatron_synthesis::synth::oscillators::guitar::fingering::FrettingHand;
use llamatron_synthesis::synth::oscillators::guitar::{
    squeal_semitones, GuitarTechnique, TechniqueSlots, PALM_MUTE,
};

use crate::chord_source::{nearest, pitch_classes, ChordSource, HeardChord};
use crate::clip::Clip;
use crate::error::{RenderError, Rendered};
use crate::generators::accompaniment::Technique;
use crate::generators::parts::{lasting, parts_of, ClipEvent};
use crate::sound::{triad_above, NoteSound, Playable};
use crate::units::{milliseconds_as_whole_notes, HALVES, PERCENT};

const POWER_CHORD: &[i64] = &[0, 7, 12];
/// The strokes of one string, each with the string it strikes, counted from the top of the chord.
const ONE_STRING_STROKES: [(GuitarStroke, usize); 4] = [
    (GuitarStroke::String1, 1),
    (GuitarStroke::String2, 2),
    (GuitarStroke::String3, 3),
    (GuitarStroke::String4, 4),
];
const FOURTH_BELOW: i64 = 5;
const NINTH_ABOVE: i64 = 14;
/// What a guitar takes where its settings name none: its strum's spread between strings in milliseconds, its upstroke, its
/// fade across the strings in percent and its loose timing in percent.
/// The share of a cell a mute rings and a stab rings; how long an approach's fret away lasts at most, a sixteenth, or
/// half the chord's time; the fewest strings a strum spreads; how wide a strum's spread may be, half its room; and the
/// share of loudness of a mute, of an unaccented stroke and of an upstroke.
const MUTE_RING_DIVISOR: i128 = 4;
const STAB_RING_DIVISOR: i128 = 2;
const APPROACH_DIVISOR: i128 = 16;
const FEWEST_SPREAD: usize = 2;
const MUTE_SHARE_DIVISOR: i128 = 2;
const UNACCENTED_SHARE: (i128, i128) = (4, 5);
const UP_SHARE: (i128, i128) = (9, 10);
const STRUM_TICKS: i128 = 19_200;

/// One note or chord as it sounds: what is played, from when to when.
#[derive(Clone, Copy)]
struct SoundingSpan<'s> {
    played: &'s Playable,
    start: Rational,
    end: Rational,
}

/// A stroke of the bar that falls while a chord sounds: when it falls, its kind, whether it is accented, and the
/// strings it strikes.
struct StruckCell {
    time: Rational,
    stroke: GuitarStroke,
    accent: bool,
    strings: Vec<NoteSound>,
}

/// What a stroke marks its notes with for a synth that reads techniques: a palm mute for Mute and Muted bass, and a
/// pinched harmonic for Squeal, whose note is played at the place of the chord's lowest note, two octaves below it
/// (4481 B); and the way the hand moves, up for Up, down for every other stroke of a chord or its lowest strings, and
/// left to the synth for one string plucked alone.
fn stroke_style(stroke: GuitarStroke) -> NoteStyle {
    let pick = match stroke {
        GuitarStroke::Up => PickStroke::Up,
        GuitarStroke::Down
        | GuitarStroke::Mute
        | GuitarStroke::Stab
        | GuitarStroke::Bass
        | GuitarStroke::MutedBass
        | GuitarStroke::AltBass
        | GuitarStroke::Squeal => PickStroke::Down,
        GuitarStroke::Nothing
        | GuitarStroke::String1
        | GuitarStroke::String2
        | GuitarStroke::String3
        | GuitarStroke::String4 => PickStroke::Unset,
    };
    let techniques = match stroke {
        GuitarStroke::Mute | GuitarStroke::MutedBass => Techniques::default().with(PALM_MUTE),
        GuitarStroke::Squeal => TechniqueSlots::ELECTRIC.marking(GuitarTechnique::Squeal),
        _ => Techniques::default(),
    };
    NoteStyle { techniques, stroke: pick, ..NoteStyle::NONE }
}

/// How long a short stroke rings, as a share of a cell.
fn short_stroke(stroke: GuitarStroke) -> Option<Rational> {
    match stroke {
        GuitarStroke::Mute => Some(Rational::new(1, MUTE_RING_DIVISOR)),
        GuitarStroke::Stab | GuitarStroke::MutedBass | GuitarStroke::Squeal => {
            Some(Rational::new(1, STAB_RING_DIVISOR))
        }
        _ => None,
    }
}

/// What the strokes make of a clip, before the positions are laid out: a struck string, or a position passed on as it is.
#[derive(Clone)]
enum GuitarEvent {
    Struck(NoteSound),
    PassedOn(Playable),
}

type Timed = (Rational, GuitarEvent, Rational);

/// An Accompaniment in guitar mode, fretted and struck: its fretting hand, its strokes and its strum.
pub(crate) struct Guitar {
    shape: bool,
    hand: FrettingHand,
    strings: usize,
    single_notes: SingleNotes,
    color: ChordColor,
    approach: Approach,
    strokes: bool,
    bar: Vec<GuitarStroke>,
    accents: Vec<bool>,
    cell: Rational,
    let_ring: bool,
    gap: Rational,
    fade: i64,
    loose_timing: i64,
    upstroke: Option<i64>,
    seed: Option<i128>,
    offset: Rational,
}

fn refused<T>(message: &str) -> Rendered<T> {
    Err(RenderError::Refused(message.to_string()))
}

/// A note at another pitch, spelled as a half step spells it, everything else kept.
fn moved(note: &NoteSound, midi: i64) -> Rendered<NoteSound> {
    note.half_step(midi - note.midi)
        .ok_or_else(|| RenderError::Refused(errors::ERR_GUITAR_NOTE_LEAVES_MIDI_RANGE.to_string()))
}

/// Where a guitar plays: its song's bar and tempo, the seed of its place in the clip's generators, and how far into its
/// run the clip starts.
#[derive(Clone, Copy)]
pub(crate) struct GuitarPlace {
    pub(crate) bar_length: Rational,
    pub(crate) tempo: Number,
    pub(crate) seed: Option<i128>,
    pub(crate) offset: Rational,
}

impl Guitar {
    /// A guitar from an Accompaniment's settings at a clip's place, or why its settings cannot be played.
    pub(crate) fn of(settings: &GeneratorSettings, place: &GuitarPlace) -> Rendered<Guitar> {
        let GuitarPlace { bar_length, tempo, seed, offset } = *place;
        let bar = bar(settings);
        let cell = cell(settings)
            .map_err(|problem| RenderError::Refused(problem.error.into_message()))?
            .to_whole_notes(bar_length);
        let hand = FrettingHand {
            tuning: settings.get(&TUNING),
            capo: settings.get(&CAPO),
            position: settings.get(&POSITION),
            techniques: TechniqueSlots::ELECTRIC,
            taps_all: false,
        };
        let gap = milliseconds_as_whole_notes(settings.get(&SPREAD), tempo.to_rational());
        let upstroke = settings.get(&UPSTROKE);
        Ok(Guitar {
            shape: settings.get(&SHAPE),
            hand,
            strings: (settings.get(&STRINGS) as usize).min(hand.tuning.strings()),
            single_notes: settings.get(&SINGLE_NOTES),
            color: settings.get(&COLOR),
            approach: settings.get(&APPROACH),
            strokes: settings.get(&STROKES) && !bar.is_empty(),
            accents: accents(settings),
            bar,
            cell,
            let_ring: settings.get(&LET_RING),
            gap,
            fade: settings.get(&FADE),
            loose_timing: settings.get(&LOOSE_TIMING),
            upstroke: (upstroke != 0).then_some(upstroke),
            seed,
            offset,
        })
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let scale = clip.scale.as_ref();
        let mut sounds = Vec::new();
        for sound in clip.resolved_sounds()? {
            sounds.push(self.shaped_position(&sound, scale)?);
        }
        if self.strokes {
            sounds = self.struck(&sounds)?;
        }
        Ok(Clip { sounds, time_signature: None, looping: true, ..clip.clone() })
    }

    /// A position as the fretting hand shapes it, each of its notes at the string and fret the hand plays it at.
    fn shaped_position(&self, sound: &Playable, scale: Option<&Scale>) -> Rendered<Playable> {
        Ok(match sound {
            Playable::Held { length, sound } => Playable::Held {
                length: *length,
                sound: Box::new(self.fingered(self.shaped(sound, scale)?)),
            },
            Playable::Note(_) | Playable::Chord { .. } => self.fingered(self.shaped(sound, scale)?),
            other => other.clone(),
        })
    }

    /// A note or chord with its notes given the places the hand plays them at, where none of them has one yet.
    fn fingered(&self, sound: Playable) -> Playable {
        match sound {
            Playable::Note(note) => Playable::Note(self.fingered_notes(vec![note])[0]),
            Playable::Chord { length, notes } => {
                Playable::Chord { length, notes: self.fingered_notes(notes) }
            }
            other => other,
        }
    }

    /// Notes that sound together given the places the hand plays them at, where none of them has one yet.
    fn fingered_notes(&self, notes: Vec<NoteSound>) -> Vec<NoteSound> {
        if notes.iter().any(|note| note.marks.style.place.is_some()) {
            return notes;
        }
        let pitches: Vec<i64> = notes.iter().map(|note| note.midi).collect();
        let places = self.hand.places_of(&pitches);
        notes.into_iter().zip(places).map(|(note, place)| at_place(note, place)).collect()
    }

    /// A note moved to another pitch, at the place the hand plays that pitch alone.
    fn refingered(&self, note: &NoteSound, midi: i64) -> Rendered<NoteSound> {
        Ok(at_place(moved(note, midi)?, self.hand.places_of(&[midi])[0]))
    }

    /// A note a number of frets away from it on its own string, or where the hand plays it where that fret is below
    /// the capo or the note has no place.
    fn fretted_away(&self, note: &NoteSound, frets: i64) -> Rendered<NoteSound> {
        let place = note.marks.style.place;
        match place.map(|place| (place.lane(), place.position() + frets)) {
            Some((string, fret)) if fret >= self.hand.capo => {
                Ok(at_place(moved(note, note.midi + frets)?, Some(LanePlace::new(string, fret))))
            }
            _ => self.refingered(note, note.midi + frets),
        }
    }

    fn shaped(&self, sound: &Playable, scale: Option<&Scale>) -> Rendered<Playable> {
        if !self.shape {
            return Ok(sound.clone());
        }
        if let Playable::Chord { notes, .. } = sound {
            if notes.len() > 1 {
                return self.voiced(sound);
            }
        }
        let note = match sound {
            Playable::Chord { notes, .. } => notes[0],
            Playable::Note(note) => *note,
            _ => return Ok(sound.clone()),
        };
        let chord_above =
            |above: &[i64]| -> Rendered<Playable> { Ok(Playable::chord_above(note, above)?) };
        match self.single_notes {
            SingleNotes::PowerChord => return self.power_chord(&note),
            SingleNotes::ScaleChord => {
                if let Some(above) = scale.and_then(|scale| triad_above(&note, scale)) {
                    return self.voiced(&chord_above(&above)?);
                }
            }
            SingleNotes::Octave if note.midi + HALF_STEPS_PER_OCTAVE <= MAX_MIDI_NUMBER => {
                return chord_above(&[HALF_STEPS_PER_OCTAVE])
            }
            SingleNotes::ThirdAbove => {
                if let Some(above) = scale.and_then(|scale| triad_above(&note, scale)) {
                    if note.midi + above[0] <= MAX_MIDI_NUMBER {
                        return chord_above(&above[..1]);
                    }
                }
            }
            SingleNotes::DoubleStop if note.midi >= FOURTH_BELOW => {
                return Ok(Playable::chord(vec![moved(&note, note.midi - FOURTH_BELOW)?, note]))
            }
            _ => {}
        }
        Ok(sound.clone())
    }

    /// A chord's notes, lowest first, as the color voices them: a ninth added, or the third moved or left out.
    fn colored(&self, notes: Vec<NoteSound>) -> Rendered<Vec<NoteSound>> {
        if self.color == ChordColor::AsWritten {
            return Ok(notes);
        }
        let root = notes[0];
        if self.color == ChordColor::Add9 {
            let ninth = root.midi + NINTH_ABOVE;
            if ninth > MAX_MIDI_NUMBER {
                return Ok(notes);
            }
            let mut colored = notes;
            colored.push(moved(&root, ninth)?);
            return Ok(colored);
        }
        let mut colored = Vec::new();
        for note in notes {
            let above = (note.midi - root.midi).rem_euclid(HALF_STEPS_PER_OCTAVE);
            if above != MINOR_THIRD && above != MAJOR_THIRD {
                colored.push(note);
            } else if self.color == ChordColor::Sus2 {
                colored.push(moved(&note, note.midi - above + MAJOR_SECOND)?);
            } else if self.color == ChordColor::Sus4 {
                colored.push(moved(&note, note.midi - above + PERFECT_FOURTH)?);
            }
        }
        Ok(colored)
    }

    /// A single note as a power chord on the low strings: its root on the lowest string that can play it, the fifth and the
    /// octave above.
    fn power_chord(&self, note: &NoteSound) -> Rendered<Playable> {
        let open = self.hand.open_strings();
        let lowest = open[open.len() - self.strings.min(open.len())] + self.hand.position;
        let root = lowest + (note.midi - lowest).rem_euclid(HALF_STEPS_PER_OCTAVE);
        let mut notes = Vec::new();
        for above in POWER_CHORD {
            if root + above <= MAX_MIDI_NUMBER {
                notes.push(moved(note, root + above)?);
            }
        }
        Ok(Playable::chord(notes))
    }

    /// A chord as the hand shapes it on the strings, from the lowest string up, each note the chord's own nearest of its
    /// class, at the string and fret the shape plays it at.
    fn voiced(&self, chord: &Playable) -> Rendered<Playable> {
        let Playable::Chord { notes, .. } = chord else {
            return Ok(chord.clone());
        };
        let mut sorted = notes.clone();
        sorted.sort_by_key(|note| note.midi);
        let notes = self.colored(sorted)?;
        let root = notes[0].midi.rem_euclid(HALF_STEPS_PER_OCTAVE);
        let shape = self.hand.shape_chord(self.strings, &pitch_classes(&notes), root);
        if shape.is_empty() {
            return Ok(chord.clone());
        }
        let mut voiced = Vec::new();
        for shaped in shape {
            let Some(note) = notes.iter().find(|note| {
                note.midi.rem_euclid(HALF_STEPS_PER_OCTAVE)
                    == shaped.pitch.rem_euclid(HALF_STEPS_PER_OCTAVE)
            }) else {
                return refused(errors::ERR_VOICING_NOTE_NOT_IN_CHORD);
            };
            voiced.push(at_place(moved(note, shaped.pitch)?, Some(shaped.place)));
        }
        Ok(Playable::chord(voiced))
    }

    /// The positions the bar of strokes makes of the shaped ones.
    fn struck(&self, sounds: &[Playable]) -> Rendered<Vec<Playable>> {
        let mut events: Vec<Timed> = Vec::new();
        let mut time = Rational::ZERO;
        let mut before: Option<Vec<i64>> = None;
        for (place, sound) in sounds.iter().enumerate() {
            let length = sound.place();
            let played = match sound {
                Playable::Held { sound, .. } => sound.as_ref(),
                other => other,
            };
            match played {
                Playable::Note(_) | Playable::Chord { .. } => {
                    let end = time + sounding_length(sound, played, length);
                    let sounding = SoundingSpan { played, start: time, end };
                    let mut strokes = self.strokes_on(sounding, place)?;
                    let pitches = pitches_of(played);
                    if self.approach != Approach::Off
                        && before.as_ref().is_some_and(|before| *before != pitches)
                    {
                        strokes = self.approached(sounding, strokes)?;
                    }
                    before = Some(pitches);
                    events.extend(strokes);
                }
                Playable::Rest(_) => {}
                _ => events.push((time, GuitarEvent::PassedOn(sound.clone()), time + length)),
            }
            time = time + length;
        }
        Ok(positions(events, time))
    }

    /// A new chord's strokes with the chord first played a fret away for a moment, whatever was struck then struck after.
    fn approached(&self, sounding: SoundingSpan<'_>, strokes: Vec<Timed>) -> Rendered<Vec<Timed>> {
        let SoundingSpan { played, start, end } = sounding;
        let moment =
            Rational::new(1, APPROACH_DIVISOR).min((end - start) / Rational::whole(HALVES));
        let lands = start + moment;
        let from_fret = if self.approach == Approach::FromBelow { -1 } else { 1 };
        let strings = crate::positions::notes_of(played);
        if !strings
            .iter()
            .all(|note| (MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&(note.midi + from_fret)))
        {
            return Ok(strokes);
        }
        let mut events = Vec::new();
        for note in &strings {
            events.push((
                start,
                GuitarEvent::Struck(NoteSound {
                    length: Some(moment),
                    ..self.fretted_away(note, from_fret)?
                }),
                lands,
            ));
        }
        for (begins, event, stops) in strokes {
            let (mut begins, mut event) = (begins, event);
            if begins < lands {
                begins = begins + moment;
                if stops <= begins {
                    continue;
                }
                if let GuitarEvent::Struck(note) = event {
                    event = GuitarEvent::Struck(NoteSound { length: Some(stops - begins), ..note });
                }
            }
            events.push((begins, event, stops));
        }
        Ok(events)
    }

    /// The events of the strokes that fall while one note or chord sounds, from start to end.
    fn strokes_on(&self, sounding: SoundingSpan<'_>, place: usize) -> Rendered<Vec<Timed>> {
        let SoundingSpan { played, start, end } = sounding;
        let mut strings = crate::positions::notes_of(played);
        strings.sort_by_key(|note| note.midi);
        let mut struck: Vec<StruckCell> = Vec::new();
        for (time, cell) in self.cells(start, end) {
            let stroke = self.bar[cell];
            if stroke != GuitarStroke::Nothing {
                let strings = self.strings_of(stroke, &strings)?;
                struck.push(StruckCell { time, stroke, accent: self.accents[cell], strings });
            }
        }
        let any_accent = self.accents.iter().any(|accent| *accent);
        let mut events = Vec::new();
        for (index, cell) in struck.iter().enumerate() {
            let StruckCell { time, stroke, accent, strings: chosen } = cell;
            let following = struck.get(index + 1).map_or(end, |next| next.time);
            let delays = self.delays(
                chosen.len(),
                following - *time,
                (place * self.bar.len() + index) as i128,
            );
            for (string, (note, delay)) in chosen.iter().zip(delays).enumerate() {
                let mut stops = if self.let_ring {
                    rung_until(note, &struck[index + 1..], end)
                } else {
                    following
                };
                if let Some(share) = short_stroke(*stroke) {
                    stops = stops.min(*time + self.cell * share);
                }
                let begins = *time + delay;
                if stops <= begins {
                    continue;
                }
                let accented = any_accent.then_some(*accent);
                let share = stroke_share(*stroke, accented)
                    * fade_share(self.fade, string as i64, chosen.len() as i64);
                // In a bar with accents the strokes say which notes are accented; in one without, the chord does.
                let accent = accented.unwrap_or(note.marks.accent);
                let style = note.marks.style.with(stroke_style(*stroke));
                let marks = NoteMarks { accent, style, ..note.marks };
                let struck = NoteSound { length: Some(stops - begins), marks, ..*note };
                events.push((begins, GuitarEvent::Struck(softened(struck, share)), stops));
            }
        }
        Ok(events)
    }

    /// Where a sound starts and every cell that starts while it sounds, each with its cell of the bar.
    fn cells(&self, start: Rational, end: Rational) -> Vec<(Rational, usize)> {
        let whole = self.offset + start;
        let mut number = (whole / self.cell).floor();
        let count = self.bar.len() as i128;
        let mut found = Vec::new();
        let mut time = start;
        if self.cell * Rational::whole(number) != whole {
            found.push((start, number.rem_euclid(count) as usize));
            number += 1;
            time = self.cell * Rational::whole(number) - self.offset;
        }
        while time < end {
            found.push((time, number.rem_euclid(count) as usize));
            number += 1;
            time = time + self.cell;
        }
        found
    }

    /// The notes a stroke strikes, in the order it strikes them, from a chord's notes given lowest first.
    fn strings_of(&self, stroke: GuitarStroke, strings: &[NoteSound]) -> Rendered<Vec<NoteSound>> {
        Ok(match stroke {
            GuitarStroke::Nothing => Vec::new(),
            GuitarStroke::Down | GuitarStroke::Mute | GuitarStroke::Stab => strings.to_vec(),
            GuitarStroke::Up => {
                let top = match self.upstroke {
                    Some(count) => &strings[strings.len().saturating_sub(count as usize)..],
                    None => strings,
                };
                top.iter().rev().copied().collect()
            }
            GuitarStroke::Bass | GuitarStroke::MutedBass => strings[..1].to_vec(),
            GuitarStroke::Squeal => {
                let high = strings[0].midi + squeal_semitones();
                if high > MAX_MIDI_NUMBER {
                    strings[strings.len() - 1..].to_vec()
                } else {
                    vec![at_place(moved(&strings[0], high)?, strings[0].marks.style.place)]
                }
            }
            GuitarStroke::AltBass => {
                let fifth = (strings[0].midi + PERFECT_FIFTH).rem_euclid(HALF_STEPS_PER_OCTAVE);
                match strings[1..]
                    .iter()
                    .find(|note| note.midi.rem_euclid(HALF_STEPS_PER_OCTAVE) == fifth)
                {
                    Some(note) => vec![*note],
                    None => strings
                        .get(1)
                        .or(strings.first())
                        .map(|note| vec![*note])
                        .unwrap_or_default(),
                }
            }
            GuitarStroke::String1
            | GuitarStroke::String2
            | GuitarStroke::String3
            | GuitarStroke::String4 => lookup(&ONE_STRING_STROKES, &stroke)
                .map_or_else(Vec::new, |counted| from_the_top(strings, *counted)),
        })
    }

    /// How much later than the stroke each of its strings starts: a gap more for each after the first, loose by the seed, all
    /// within the room the stroke has, on the grid.
    fn delays(&self, count: usize, room: Rational, seed_place: i128) -> Vec<Rational> {
        let mut delays = vec![Rational::ZERO];
        if count < FEWEST_SPREAD || self.gap <= Rational::ZERO {
            return vec![Rational::ZERO; count];
        }
        let mut chooser = match self.seed {
            Some(seed) => MersenneTwister::new(Seed::Whole(seed + seed_place)),
            None => MersenneTwister::unseeded(),
        };
        for _ in 0..count - 1 {
            let mut loose = Rational::ZERO;
            if self.loose_timing != 0 {
                let spread = self.loose_timing as f64;
                loose = Rational::new(
                    chooser.uniform(-spread, spread).round_ties_even() as i128,
                    PERCENT,
                );
            }
            let last = delays[delays.len() - 1];
            delays.push(last + self.gap * (Rational::whole(1) + loose));
        }
        let widest = room * Rational::new(1, HALVES);
        let last = delays[delays.len() - 1];
        if last > widest {
            delays = delays.iter().map(|delay| *delay * widest / last).collect();
        }
        delays
            .iter()
            .map(|delay| {
                Rational::new((*delay * Rational::whole(STRUM_TICKS)).round(), STRUM_TICKS)
            })
            .collect()
    }
}

/// The string a stroke of one string strikes: the one so many from the top of a chord's notes given lowest first.
fn from_the_top(strings: &[NoteSound], counted: usize) -> Vec<NoteSound> {
    vec![strings[strings.len().saturating_sub(counted)]]
}

/// When a string left to ring stops: when a later stroke strikes its pitch, or when the chord ends.
fn rung_until(note: &NoteSound, later: &[StruckCell], end: Rational) -> Rational {
    let restruck =
        later.iter().find(|cell| cell.strings.iter().any(|other| other.midi == note.midi));
    restruck.map_or(end, |cell| cell.time)
}

/// How long a sound rings: a held sound its own length, any other its place's length.
fn sounding_length(sound: &Playable, played: &Playable, length: Rational) -> Rational {
    match (sound, played.length()) {
        (Playable::Held { .. }, Some(own)) => own,
        _ => length,
    }
}

fn pitches_of(played: &Playable) -> Vec<i64> {
    let mut pitches: Vec<i64> =
        crate::positions::notes_of(played).iter().map(|note| note.midi).collect();
    pitches.sort();
    pitches
}

/// A note at a share of its loudness, never silent.
fn softened(note: NoteSound, share: Rational) -> NoteSound {
    if share == Rational::whole(1) {
        return note;
    }
    let softer = (Rational::whole(note.velocity as i128) * share).round().max(1) as i64;
    NoteSound { velocity: softer, ..note }
}

/// The share of its velocity that a note of a stroke is played at for the stroke's kind: a mute and an unaccented muted
/// bass quieter, an unaccented stroke quieter in a bar with accents, and an upstroke quieter than a downstroke.
fn stroke_share(stroke: GuitarStroke, accented: Option<bool>) -> Rational {
    let unaccented = Rational::new(UNACCENTED_SHARE.0, UNACCENTED_SHARE.1);
    let whole = Rational::whole(1);
    let up = if stroke == GuitarStroke::Up { Rational::new(UP_SHARE.0, UP_SHARE.1) } else { whole };
    let share = match stroke {
        GuitarStroke::Mute if accented == Some(false) => {
            Rational::new(1, MUTE_SHARE_DIVISOR) * unaccented
        }
        GuitarStroke::Mute => Rational::new(1, MUTE_SHARE_DIVISOR),
        GuitarStroke::MutedBass if accented != Some(true) => unaccented,
        GuitarStroke::MutedBass | GuitarStroke::Squeal => whole,
        _ if accented == Some(false) => unaccented,
        _ => whole,
    };
    share * up
}

/// The share of its velocity one string of a stroke keeps, each string after the first faded by a further share of
/// fade, in percent, across the stroke's count of strings.
fn fade_share(fade: i64, string: i64, count: i64) -> Rational {
    if fade == 0 || count <= 1 {
        return Rational::whole(1);
    }
    Rational::whole(1) - Rational::new((fade * string) as i128, PERCENT * (count as i128 - 1))
}

/// A note at a place, or with none.
fn at_place(note: NoteSound, place: Option<LanePlace>) -> NoteSound {
    let style = NoteStyle { place, ..note.marks.style };
    NoteSound { marks: NoteMarks { style, ..note.marks }, ..note }
}

/// A clip's positions from timed events: notes struck at one moment are one chord, each place lasting until the next
/// starts, and a struck note sounding for its own length, as a held sound.
fn positions(events: Vec<Timed>, total: Rational) -> Vec<Playable> {
    let mut groups: Vec<(Rational, Vec<(GuitarEvent, Rational)>)> = Vec::new();
    for (start, event, end) in events {
        push_onto(&mut groups, start, (event, end));
    }
    groups.sort_by_key(|(start, _)| *start);
    let mut positions = Vec::new();
    let mut time = Rational::ZERO;
    for (place, (start, group)) in groups.iter().enumerate() {
        if *start > time {
            positions.push(Playable::Rest(*start - time));
        }
        let following = groups.get(place + 1).map(|(start, _)| *start).unwrap_or(total);
        if let Some((GuitarEvent::PassedOn(sound), end)) =
            group.iter().find(|(event, _)| matches!(event, GuitarEvent::PassedOn(_)))
        {
            let end = (*end).min(following);
            positions.push(sound.with_length(Some(end - *start)));
            time = end;
            continue;
        }
        let notes: Vec<NoteSound> = group
            .iter()
            .filter_map(|(event, _)| match event {
                GuitarEvent::Struck(note) => Some(*note),
                GuitarEvent::PassedOn(_) => None,
            })
            .collect();
        let played =
            if notes.len() > 1 { Playable::chord(notes) } else { Playable::Note(notes[0]) };
        positions.push(Playable::held(played, following - *start));
        time = following;
    }
    if total > time {
        positions.push(Playable::Rest(total - time));
    }
    positions
}

/// A guitar and the chords it plays: those of the track its Accompaniment's Chords from names, which take the place
/// of the clip's notes before the guitar frets and strikes them, or the clip's own notes where it names none.
pub(crate) struct ChordedGuitar {
    pub(crate) guitar: Guitar,
    pub(crate) chords: Option<ChordSource>,
}

impl ChordedGuitar {
    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        match &self.chords {
            Some(chords) => self.guitar.generate(&chorded(&chords.filling(clip)?, chords)?),
            None => self.guitar.generate(clip),
        }
    }
}

/// A clip's notes as the chords another track plays under them: each note or chord cut where the chord heard
/// changes, and each piece the chord heard, its root nearest the written note's lowest, as loud as that note.
fn chorded(clip: &Clip, chords: &ChordSource) -> Rendered<Clip> {
    let mut parts = Vec::new();
    for part in parts_of(&clip.resolved_sounds()?) {
        if part.is_note() && part.place > Rational::ZERO {
            parts.extend(chorded_part(&part, chords)?);
        } else {
            parts.push(part);
        }
    }
    let sounds = parts.iter().flat_map(ClipEvent::sounds).collect();
    Ok(Clip { sounds, ..clip.clone() })
}

/// A part cut where the chord heard changes under it, each piece the chord heard there.
fn chorded_part(part: &ClipEvent, chords: &ChordSource) -> Rendered<Vec<ClipEvent>> {
    let end = part.start + part.place;
    let mut pieces = Vec::new();
    let mut start = part.start;
    while start < end {
        let change = chords.chord_after(start).map_or(end, |(time, _)| time.min(end));
        pieces.push(chord_piece(part, chords.chord_at(start), (start, change))?);
        start = change;
    }
    Ok(pieces)
}

/// A piece of a part from one time to another, played over the chord heard there, its root placed nearest the part's
/// lowest note: a single written note stands for the whole chord heard, and each note of a written chord moves to
/// the heard chord's note of the same role, so that a power chord stays a power chord. The part's own sound plays
/// before any chord is heard.
fn chord_piece(
    part: &ClipEvent,
    chord: Option<&HeardChord>,
    (start, end): (Rational, Rational),
) -> Rendered<ClipEvent> {
    let length = end - start;
    let written = part.notes();
    let (Some(chord), Some(&lowest)) = (chord, written.iter().min_by_key(|note| note.midi)) else {
        return Ok(ClipEvent::struck(start, length, lasting(&part.sound, length)));
    };
    let base = nearest(chord.0, lowest.midi);
    let pitches: Vec<i64> = if written.len() == 1 {
        chord_pitches(chord, base)
    } else {
        written.iter().map(|note| pitch_in_role(note.midi - lowest.midi, chord, base)).collect()
    };
    let notes =
        pitches.iter().map(|pitch| moved(&lowest, *pitch)).collect::<Rendered<Vec<NoteSound>>>()?;
    let sound = lasting(&Playable::chord(notes), length);
    Ok(ClipEvent::struck(start, length, sound))
}

/// Every note of a heard chord, upward from its root placed at a pitch.
fn chord_pitches((root, classes): &HeardChord, base: i64) -> Vec<i64> {
    classes.iter().map(|class| base + (class - root).rem_euclid(HALF_STEPS_PER_OCTAVE)).collect()
}

/// The pitch of a heard chord, its root placed at a pitch, in the role a written note had at some half steps above
/// its chord's lowest note: the heard chord's note nearest that interval, in the written note's octave.
fn pitch_in_role(above_lowest: i64, (root, classes): &HeardChord, base: i64) -> i64 {
    let within = above_lowest.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let interval = classes
        .iter()
        .map(|class| (class - root).rem_euclid(HALF_STEPS_PER_OCTAVE))
        .min_by_key(|interval| circular_distance(*interval, within))
        .unwrap_or(within);
    base + above_lowest - within + interval
}

/// How many half steps apart two pitch classes are, the shorter way round the octave.
fn circular_distance(one: i64, other: i64) -> i64 {
    let apart = (one - other).rem_euclid(HALF_STEPS_PER_OCTAVE);
    apart.min(HALF_STEPS_PER_OCTAVE - apart)
}

/// How an Accompaniment that strums strums a clip's chords, as its settings say.
pub(crate) struct StrumValues {
    pub(crate) direction: StrumDirection,
    /// How long a strum takes from its first string to its last, in milliseconds.
    pub(crate) spread: i64,
    pub(crate) fade: i64,
    pub(crate) loose_timing: i64,
    /// How many top strings an upstroke catches, None for every string.
    pub(crate) upstroke_count: Option<i64>,
}

/// How an Accompaniment strums a clip's chords, or None for one that does not strum.
pub(crate) fn strum_values(settings: &GeneratorSettings) -> Option<StrumValues> {
    if Technique::of(settings) != Technique::Strum {
        return None;
    }
    let upstroke = settings.get(&UPSTROKE);
    Some(StrumValues {
        direction: settings.get(&DIRECTION),
        spread: settings.get(&SPREAD),
        fade: settings.get(&FADE),
        loose_timing: settings.get(&LOOSE_TIMING),
        upstroke_count: (upstroke != 0).then_some(upstroke),
    })
}
