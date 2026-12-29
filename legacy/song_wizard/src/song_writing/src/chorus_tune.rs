// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's one main tune, the section that carries its hook (WIZ-59.42 to WIZ-59.46, WIZ-59.52): written once, eight
//! bars of four lines, by the subgenre's melody method. In a song with a chorus it is the chorus, to a structure drawn
//! from the subgenre's chorus structures, the arriving structures alone when a pre-chorus leads into the chorus; in a
//! verse and refrain it is the verse, ending on its refrain, to a structure drawn from the subgenre's refrain
//! structures. Each section of its part lays the tune over its own length: eight bars as written, sixteen as the eight
//! twice with the first time's last line ending partly resolved, four as its first two lines with the second resolved.
//! A song of another type has none.

use llamatron_core::editing::described::HasSettings;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;

use crate::chart::SectionKind;
use crate::choices::composition::{
    Composition, TuneNode, CHORUS_STRUCTURE, MELODY_METHOD, VERSE_STRUCTURE,
};
use crate::chorus_methods::lines::{end, moved, Ending, LINES, LINE_BARS, LINE_TICKS};
use crate::chorus_methods::operations::LineOperation;
use crate::chorus_methods::phrase_structures::{
    written_chorus_on, written_hook, ChorusInputs, ComposedChorus, PhraseStructure,
};
use crate::chorus_methods::twelve_bar::{twelve_bar_tune, TwelveBarInputs, TWELVE_BARS};
use crate::chorus_methods::writer::Writer;
use crate::chorus_methods::MelodyMethod;
use crate::constants::draw_sources::DrawSource;
use crate::contrast::Strength;
use crate::draws::SeededPicks;
use crate::riff::Riff;
use crate::section_tune::{SectionTune, TunePlan};
use crate::song_type::{PresetGroup, SongType};
use crate::subgenre::{Subgenre, TICKS_IN_A_BAR};

/// The bars of the chorus tune as written: four lines of two bars.
pub const CHORUS_TUNE_BARS: usize = LINES * LINE_BARS;
/// The structures of a chorus that arrives after a pre-chorus, landing at once and staying (Nobile).
const ARRIVING_STRUCTURES: [PhraseStructure; 2] = [PhraseStructure::Aaab, PhraseStructure::Aaaa];
/// The lines of a four-bar chorus: the hook and its restatement.
const SHORT_CHORUS_LINES: usize = 2;

/// Whether a pre-chorus leads into the chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChorusLeadIn {
    AfterPreChorus,
    FromTheVerse,
}

impl ChorusLeadIn {
    /// The kind of section that follows a verse on the way to the chorus.
    pub(crate) fn after_verse(self) -> SectionKind {
        match self {
            ChorusLeadIn::AfterPreChorus => SectionKind::PreChorus,
            ChorusLeadIn::FromTheVerse => SectionKind::Chorus,
        }
    }
}

/// The song's main tune.
pub type ChorusTune = SectionTune<ChorusPlan>;

/// What the main tune is written to: the part it is laid over, its structure, its bars (eight, or twelve in a
/// twelve-bar), and its hook line placed from the line's start. A twelve-bar's structure is the statement, restatement,
/// departure, return that its form stands in for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChorusPlan {
    pub part: SectionKind,
    pub structure: PhraseStructure,
    pub bars: usize,
    pub hook: Vec<TuneNote>,
    /// The answering instrument's answers in the room the tune leaves, where its form leaves room.
    pub(crate) answers: Vec<TuneNote>,
    /// The operation that made each line from another, where one did and the wizard wrote the line.
    pub operations: [Option<LineOperation>; LINES],
}

/// What the main tune is written from: the subgenre and the Composition tab's choices, the song's type and scale, the
/// chords of its part over its eight bars, and how the chorus is reached.
pub(crate) struct MainTuneInputs<'a> {
    pub(crate) subgenre: &'static Subgenre,
    pub(crate) composition: &'a Composition,
    pub(crate) song_type: SongType,
    pub(crate) scale: KeyScale,
    pub(crate) chords: &'a [Numeral],
    pub(crate) arrival: ChorusLeadIn,
    /// How much of the chorus's hook is long notes, as the song's contrast says.
    pub(crate) sustained_notes: Strength,
}

