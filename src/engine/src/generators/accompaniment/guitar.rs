// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator in guitar mode, fretted and struck: a clip's chords and notes played as a
//! guitar plays them. Shape is the fretting hand: a chord voiced again as a hand can reach it, one note a string, within a few
//! frets of a position, above a capo; a single note stays, or becomes a power chord, a scale chord, an octave, a third or a
//! double stop. Strokes is the other hand: a bar of strokes, one a cell, following the song's bars. Its strokes strike each
//! chord while it sounds, at least once, on the strings that no single note is on; a single note is played once, at its own
//! time and for its own length, as the cell that it starts in is struck. A strum's strings start
//! a few milliseconds apart, fading, each gap a little loose, all on an exact grid; with Let ring a string sounds until it
//! is struck again or its chord ends. A struck string is a held note, so that the strings of a strum overlap as on a guitar.
//! Each note is given the string and fret the Guitar's fretting hand plays it at, in this guitar's own tuning, position
//! and capo, and a muted stroke marks its notes palm-muted, for a synth that plays notes at their places. On a track whose
//! instrument a hand frets, what is left as written is played by that hand, at its own position.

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
    LanePlace, NoteMarks, NoteStyle, NoteToPlace, PickStroke, Techniques,
};
use llamatron_synthesis::synth::oscillators::guitar::fingering::FrettingHand;
use llamatron_synthesis::synth::oscillators::guitar::{
    squeal_semitones, GuitarTechnique, TechniqueSlots,
};

use crate::chord_source::{nearest, pitch_classes, ChordSource, HeardChord};
use crate::clip::Clip;
use crate::error::{RenderError, Rendered};
use crate::generators::accompaniment::clip_parts::{clip_parts, ClipPart, PartRole};
use crate::generators::accompaniment::Technique;
use crate::generators::parts::{lasting, ClipEvent};
use crate::positions::{notes_of, total_length};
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
/// The share of a cell that a mute rings, and that a stab rings.
const MUTE_RING_DIVISOR: i128 = 4;
const STAB_RING_DIVISOR: i128 = 2;
/// How long an approach's fret away lasts at most: a sixteenth.
const APPROACH_DIVISOR: i128 = 16;
/// The fewest strings that a strum spreads.
const FEWEST_SPREAD: usize = 2;
/// The share of loudness of a mute, of an unaccented stroke and of an upstroke.
const MUTE_SHARE_DIVISOR: i128 = 2;
const UNACCENTED_SHARE: (i128, i128) = (4, 5);
const UP_SHARE: (i128, i128) = (9, 10);
/// The times in a whole note that a string of a strum can start at.
const STRUM_TICKS: i128 = 19_200;

/// One note or chord as it sounds: what is played, from when to when.
#[derive(Clone, Copy)]
struct SoundingSpan<'s> {
    played: &'s Playable,
    start: Rational,
    end: Rational,
}

/// A single note on a string of the guitar: the string, and from when to when it sounds.
struct FrettedSpan {
    string: usize,
    start: Rational,
    end: Rational,
}

/// A cell of the bar: its stroke, and whether it is accented.
#[derive(Clone, Copy)]
struct BarCell {
    stroke: GuitarStroke,
    accent: bool,
}

/// A cell of the bar whose stroke strikes a chord: when, and the notes it strikes.
struct StruckCell {
    time: Rational,
    cell: BarCell,
    strings: Vec<NoteSound>,
}

/// What a stroke marks its notes with for a synth that reads techniques: a palm mute for Mute and Muted bass, and a
/// pinched harmonic for Squeal, whose note is played at the place of the chord's lowest note, two octaves below it
/// (4481 B), by the techniques that the hand plays; and the way the hand moves, up for Up, down for every other stroke of
/// a chord or its lowest strings, and left to the synth for one string plucked alone.
fn stroke_style(stroke: GuitarStroke, played: TechniqueSlots) -> NoteStyle {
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
        GuitarStroke::Mute | GuitarStroke::MutedBass => played.marking(GuitarTechnique::PalmMute),
        GuitarStroke::Squeal => played.marking(GuitarTechnique::Squeal),
        _ => Techniques::default(),
    };
    NoteStyle { techniques, stroke: pick, ..NoteStyle::NONE }
}

