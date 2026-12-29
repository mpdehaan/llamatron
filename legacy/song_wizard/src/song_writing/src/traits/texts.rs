// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person reads of a rhythm: its name, or a drum's bar counted from its own steps as a drummer counts it; how
//! loud its hits are, in words; and a guitar's strokes in their marks.

use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::accompaniment::STYLE;
use llamatron_strings::named;
use llamatron_strings::shown::{joined_in_sentence, listed};
use llamatron_strings::text::fill;
use llamatron_strings::traits::{
    MSG_ALL_BUT, MSG_ALL_GHOST_NOTES, MSG_ALL_LOUD, MSG_ALL_SOFT, MSG_CLAUSE_JOIN, MSG_COUNT_A,
    MSG_COUNT_AND, MSG_COUNT_BEAT, MSG_COUNT_E, MSG_COUNT_EIGHTHS, MSG_COUNT_EVERY_A,
    MSG_COUNT_EVERY_AND, MSG_COUNT_EVERY_BEAT, MSG_COUNT_EVERY_E, MSG_COUNT_ON_DRUM,
    MSG_COUNT_SILENT, MSG_COUNT_SIXTEENTHS, MSG_COUNT_TRIPLETS, MSG_COUNT_TWO_BARS,
    MSG_ONE_IS_A_GHOST_NOTE, MSG_ONE_IS_LOUD, MSG_ONE_IS_SOFT, MSG_SOME_ARE_GHOST_NOTES,
    MSG_SOME_ARE_LOUD, MSG_SOME_ARE_SOFT, MSG_STROKES_AND_HEARD, MSG_STRUM_SHOWN,
    MSG_TRAIT_OPEN_HI_HAT,
};

use crate::drums::{DrumPart, KitPieceKind};
use crate::touch::Touch;
use crate::traits::rhythm::{Rhythm, RhythmContent, Strum};
use crate::traits::Trait;

/// The beats of a bar in four.
const BEATS_IN_A_BAR: usize = 4;

/// One kind of place in a beat: how one of them is counted, and how all four of a bar are said at once.
struct PlaceInBeat {
    one: &'static str,
    every: &'static str,
}

const ON_THE_BEAT: PlaceInBeat = PlaceInBeat { one: MSG_COUNT_BEAT, every: MSG_COUNT_EVERY_BEAT };
const ON_THE_E: PlaceInBeat = PlaceInBeat { one: MSG_COUNT_E, every: MSG_COUNT_EVERY_E };
const ON_THE_AND: PlaceInBeat = PlaceInBeat { one: MSG_COUNT_AND, every: MSG_COUNT_EVERY_AND };
const ON_THE_A: PlaceInBeat = PlaceInBeat { one: MSG_COUNT_A, every: MSG_COUNT_EVERY_A };

/// How a bar's steps are counted: the places of a beat in order, and the word for a bar struck on every step.
struct BarCount {
    places: &'static [PlaceInBeat],
    every_step: &'static str,
}

const EIGHTHS: BarCount =
    BarCount { places: &[ON_THE_BEAT, ON_THE_AND], every_step: MSG_COUNT_EIGHTHS };
const TRIPLETS: BarCount =
    BarCount { places: &[ON_THE_BEAT, ON_THE_AND, ON_THE_A], every_step: MSG_COUNT_TRIPLETS };
const SIXTEENTHS: BarCount = BarCount {
    places: &[ON_THE_BEAT, ON_THE_E, ON_THE_AND, ON_THE_A],
    every_step: MSG_COUNT_SIXTEENTHS,
};
const BAR_COUNTS: [BarCount; 3] = [EIGHTHS, TRIPLETS, SIXTEENTHS];

/// How one touch other than a plain one is said: of one hit, of several, and of every hit of the bar.
struct TouchWords {
    touch: Touch,
    one: &'static str,
    several: &'static str,
    all: &'static str,
}