/// The part a song's main tune is laid over: the chorus where it has one, is a twelve-bar, or is a groove whose chant is
/// its chorus; the verse where it has a refrain.
pub(crate) fn main_tune_part(song_type: SongType) -> Option<SectionKind> {
    if song_type.has_refrain() {
        return Some(SectionKind::Verse);
    }
    let has_chorus_tune =
        song_type.reads(PresetGroup::Chorus) || song_type.reads(PresetGroup::TwelveBar);
    has_chorus_tune.then_some(SectionKind::Chorus)
}

/// The bars of a song's main tune as written: twelve for a twelve-bar, eight otherwise.
pub(crate) fn main_tune_bars(song_type: SongType) -> usize {
    if song_type == SongType::TwelveBar {
        TWELVE_BARS
    } else {
        CHORUS_TUNE_BARS
    }
}

/// The song's main tune, where its type has a chorus or a refrain.
/// The hook is drawn in the hook's take, or written by hand; the other lines in the take of the main tune's own
/// node (the chorus, or the verse that carries a refrain), or written by hand.
pub(crate) fn written_chorus_tune(
    frame: &MainTuneInputs<'_>,
    draws: &SeededPicks,
) -> Option<ChorusTune> {
    let part = main_tune_part(frame.song_type)?;
    let composition = frame.composition;
    let mut generator = draws.for_take(DrawSource::CHORUS_TUNE, composition.take(TuneNode::Hook));
    let writer = melody_method(frame.subgenre, composition).writer(frame.scale, &mut generator);
    if frame.song_type == SongType::TwelveBar {
        return twelve_bar_main_tune(frame, writer.as_ref(), &mut generator);
    }
    let structure = structure_of(frame, part, &mut draws.from(DrawSource::MAIN_STRUCTURE))?;
    let request = ChorusInputs::new(frame.chords, writer.as_ref(), structure)
        .with_sustained_notes(frame.sustained_notes);
    let hook = match composition.by_hand(TuneNode::Hook) {
        Some(notes) => notes.to_vec(),
        None => written_hook(&request, &mut generator),
    };
    let node = own_node(part);
    let mut lines = draws.for_take(DrawSource::CHORUS_LINES, composition.take(node));
    let written = match composition.by_hand(node) {
        Some(notes) => ComposedChorus::by_hand(notes),
        None => written_chorus_on(&request, hook, &mut lines),
    };
    Some(ChorusTune::of(part, structure, written))
}

/// The melody method a song's tunes are written by: the person's choice, else the subgenre's.
pub(crate) fn melody_method(subgenre: &Subgenre, composition: &Composition) -> MelodyMethod {
    composition.own(&MELODY_METHOD).unwrap_or(subgenre.melody_method)
}

/// The Composition tab's node a main tune of a part is: the chorus, or the verse that carries a refrain.
fn own_node(part: SectionKind) -> TuneNode {
    if part == SectionKind::Verse {
        TuneNode::Verse
    } else {
        TuneNode::Chorus
    }
}

impl ChorusTune {
    /// An eight-bar main tune of a part, written to a structure, its hook line taken from where the structure puts it.
    fn of(part: SectionKind, structure: PhraseStructure, written: ComposedChorus) -> ChorusTune {
        let plan = ChorusPlan {
            part,
            structure,
            bars: CHORUS_TUNE_BARS,
            hook: line_of(&written.notes, structure.hook_line()),
            answers: Vec::new(),
            operations: written.operations,
        };
        ChorusTune { plan, notes: written.notes }
    }
}

/// A twelve-bar song's main tune, in a form drawn from the subgenre's; None where its chorus is not twelve bars.
fn twelve_bar_main_tune(
    frame: &MainTuneInputs<'_>,
    writer: &dyn Writer,
    generator: &mut MersenneTwister,
) -> Option<ChorusTune> {
    if frame.chords.len() != TWELVE_BARS {
        return None;
    }
    let request = TwelveBarInputs {
        writer,
        chords: frame.chords,
        form: *frame.subgenre.by_type.twelve_bar_forms.as_ref()?.draw(generator),
    };
    let tune = twelve_bar_tune(&request, generator);
    let plan = ChorusPlan {
        part: SectionKind::Chorus,
        structure: PhraseStructure::Aaba,
        bars: TWELVE_BARS,
        hook: tune.hook,
        answers: tune.answers,
        operations: [None; LINES],
    };
    Some(ChorusTune { plan, notes: tune.notes })
}