/// The stroke that a single note in a cell of the bar is played with: the cell's where the hand moves down or up over the
/// strings or mutes them, a plain stroke down for a squeal, and none for a stroke of chosen strings of a chord.
fn single_note_stroke(stroke: GuitarStroke) -> GuitarStroke {
    match stroke {
        GuitarStroke::Down
        | GuitarStroke::Up
        | GuitarStroke::Mute
        | GuitarStroke::Stab
        | GuitarStroke::MutedBass => stroke,
        GuitarStroke::Squeal => GuitarStroke::Down,
        GuitarStroke::Nothing
        | GuitarStroke::Bass
        | GuitarStroke::AltBass
        | GuitarStroke::String1
        | GuitarStroke::String2
        | GuitarStroke::String3
        | GuitarStroke::String4 => GuitarStroke::Nothing,
    }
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

impl GuitarEvent {
    /// The event with a struck string sounding for a time.
    fn lasting(&self, length: Rational) -> GuitarEvent {
        match self {
            GuitarEvent::Struck(note) => {
                GuitarEvent::Struck(NoteSound { length: Some(length), ..*note })
            }
            GuitarEvent::PassedOn(sound) => GuitarEvent::PassedOn(sound.clone()),
        }
    }
}

type Timed = (Rational, GuitarEvent, Rational);

/// An Accompaniment in guitar mode, fretted and struck: its fretting hand, the hand that frets the track's instrument,
/// where one does, its strokes and its strum.
pub(crate) struct Guitar {
    shape: bool,
    hand: FrettingHand,
    instrument: Option<FrettingHand>,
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

/// Where a guitar plays: its song's bar and tempo, the seed of its place in the clip's generators, how far into its run
/// the clip starts, and the hand that frets the track's instrument, tuned as the clip is, where one does.
#[derive(Clone, Copy)]
pub(crate) struct GuitarPlace {
    pub(crate) bar_length: Rational,
    pub(crate) tempo: Number,
    pub(crate) seed: Option<i128>,
    pub(crate) offset: Rational,
    pub(crate) instrument: Option<FrettingHand>,
}

impl Guitar {
    /// A guitar from an Accompaniment's settings at a clip's place, or why its settings cannot be played.
    pub(crate) fn of(settings: &GeneratorSettings, place: &GuitarPlace) -> Rendered<Guitar> {
        let GuitarPlace { bar_length, tempo, seed, offset, instrument } = *place;
        let bar = bar(settings);
        let cell = cell(settings)
            .map_err(|problem| RenderError::Refused(problem.error.into_message()))?
            .to_whole_notes(bar_length);
        let hand = FrettingHand {
            tuning: settings.get(&TUNING),
            capo: settings.get(&CAPO),
            position: settings.get(&POSITION),
            techniques: instrument.map_or(TechniqueSlots::ELECTRIC, |hand| hand.techniques),
            taps_all: instrument.is_some_and(|hand| hand.taps_all),
        };
        let gap = milliseconds_as_whole_notes(settings.get(&SPREAD), tempo.to_rational());
        let upstroke = settings.get(&UPSTROKE);
        Ok(Guitar {
            shape: settings.get(&SHAPE),
            hand,
            instrument,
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

    /// A clip as the guitar plays it: as it is where a hand frets the track's instrument and the style shapes and strikes
    /// nothing.
    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        if self.instrument.is_some() && !self.shape && !self.strokes {
            return Ok(clip.clone());
        }
        let scale = clip.scale.as_ref();
        let mut sounds = Vec::new();
        for sound in clip.resolved_sounds()? {
            sounds.push(self.shaped_position(&sound, scale)?);
        }
        if self.strokes {
            if let Some(hand) = &self.instrument {
                sounds = placed_by(hand, sounds);
            }
            sounds = self.struck(&sounds)?;
        }
        Ok(Clip { sounds, time_signature: None, looping: true, ..clip.clone() })
    }

    /// A position as the style's fretting hand shapes it, each of its notes at the string and fret that hand plays it at;
    /// one left as it is written with no places where the track's instrument has a hand of its own, which gives them.
    fn shaped_position(&self, sound: &Playable, scale: Option<&Scale>) -> Rendered<Playable> {
        Ok(match sound {
            Playable::Held { length, sound } => Playable::Held {
                length: *length,
                sound: Box::new(self.shaped_position(sound, scale)?),
            },
            Playable::Note(_) | Playable::Chord { .. } => match self.shaped(sound, scale)? {
                Some(shaped) => self.fingered(shaped),
                None if self.instrument.is_some() => sound.clone(),
                None => self.fingered(sound.clone()),
            },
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

    /// A note or chord as the hand shapes it; None for one that the style leaves as it is written.
    fn shaped(&self, sound: &Playable, scale: Option<&Scale>) -> Rendered<Option<Playable>> {
        if !self.shape {
            return Ok(None);
        }
        match notes_of(sound).as_slice() {
            [] => Ok(None),
            [note] => self.shaped_note(note, scale),
            _ => self.voiced(sound),
        }
    }

    /// A single note as Single notes plays it; None where it leaves the note as it is written.
    fn shaped_note(&self, note: &NoteSound, scale: Option<&Scale>) -> Rendered<Option<Playable>> {
        let chord_above = |above: &[i64]| -> Rendered<Option<Playable>> {
            let is_in_range = above.iter().all(|above| note.midi + above <= MAX_MIDI_NUMBER);
            Ok(if is_in_range { Some(Playable::chord_above(*note, above)?) } else { None })
        };
        let triad = || scale.and_then(|scale| triad_above(note, scale));
        match self.single_notes {
            SingleNotes::PowerChord => Ok(Some(self.power_chord(note)?)),
            SingleNotes::ScaleChord => match triad() {
                Some(above) => {
                    let chord = Playable::chord_above(*note, &above)?;
                    Ok(self.voiced(&chord)?.or(Some(chord)))
                }
                None => Ok(None),
            },
            SingleNotes::Octave => chord_above(&[HALF_STEPS_PER_OCTAVE]),
            SingleNotes::ThirdAbove => triad().map_or(Ok(None), |above| chord_above(&above[..1])),
            SingleNotes::DoubleStop if note.midi >= FOURTH_BELOW => {
                let below = moved(note, note.midi - FOURTH_BELOW)?;
                Ok(Some(Playable::chord(vec![below, *note])))
            }
            SingleNotes::DoubleStop | SingleNotes::Leave => Ok(None),
        }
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
    /// class, at the string and fret the shape plays it at; None where the hand has no shape for it.
    fn voiced(&self, chord: &Playable) -> Rendered<Option<Playable>> {
        let mut sorted = notes_of(chord);
        sorted.sort_by_key(|note| note.midi);
        let notes = self.colored(sorted)?;
        let root = notes[0].midi.rem_euclid(HALF_STEPS_PER_OCTAVE);
        let shape = self.hand.shape_chord(self.strings, &pitch_classes(&notes), root);
        if shape.is_empty() {
            return Ok(None);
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
        Ok(Some(Playable::chord(voiced)))
    }

    /// The positions the bar of strokes makes of the shaped ones: a single note is played as written, and a chord is
    /// struck by the bar.
    fn struck(&self, sounds: &[Playable]) -> Rendered<Vec<Playable>> {
        let spans = spans_of(sounds);
        let single_notes = fretted_notes_of(&spans);
        let mut events: Vec<Timed> = Vec::new();
        let mut before: Option<Vec<i64>> = None;
        for (place, (sound, sounding)) in sounds.iter().zip(&spans).enumerate() {
            match sounding.played {
                Playable::Note(note) => {
                    events.push(self.played_as_written(note, *sounding));
                    before = Some(vec![note.midi]);
                }
                Playable::Chord { .. } => {
                    let mut strokes = self.strokes_on(*sounding, &single_notes, place)?;
                    let pitches = pitches_of(sounding.played);
                    if self.approach != Approach::Off
                        && before.as_ref().is_some_and(|before| *before != pitches)
                    {
                        strokes = self.approached(*sounding, strokes)?;
                    }
                    before = Some(pitches);
                    events.extend(strokes);
                }
                Playable::Rest(_) => {}
                _ => {
                    let end = sounding.start + sound.place();
                    events.push((sounding.start, GuitarEvent::PassedOn(sound.clone()), end));
                }
            }
        }
        Ok(positions(events, total_length(sounds)))
    }

    /// A single note from its own start to its own end, with the accent, the loudness, the way the hand moves and the
    /// palm mute of the cell of the bar that its start is in.
    fn played_as_written(&self, note: &NoteSound, sounding: SoundingSpan<'_>) -> Timed {
        let SoundingSpan { start, end, .. } = sounding;
        let BarCell { stroke, accent } = self.bar_cell(self.cell_at(start));
        let cell = BarCell { stroke: single_note_stroke(stroke), accent };
        let note = NoteSound { length: Some(end - start), ..*note };
        (start, GuitarEvent::Struck(self.stroked(&note, cell, Rational::whole(1))), end)
    }

    /// A note as a cell of the bar plays it, at a share of the loudness of the cell's stroke: marked with the stroke's
    /// style and its accent. In a bar with accents the strokes say which notes are accented; in one without, the note
    /// does.
    fn stroked(&self, note: &NoteSound, cell: BarCell, share: Rational) -> NoteSound {
        let any_accent = self.accents.iter().any(|accent| *accent);
        let accented = any_accent.then_some(cell.accent);
        let accent = accented.unwrap_or(note.marks.accent);
        let style = note.marks.style.with(stroke_style(cell.stroke, self.hand.techniques));
        let marks = NoteMarks { accent, style, ..note.marks };
        softened(NoteSound { marks, ..*note }, stroke_share(cell.stroke, accented) * share)
    }

    /// A new chord's strokes with the chord first played a fret away for a moment, whatever was struck then struck after.
    fn approached(&self, sounding: SoundingSpan<'_>, strokes: Vec<Timed>) -> Rendered<Vec<Timed>> {
        let SoundingSpan { played, start, end } = sounding;
        let moment =
            Rational::new(1, APPROACH_DIVISOR).min((end - start) / Rational::whole(HALVES));
        let lands = start + moment;
        let from_fret = if self.approach == Approach::FromBelow { -1 } else { 1 };
        let strings = notes_of(played);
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
        let mut landed: Vec<Timed> = strokes
            .iter()
            .filter_map(|(begins, event, stops)| {
                let begins = if *begins < lands { *begins + moment } else { *begins };
                (begins < *stops).then(|| (begins, event.lasting(*stops - begins), *stops))
            })
            .collect();
        if landed.is_empty() {
            // Every stroke is over before the hand lands: each is struck after it, for its own length.
            let after = |time: Rational| (time + moment).min(end);
            landed = strokes
                .into_iter()
                .map(|(begins, event, stops)| (after(begins), event, after(stops)))
                .collect();
        }
        events.extend(landed);
        Ok(events)
    }

    /// The strokes that strike a chord while it sounds, each with the strings that no single note is on; where there is
    /// none, one at the chord's own start, of the bar's next stroke.
    fn struck_cells(
        &self,
        sounding: SoundingSpan<'_>,
        single_notes: &[FrettedSpan],
    ) -> Rendered<Vec<StruckCell>> {
        let SoundingSpan { played, start, end } = sounding;
        let mut strings = notes_of(played);
        strings.sort_by_key(|note| note.midi);
        let mut struck: Vec<StruckCell> = Vec::new();
        for (time, number) in self.cells(start, end) {
            let cell = self.bar_cell(number);
            let strings = free_strings(self.strings_of(cell.stroke, &strings)?, single_notes, time);
            if !strings.is_empty() {
                struck.push(StruckCell { time, cell, strings });
            }
        }
        if struck.is_empty() && start < end {
            let cell = self.next_stroke(self.cell_at(start));
            let strings = self.strings_of(cell.stroke, &strings)?;
            struck.push(StruckCell { time: start, cell, strings });
        }
        Ok(struck)
    }

    /// The first stroke of the bar from a cell on and round the bar; a stroke down with no accent where the bar has none.
    fn next_stroke(&self, from: usize) -> BarCell {
        let count = self.bar.len();
        (0..count)
            .map(|later| self.bar_cell((from + later) % count))
            .find(|cell| cell.stroke != GuitarStroke::Nothing)
            .unwrap_or(BarCell { stroke: GuitarStroke::Down, accent: false })
    }

    /// The events of the strokes that strike a chord while it sounds.
    fn strokes_on(
        &self,
        sounding: SoundingSpan<'_>,
        single_notes: &[FrettedSpan],
        place: usize,
    ) -> Rendered<Vec<Timed>> {
        let end = sounding.end;
        let struck = self.struck_cells(sounding, single_notes)?;
        let mut events = Vec::new();
        for (index, struck_cell) in struck.iter().enumerate() {
            let StruckCell { time, cell, strings: chosen } = struck_cell;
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
                if let Some(share) = short_stroke(cell.stroke) {
                    stops = stops.min(*time + self.cell * share);
                }
                let begins = *time + delay;
                if stops <= begins {
                    continue;
                }
                let fade = fade_share(self.fade, string as i64, chosen.len() as i64);
                let note = NoteSound { length: Some(stops - begins), ..*note };
                events.push((begins, GuitarEvent::Struck(self.stroked(&note, *cell, fade)), stops));
            }
        }
        Ok(events)
    }

    /// A cell of the bar by its number.
    fn bar_cell(&self, number: usize) -> BarCell {
        BarCell { stroke: self.bar[number], accent: self.accents[number] }
    }

    /// Whether a chord that sounds from one time to another is struck in it: by a stroke of the bar, or, with Strokes off,
    /// at its start.
    fn can_strike_between(&self, start: Rational, end: Rational) -> bool {
        let is_stroke = |number: usize| self.bar[number] != GuitarStroke::Nothing;
        !self.strokes || self.cells(start, end).into_iter().any(|(_, number)| is_stroke(number))
    }

    /// The number of the bar's cell that a time from the clip's start is in.
    fn cell_at(&self, time: Rational) -> usize {
        let number = ((self.offset + time) / self.cell).floor();
        number.rem_euclid(self.bar.len() as i128) as usize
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

    /// Whether the hand plays a pinched harmonic, which a bass's does not.
    fn can_squeal(&self) -> bool {
        self.hand.techniques.marking(GuitarTechnique::Squeal) != Techniques::default()
    }

    /// The notes a stroke strikes, in the order it strikes them, from a chord's notes given lowest first; the lowest
    /// alone for a squeal that the hand does not play.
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
            GuitarStroke::Squeal if !self.can_squeal() => strings[..1].to_vec(),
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

/// Each sound of a clip as it sounds, in order: a held sound for its own length, any other for its place's.
fn spans_of(sounds: &[Playable]) -> Vec<SoundingSpan<'_>> {
    let mut spans = Vec::new();
    let mut start = Rational::ZERO;
    for sound in sounds {
        let place = sound.place();
        let (played, length) = match sound {
            Playable::Held { sound, .. } => (sound.as_ref(), sound.length().unwrap_or(place)),
            other => (other, place),
        };
        spans.push(SoundingSpan { played, start, end: start + length });
        start = start + place;
    }
    spans
}

/// A clip's sounds with each note that has no place yet at the string and fret that a hand plays it at, along the clip,
/// among the notes that have one.
fn placed_by(hand: &FrettingHand, mut sounds: Vec<Playable>) -> Vec<Playable> {
    let mut notes = Vec::new();
    for SoundingSpan { played, start, end } in spans_of(&sounds) {
        let to_place = |note: NoteSound| {
            let (pitch, marks) = (note.midi, note.marks);
            NoteToPlace { start, end, written: start, pitch, marks, stays: None }
        };
        notes.extend(notes_of(played).into_iter().map(to_place));
    }
    hand.place_notes(&mut notes);
    let written = sounds.iter_mut().flat_map(notes_in);
    for (note, placed) in written.zip(notes) {
        note.marks = placed.marks;
    }
    sounds
}

/// The notes of a position's note or chord, to change.
fn notes_in(sound: &mut Playable) -> &mut [NoteSound] {
    match sound {
        Playable::Note(note) => std::slice::from_mut(note),
        Playable::Chord { notes, .. } => notes,
        Playable::Held { sound, .. } => notes_in(sound),
        Playable::Rest(_) | Playable::Phrase { .. } => &mut [],
    }
}

/// The single notes among a clip's sounds that the hand plays on a string, each with its string and its time.
fn fretted_notes_of(spans: &[SoundingSpan<'_>]) -> Vec<FrettedSpan> {
    let fretted = |span: &SoundingSpan<'_>| match span.played {
        Playable::Note(note) => {
            let string = note.marks.style.place?.lane();
            Some(FrettedSpan { string, start: span.start, end: span.end })
        }
        _ => None,
    };
    spans.iter().filter_map(fretted).collect()
}

/// The notes of a stroke but those on a string that a single note sounds on at the stroke's time.
fn free_strings(
    strings: Vec<NoteSound>,
    single_notes: &[FrettedSpan],
    time: Rational,
) -> Vec<NoteSound> {
    let sounds_then = |span: &&FrettedSpan| span.start <= time && time < span.end;
    let taken: Vec<usize> =
        single_notes.iter().filter(sounds_then).map(|span| span.string).collect();
    let is_free = |note: &NoteSound| {
        !note.marks.style.place.is_some_and(|place| taken.contains(&place.lane()))
    };
    strings.into_iter().filter(is_free).collect()
}

fn pitches_of(played: &Playable) -> Vec<i64> {
    let mut pitches: Vec<i64> = notes_of(played).iter().map(|note| note.midi).collect();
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
/// of the clip's chords and are strummed in the rests of a clip that has none, or the clip's own where it names none.
pub(crate) struct ChordedGuitar {
    pub(crate) guitar: Guitar,
    pub(crate) chords: Option<ChordSource>,
}

impl ChordedGuitar {
    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        match &self.chords {
            Some(chords) => self.guitar.generate(&self.chorded(clip, chords)?),
            None => self.guitar.generate(clip),
        }
    }

    /// A clip over the chords another track plays under it: each of its chords as the chord heard there, its single notes
    /// as they are written, and, where it has no chord, the chord heard wherever nothing is written while that chord is
    /// down, from the next cell of the bar after a note of its own.
    fn chorded(&self, clip: &Clip, chords: &ChordSource) -> Rendered<Clip> {
        let mut parts = Vec::new();
        for ClipPart { event, role } in clip_parts(clip, self.guitar.cell, Some(chords))? {
            match role {
                PartRole::Chord => parts.extend(pieces_of(&event, chords, chord_in_roles)?),
                PartRole::Filled => parts.extend(self.filled(&event, chords)?),
                PartRole::AsWritten | PartRole::RestOfBeat | PartRole::Rest => parts.push(event),
            }
        }
        let sounds = parts.iter().flat_map(ClipEvent::sounds).collect();
        Ok(Clip { sounds, ..clip.clone() })
    }

    /// A stretch with nothing written as the chords heard under it, whole, each root nearest the first note of the track
    /// they are heard on; what is left of a chord after a note of the clip is played only where a stroke of the bar
    /// falls on it.
    fn filled(&self, stretch: &ClipEvent, chords: &ChordSource) -> Rendered<Vec<ClipEvent>> {
        let Some(first) = chords.first_note() else {
            return Ok(vec![ClipEvent::rest(stretch.start, stretch.place)]);
        };
        let around = ClipEvent::struck(stretch.start, stretch.place, Playable::Note(first));
        let mut pieces = pieces_of(&around, chords, whole_chord)?;
        if let Some(piece) = pieces.first_mut() {
            let (start, place) = (piece.start, piece.place);
            if !chords.is_struck_at(start) && !self.guitar.can_strike_between(start, start + place)
            {
                *piece = ClipEvent::rest(start, place);
            }
        }
        Ok(pieces)
    }
}

/// The pitches that a part plays of a chord heard, from the part's notes and the pitch of the chord's root.
type PitchesOf = fn(&[NoteSound], &HeardChord, i64) -> Vec<i64>;

/// A part cut where the chord heard changes under it, each piece the pitches it plays of the chord heard there.
fn pieces_of(
    part: &ClipEvent,
    chords: &ChordSource,
    pitches: PitchesOf,
) -> Rendered<Vec<ClipEvent>> {
    let end = part.start + part.place;
    let mut pieces = Vec::new();
    let mut start = part.start;
    while start < end {
        let change = chords.chord_after(start).map_or(end, |(time, _)| time.min(end));
        let sound = match chords.chord_at(start) {
            Some(chord) => over_chord(&part.notes(), chord, pitches)?,
            None => part.sound.clone(),
        };
        pieces.push(ClipEvent::struck(start, change - start, lasting(&sound, change - start)));
        start = change;
    }
    Ok(pieces)
}

/// Notes played over a chord heard, its root placed nearest the lowest of them, each as loud as that note.
fn over_chord(written: &[NoteSound], chord: &HeardChord, pitches: PitchesOf) -> Rendered<Playable> {
    let Some(lowest) = written.iter().min_by_key(|note| note.midi) else {
        return Ok(Playable::chord(Vec::new()));
    };
    let pitches = pitches(written, chord, nearest(chord.0, lowest.midi));
    let notes = pitches.iter().map(|pitch| moved(lowest, *pitch));
    Ok(Playable::chord(notes.collect::<Rendered<Vec<NoteSound>>>()?))
}

/// Each note of a written chord moved to the heard chord's note of the same role, so that a power chord stays a power
/// chord.
fn chord_in_roles(written: &[NoteSound], chord: &HeardChord, base: i64) -> Vec<i64> {
    let lowest = written.iter().map(|note| note.midi).min().unwrap_or(base);
    written.iter().map(|note| pitch_in_role(note.midi - lowest, chord, base)).collect()
}

/// Every note of a heard chord, upward from its root.
fn whole_chord(_: &[NoteSound], (root, classes): &HeardChord, base: i64) -> Vec<i64> {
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