const TOUCH_WORDS: [TouchWords; 3] = [
    TouchWords {
        touch: Touch::Accent,
        one: MSG_ONE_IS_LOUD,
        several: MSG_SOME_ARE_LOUD,
        all: MSG_ALL_LOUD,
    },
    TouchWords {
        touch: Touch::Soft,
        one: MSG_ONE_IS_SOFT,
        several: MSG_SOME_ARE_SOFT,
        all: MSG_ALL_SOFT,
    },
    TouchWords {
        touch: Touch::Ghost,
        one: MSG_ONE_IS_A_GHOST_NOTE,
        several: MSG_SOME_ARE_GHOST_NOTES,
        all: MSG_ALL_GHOST_NOTES,
    },
];

/// A drum's bar being said in words, a touch or a rest to a step.
struct CountedBar(Vec<Option<Touch>>);

impl CountedBar {
    /// How the bar's steps are counted, by how many a beat has.
    fn count(&self) -> &'static BarCount {
        let steps = self.0.len() / BEATS_IN_A_BAR;
        BAR_COUNTS.iter().find(|count| count.places.len() == steps).unwrap_or(&BAR_COUNTS[0])
    }

    /// The steps some touches strike.
    fn steps(&self, is_told: impl Fn(Touch) -> bool) -> Vec<usize> {
        (0..self.0.len()).filter(|step| self.0[*step].is_some_and(&is_told)).collect()
    }

    /// Some steps as a drummer counts them: every beat by its word, each other step by its own count, then every other
    /// kind of place struck in all four beats by its word.
    fn counted(&self, steps: &[usize]) -> Vec<String> {
        let places = self.count().places;
        let is_whole = |place: usize| {
            (0..BEATS_IN_A_BAR).all(|beat| steps.contains(&(beat * places.len() + place)))
        };
        let whole = |range: &[usize]| -> Vec<String> {
            let whole = range.iter().filter(|place| is_whole(**place));
            whole.map(|place| places[*place].every.to_string()).collect()
        };
        let one = |step: &usize| {
            let beat = step / places.len() + 1;
            named(places[step % places.len()].one, &[(fill::NUMBER, beat.into())])
        };
        let singles = steps.iter().filter(|step| !is_whole(*step % places.len())).map(one);
        let offbeats: Vec<usize> = (1..places.len()).collect();
        whole(&[0]).into_iter().chain(singles).chain(whole(&offbeats)).collect()
    }

    /// Where the drum hits.
    fn text(&self) -> String {
        let hits = self.steps(|_| true);
        if hits.is_empty() {
            return MSG_COUNT_SILENT.to_string();
        }
        if hits.len() == self.0.len() {
            return self.count().every_step.to_string();
        }
        listed(&self.counted(&hits))
    }

    /// Which hits one touch strikes, in words.
    fn clause(&self, words: &TouchWords) -> String {
        let steps = self.steps(|touch| touch == words.touch);
        let template = if steps.len() == 1 { words.one } else { words.several };
        let which = joined_in_sentence(&self.counted(&steps));
        named(template, &[(fill::WHAT, which.as_str().into())])
    }

    /// The bar's one touch said of every hit, the plain hits as exceptions; None where it has several touches.
    fn sweeping_clause(&self, told: &[&TouchWords]) -> Option<String> {
        let [words] = told else { return None };
        let plain = self.steps(|touch| touch == Touch::Plain);
        if plain.is_empty() {
            return Some(words.all.to_string());
        }
        let others = joined_in_sentence(&self.counted(&plain));
        let slots = [(fill::WHAT, words.all.into()), (fill::OTHER, others.as_str().into())];
        Some(named(MSG_ALL_BUT, &slots))
    }

    /// Which hits are loud, soft or ghost notes, in the shorter of two true sentences; empty where all are plain.
    fn loudness(&self) -> String {
        let is_struck = |words: &&TouchWords| !self.steps(|touch| touch == words.touch).is_empty();
        let told: Vec<&TouchWords> = TOUCH_WORDS.iter().filter(is_struck).collect();
        let clauses: Vec<String> = told.iter().map(|words| self.clause(words)).collect();
        let each = clauses.join(MSG_CLAUSE_JOIN);
        let sweeping = self.sweeping_clause(&told);
        sweeping.filter(|sweeping| sweeping.len() < each.len()).unwrap_or(each)
    }
}

/// A piece of the kit as a person reads it before a bar of it; None for one no rhythm needs told apart.
fn piece_name(piece: KitPieceKind) -> Option<&'static str> {
    (piece == KitPieceKind::OpenHat).then_some(MSG_TRAIT_OPEN_HI_HAT)
}