/// The main tune's structure: a verse's drawn from the subgenre's refrain structures; a chorus's from its chorus
/// structures, the arriving ones alone after a pre-chorus, and hook every line where the subgenre offers none of those;
/// None where the subgenre writes no such tune.
fn structure_of(
    frame: &MainTuneInputs<'_>,
    part: SectionKind,
    generator: &mut MersenneTwister,
) -> Option<PhraseStructure> {
    let chosen = match part {
        SectionKind::Verse => frame.composition.own(&VERSE_STRUCTURE),
        _ => frame.composition.own(&CHORUS_STRUCTURE),
    };
    if chosen.is_some() {
        return chosen;
    }
    let presets = &frame.subgenre.by_type;
    if part == SectionKind::Verse {
        return presets.refrain_structures.as_ref().map(|structures| *structures.draw(generator));
    }
    let structures = &presets.chorus.as_ref()?.structures;
    if frame.arrival == ChorusLeadIn::FromTheVerse {
        return Some(*structures.draw(generator));
    }
    let arriving = |structure: &PhraseStructure| ARRIVING_STRUCTURES.contains(structure);
    let drawn = structures.draw_among(arriving, generator);
    Some(drawn.copied().unwrap_or(PhraseStructure::Aaaa))
}

/// One line of the tune, its notes placed from the line's start.
fn line_of(notes: &[TuneNote], line: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start / LINE_TICKS == line)
        .map(|note| TuneNote { start: note.start - line * LINE_TICKS, ..*note })
        .collect()
}

impl TunePlan for ChorusPlan {
    /// As many statements as fill the section, every one but the last ending partly resolved; four bars as the first
    /// two lines.
    fn over_bars(&self, notes: &[TuneNote], bars: usize) -> Option<Vec<TuneNote>> {
        if bars == SHORT_CHORUS_LINES * LINE_BARS && self.bars == CHORUS_TUNE_BARS {
            return Some(first_lines(notes));
        }
        if !bars.is_multiple_of(self.bars) {
            return None;
        }
        let last = (bars / self.bars).checked_sub(1)?;
        let leading = (0..last).flat_map(|time| self.stated_again(notes, time));
        Some(leading.chain(moved(notes, last * self.bars * TICKS_IN_A_BAR, 0)).collect())
    }
}

impl ChorusPlan {
    /// Whether the tune is a chorus of four lines, which a verse is written against.
    pub fn is_four_line_chorus(&self) -> bool {
        self.part == SectionKind::Chorus && self.bars == CHORUS_TUNE_BARS
    }

    /// A statement of the tune that another follows, placed after those before it: eight bars end partly resolved.
    fn stated_again(&self, notes: &[TuneNote], time: usize) -> Vec<TuneNote> {
        let mut stated = moved(notes, time * self.bars * TICKS_IN_A_BAR, 0);
        if self.bars == CHORUS_TUNE_BARS {
            end(&mut stated, Ending::PartlyResolved);
        }
        stated
    }
}

/// The tune's first two lines, the second ending resolved.
fn first_lines(notes: &[TuneNote]) -> Vec<TuneNote> {
    let in_them = |note: &&TuneNote| note.start / LINE_TICKS < SHORT_CHORUS_LINES;
    let mut first: Vec<TuneNote> = notes.iter().filter(in_them).copied().collect();
    end(&mut first, Ending::Resolved);
    first
}

impl ChorusTune {
    /// The tune with its notes that would land on a riff's hits moved into the riff's gaps, its hook as well; itself
    /// where there is no riff.
    pub(crate) fn in_gaps_of(self, riff: Option<&Riff>) -> ChorusTune {
        let Some(riff) = riff else {
            return self;
        };
        let hook = riff.tune_in_gaps(&self.plan.hook);
        ChorusTune { notes: riff.tune_in_gaps(&self.notes), plan: ChorusPlan { hook, ..self.plan } }
    }

    /// The answers laid over a section of some bars, a statement for each statement of the tune; none where the
    /// length is not one the tune is laid over.
    pub(crate) fn answers_over_bars(&self, bars: usize) -> Vec<TuneNote> {
        let plan = &self.plan;
        if plan.answers.is_empty() || !bars.is_multiple_of(plan.bars) {
            return Vec::new();
        }
        (0..bars / plan.bars)
            .flat_map(|time| moved(&plan.answers, time * plan.bars * TICKS_IN_A_BAR, 0))
            .collect()
    }
}