/// A strum's two numbers.
fn strum_text(strum: Strum) -> String {
    let numbers = [(fill::NUMBER, strum.spread.into()), (fill::AMOUNT, strum.loose_timing.into())];
    named(MSG_STRUM_SHOWN, &numbers)
}

/// A Style of the Accompaniment by the name its page shows.
fn style_text(style: AccompanimentStyle) -> String {
    let named = match STYLE.kind().offered() {
        KindValues::Listed(choices) => choices,
        _ => Vec::new(),
    };
    let value = STYLE.kind().to_plain(&style);
    let choice = named.into_iter().find(|choice| choice.value == value);
    choice.map_or_else(|| style.word().to_string(), |choice| choice.label)
}

impl DrumPart {
    /// The bar counted, a second bar with the strokes added to it after a bar line.
    fn text(&self) -> String {
        let first = CountedBar(self.bar.to_vec());
        let Some(added) = self.added else { return first.text() };
        let both = self.bar.iter().zip(added).map(|(own, added)| added.or(*own));
        let second = CountedBar(both.collect());
        let slots = [(fill::FIRST, first.text().into()), (fill::LAST, second.text().into())];
        named(MSG_COUNT_TWO_BARS, &slots)
    }
}

impl Rhythm {
    /// What a person reads of it on the page: its name, its Style's, a strum's numbers or a drum's bar counted; empty
    /// for one that has none, its trait's only rhythm.
    pub fn text(&self) -> String {
        if let Some(name) = self.name {
            return name.to_string();
        }
        match self.played {
            RhythmContent::Drum(part) => self.drum_text(part),
            RhythmContent::Percussion(pieces) => {
                let counted = pieces.iter().map(|(_, bar)| CountedBar(bar.to_vec()).text());
                listed(&counted.collect::<Vec<String>>())
            }
            RhythmContent::Line(_, Some(style)) => style_text(style),
            RhythmContent::Strum(strum) => strum_text(strum),
            _ => String::new(),
        }
    }

    /// A drum's bar counted, the drum said first where it is another than its trait's first rhythm is of.
    fn drum_text(&self, part: DrumPart) -> String {
        let first = self.of.rhythms().next().map(|rhythm| rhythm.drum_part().piece);
        let drum = piece_name(part.piece).filter(|_| first != Some(part.piece));
        match drum {
            Some(drum) => {
                let slots = [(fill::DRUM, drum.into()), (fill::WHAT, part.text().into())];
                named(MSG_COUNT_ON_DRUM, &slots)
            }
            None => part.text(),
        }
    }

    /// How loud a drum's hits are, in words; empty where every hit is plain, and for any other rhythm.
    pub fn loudness(&self) -> String {
        match self.played {
            RhythmContent::Drum(part) => CountedBar(part.bar.to_vec()).loudness(),
            RhythmContent::Percussion([(_, bar)]) => CountedBar(bar.to_vec()).loudness(),
            _ => String::new(),
        }
    }

    /// A guitar's strokes in the marks the Accompaniment's page shows them by; empty for any other rhythm.
    pub fn stroke_marks(&self) -> String {
        let strokes = self.strokes().unwrap_or_default();
        strokes
            .iter()
            .filter_map(|word| GuitarStroke::from_word(word))
            .map(GuitarStroke::mark)
            .collect()
    }
}

impl Trait {
    /// The name a person sees; its key for one that no list offers.
    pub fn label(&self) -> &'static str {
        self.offered.as_ref().map_or(self.key, |offered| offered.label)
    }

    /// What its list says of it at its foot: the strokes of a guitar's only bar, and what one hears.
    pub(crate) fn heard_text(&'static self) -> String {
        let heard = self.offered.as_ref().and_then(|offered| offered.heard).unwrap_or_default();
        let mut rhythms = self.rhythms();
        let strokes = rhythms.next().map(Rhythm::stroke_marks).unwrap_or_default();
        if strokes.is_empty() || rhythms.next().is_some() {
            return heard.to_string();
        }
        let slots = [(fill::STROKE, strokes.as_str().into()), (fill::WHAT, heard.into())];
        named(MSG_STROKES_AND_HEARD, &slots)
    }
}
