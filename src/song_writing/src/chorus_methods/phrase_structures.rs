// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The phrase structures of a chorus: what each of its four lines is and how it ends (Caplin, *Classical Form*; Nobile,
//! *Form as Harmony in Rock Music*; Summach 2011; Everett, *The Foundations of Rock*). A line is the hook, a line made
//! from the hook by an operation, the writer's answer, a departure, or a closing phrase. The structure sets the
//! endings, so that the chorus closes on its last line only. The three-line blues is not among them: its four-bar lines
//! need a frame of their own.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;
use llamatron_strings::labels;
use llamatron_strings::utils::pairs::lookup;

use crate::chorus_methods::chord_lock::{long_notes_off_chords, ChordLock};
use crate::chorus_methods::lines::{chorus_of, end, home_step, line_chords, Ending, LINES};
use crate::chorus_methods::operations::{LineOperation, OperationInputs};
use crate::chorus_methods::writer::{rhythm_of, NewLineInputs, Writer};
use crate::constants::wizard::PhraseStructureWord;
use crate::contrast::Strength;
use crate::subgenre::TICKS_IN_A_BAR;

/// The closing figures, each its steps from the home note: 3 2 1; 2 1; 5 3 2 1; 5 and 6 below, then 1; and the
/// dropping third, 3 1.
const CLOSES: [&[i64]; 5] = [&[2, 1, 0], &[1, 0], &[4, 2, 1, 0], &[-3, -2, 0], &[2, 0]];
const HOME_DEGREE: i64 = 1;
/// The scale steps of an octave.
const OCTAVE_STEPS: i64 = 7;
/// A line higher than the hook starts this many scale steps above it: a third.
const HIGHER_BY: i64 = 2;
/// The operations the structures offer for a line that restates the hook, one drawn.
const RESTATEMENTS: [LineOperation; 3] =
    [LineOperation::Repeated, LineOperation::Transposed, LineOperation::SameNotes];
const RETURNS: [LineOperation; 2] = [LineOperation::Repeated, LineOperation::HigherPeak];
const LAST_HOOKS: [LineOperation; 2] = [LineOperation::Repeated, LineOperation::NewSecondBar];
const CLIMBS: [LineOperation; 2] = [LineOperation::TransposedUp, LineOperation::ShortenedAndRising];

/// What one line of a structure is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineRole {
    /// The hook itself.
    Hook,
    /// The hook, made into this line by one of these operations, drawn.
    BasedOnHook(&'static [LineOperation]),
    /// The writer's answer to the hook.
    Answer,
    /// The answer again, its ending changed.
    AnswerRepeated,
    /// The answer, made into this line by one of these operations, drawn.
    BasedOnAnswer(&'static [LineOperation]),
    /// The hook's rhythm with new notes, starting a third higher.
    Higher,
    /// The higher line again, its ending changed.
    HigherRepeated,
    /// Material other than the hook, building toward it.
    Building,
    /// The building line, made into this line by one of these operations, drawn.
    BasedOnBuilding(&'static [LineOperation]),
    /// The hook's first bar said twice.
    Chant,
    /// The chant with a new second bar.
    ChantVaried,
    /// A new first bar and a stock close.
    Closing,
}

impl LineRole {
    /// The name a person sees the line by on the wizard's Composition tab.
    pub fn name(self) -> &'static str {
        match self {
            LineRole::Hook => labels::MSG_WIZARD_LINE_ROLE_HOOK,
            LineRole::BasedOnHook(_) => labels::MSG_WIZARD_LINE_ROLE_BASED_ON_HOOK,
            LineRole::Answer => labels::MSG_WIZARD_LINE_ROLE_ANSWER,
            LineRole::AnswerRepeated => labels::MSG_WIZARD_LINE_ROLE_ANSWER_REPEATED,
            LineRole::BasedOnAnswer(_) => labels::MSG_WIZARD_LINE_ROLE_BASED_ON_ANSWER,
            LineRole::Higher => labels::MSG_WIZARD_LINE_ROLE_HIGHER,
            LineRole::HigherRepeated => labels::MSG_WIZARD_LINE_ROLE_HIGHER_REPEATED,
            LineRole::Building => labels::MSG_WIZARD_LINE_ROLE_BUILDING,
            LineRole::BasedOnBuilding(_) => labels::MSG_WIZARD_LINE_ROLE_BASED_ON_BUILDING,
            LineRole::Chant => labels::MSG_WIZARD_LINE_ROLE_CHANT,
            LineRole::ChantVaried => labels::MSG_WIZARD_LINE_ROLE_CHANT_VARIED,
            LineRole::Closing => labels::MSG_WIZARD_LINE_ROLE_CLOSING,
        }
    }

    /// Whether the line may be the hook unchanged: the hook, or made from it by an operation that may repeat it.
    fn may_say_the_hook(self) -> bool {
        match self {
            LineRole::Hook => true,
            LineRole::BasedOnHook(operations) => {
                operations.contains(&LineOperation::Repeated)
                    || operations.contains(&LineOperation::SameNotes)
            }
            _ => false,
        }
    }

    /// The operations that make this line from the line it is made from, where it is not that line itself.
    fn operations(self) -> Option<&'static [LineOperation]> {
        match self {
            LineRole::BasedOnHook(operations)
            | LineRole::BasedOnAnswer(operations)
            | LineRole::BasedOnBuilding(operations) => Some(operations),
            LineRole::ChantVaried => Some(&[LineOperation::NewSecondBar]),
            _ => None,
        }
    }
}

/// A line of a structure: what it is and how it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureLine {
    pub role: LineRole,
    pub ending: Ending,
}

const fn line(role: LineRole, ending: Ending) -> StructureLine {
    StructureLine { role, ending }
}

/// A structure of a chorus's four lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PhraseStructure {
    Aaba,
    Aaaa,
    Aaab,
    Abab,
    Abac,
    Aabb,
    BuildToHook,
    Chant,
    /// A verse ending on its refrain: an opening line, the opening changed, a departure, the refrain (the hook).
    EndsOnRefrain,
    /// A verse whose second and fourth lines are the refrain.
    AlternatingRefrain,
    /// A verse of a line and its answer, twice, never closing.
    VerseAbab,
    /// A verse of a line and the line again, then another line and that one again, never closing.
    VerseAabb,
    /// A verse of one line said four times, its ending varied the last time: only with a busy band under it.
    VerseAaaaVariedEnding,
}

impl ClosedSet for PhraseStructure {
    const ALL: &'static [PhraseStructure] = &[
        PhraseStructure::Aaba,
        PhraseStructure::Aaaa,
        PhraseStructure::Aaab,
        PhraseStructure::Abab,
        PhraseStructure::Abac,
        PhraseStructure::Aabb,
        PhraseStructure::BuildToHook,
        PhraseStructure::Chant,
        PhraseStructure::EndsOnRefrain,
        PhraseStructure::AlternatingRefrain,
        PhraseStructure::VerseAbab,
        PhraseStructure::VerseAabb,
        PhraseStructure::VerseAaaaVariedEnding,
    ];
    const WORDS: &'static [&'static str] = &[
        PhraseStructureWord::AABA,
        PhraseStructureWord::AAAA,
        PhraseStructureWord::AAAB,
        PhraseStructureWord::ABAB,
        PhraseStructureWord::ABAC,
        PhraseStructureWord::AABB,
        PhraseStructureWord::BUILD_TO_HOOK,
        PhraseStructureWord::CHANT,
        PhraseStructureWord::ENDS_ON_REFRAIN,
        PhraseStructureWord::ALTERNATING_REFRAIN,
        PhraseStructureWord::VERSE_ABAB,
        PhraseStructureWord::VERSE_AABB,
        PhraseStructureWord::VERSE_AAAA_VARIED_ENDING,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each structure's word and the name a person sees it by.
pub(crate) static PHRASE_STRUCTURE_NAMES: &[(&str, &str)] = &[
    (PhraseStructureWord::AABA, labels::MSG_WIZARD_STRUCTURE_AABA),
    (PhraseStructureWord::AAAA, labels::MSG_WIZARD_STRUCTURE_AAAA),
    (PhraseStructureWord::AAAB, labels::MSG_WIZARD_STRUCTURE_AAAB),
    (PhraseStructureWord::ABAB, labels::MSG_WIZARD_STRUCTURE_ABAB),
    (PhraseStructureWord::ABAC, labels::MSG_WIZARD_STRUCTURE_ABAC),
    (PhraseStructureWord::AABB, labels::MSG_WIZARD_STRUCTURE_AABB),
    (PhraseStructureWord::BUILD_TO_HOOK, labels::MSG_WIZARD_STRUCTURE_BUILD_TO_HOOK),
    (PhraseStructureWord::CHANT, labels::MSG_WIZARD_STRUCTURE_CHANT),
    (PhraseStructureWord::ENDS_ON_REFRAIN, labels::MSG_WIZARD_STRUCTURE_ENDS_ON_REFRAIN),
    (PhraseStructureWord::ALTERNATING_REFRAIN, labels::MSG_WIZARD_STRUCTURE_ALTERNATING_REFRAIN),
    (PhraseStructureWord::VERSE_ABAB, labels::MSG_WIZARD_STRUCTURE_ABAB),
    (PhraseStructureWord::VERSE_AABB, labels::MSG_WIZARD_STRUCTURE_AABB),
    (
        PhraseStructureWord::VERSE_AAAA_VARIED_ENDING,
        labels::MSG_WIZARD_STRUCTURE_AAAA_VARIED_ENDING,
    ),
];

/// The structures of a verse that carries the song's refrain.
pub const REFRAIN_STRUCTURES: [PhraseStructure; 2] =
    [PhraseStructure::EndsOnRefrain, PhraseStructure::AlternatingRefrain];

/// The structures of a verse written against its chorus.
pub(crate) const VERSE_STRUCTURES: [PhraseStructure; 3] = [
    PhraseStructure::VerseAbab,
    PhraseStructure::VerseAabb,
    PhraseStructure::VerseAaaaVariedEnding,
];

/// The structures of a chorus.
pub const CHORUS_STRUCTURES: [PhraseStructure; 8] = [
    PhraseStructure::Aaba,
    PhraseStructure::Aaaa,
    PhraseStructure::Aaab,
    PhraseStructure::Abab,
    PhraseStructure::Abac,
    PhraseStructure::Aabb,
    PhraseStructure::BuildToHook,
    PhraseStructure::Chant,
];

/// Each structure's four lines, written as the professor's table gives them.
const AABA: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::BasedOnHook(&RESTATEMENTS), Ending::PartlyResolved),
    line(LineRole::BasedOnHook(&[LineOperation::ShortenedAndRising]), Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::Resolved),
];
const AAAA: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::PartlyResolved),
    line(LineRole::BasedOnHook(&RETURNS), Ending::Unresolved),
    line(LineRole::BasedOnHook(&LAST_HOOKS), Ending::Resolved),
];
const AAAB: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::BasedOnHook(&RESTATEMENTS), Ending::Unresolved),
    line(LineRole::BasedOnHook(&RETURNS), Ending::Unresolved),
    line(LineRole::Closing, Ending::Resolved),
];
const ABAB: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::Answer, Ending::PartlyResolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::Unresolved),
    line(LineRole::AnswerRepeated, Ending::Resolved),
];
const ABAC: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::Answer, Ending::PartlyResolved),
    line(LineRole::BasedOnHook(&RETURNS), Ending::Unresolved),
    line(LineRole::Closing, Ending::Resolved),
];
const AABB: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::PartlyResolved),
    line(LineRole::Higher, Ending::Unresolved),
    line(LineRole::HigherRepeated, Ending::Resolved),
];
const BUILD_TO_HOOK: [StructureLine; LINES] = [
    line(LineRole::Building, Ending::Unresolved),
    line(LineRole::BasedOnBuilding(&[LineOperation::TransposedUp]), Ending::Unresolved),
    line(LineRole::BasedOnBuilding(&CLIMBS), Ending::Unresolved),
    line(LineRole::Hook, Ending::Resolved),
];
const ENDS_ON_REFRAIN: [StructureLine; LINES] = [
    line(LineRole::Answer, Ending::Unresolved),
    line(LineRole::AnswerRepeated, Ending::PartlyResolved),
    line(LineRole::BasedOnAnswer(&[LineOperation::ShortenedAndRising]), Ending::Unresolved),
    line(LineRole::Hook, Ending::Resolved),
];
const ALTERNATING_REFRAIN: [StructureLine; LINES] = [
    line(LineRole::Answer, Ending::Unresolved),
    line(LineRole::Hook, Ending::PartlyResolved),
    line(LineRole::AnswerRepeated, Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::Resolved),
];
const VERSE_ABAB: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::Answer, Ending::PartlyResolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::Unresolved),
    line(LineRole::AnswerRepeated, Ending::Unresolved),
];
const VERSE_AABB: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::PartlyResolved),
    line(LineRole::Answer, Ending::Unresolved),
    line(LineRole::AnswerRepeated, Ending::Unresolved),
];
const VERSE_AAAA_VARIED_ENDING: [StructureLine; LINES] = [
    line(LineRole::Hook, Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::Repeated]), Ending::Unresolved),
    line(LineRole::BasedOnHook(&[LineOperation::NewSecondBar]), Ending::Unresolved),
];
const CHANT: [StructureLine; LINES] = [
    line(LineRole::Chant, Ending::Unresolved),
    line(LineRole::ChantVaried, Ending::Unresolved),
    line(LineRole::Chant, Ending::Unresolved),
    line(LineRole::ChantVaried, Ending::Resolved),
];

impl PhraseStructure {
    /// The name a person sees the structure by.
    pub fn name(self) -> &'static str {
        lookup(PHRASE_STRUCTURE_NAMES, &self.word()).copied().unwrap_or_default()
    }

    /// The structure offered by its word, shown by its name.
    pub(crate) fn offered(self) -> LabeledChoice {
        LabeledChoice::word(self.word(), self.name().to_string())
    }

    /// The structure's four lines.
    pub fn lines(self) -> [StructureLine; LINES] {
        match self {
            PhraseStructure::Aaba => AABA,
            PhraseStructure::Aaaa => AAAA,
            PhraseStructure::Aaab => AAAB,
            PhraseStructure::Abab => ABAB,
            PhraseStructure::Abac => ABAC,
            PhraseStructure::Aabb => AABB,
            PhraseStructure::BuildToHook => BUILD_TO_HOOK,
            PhraseStructure::Chant => CHANT,
            PhraseStructure::EndsOnRefrain => ENDS_ON_REFRAIN,
            PhraseStructure::AlternatingRefrain => ALTERNATING_REFRAIN,
            PhraseStructure::VerseAbab => VERSE_ABAB,
            PhraseStructure::VerseAabb => VERSE_AABB,
            PhraseStructure::VerseAaaaVariedEnding => VERSE_AAAA_VARIED_ENDING,
        }
    }

    /// The lines that may say the hook unchanged: the hook's own, and those made from it by an operation that may leave
    /// it exact.
    fn lines_saying_the_hook(self) -> Vec<usize> {
        self.lines()
            .iter()
            .enumerate()
            .filter(|(_, asked)| asked.role.may_say_the_hook())
            .map(|(place, _)| place)
            .collect()
    }

    /// Whether the structure's lines lock onto their chords, as a chorus's do, or float over them, as a verse's do.
    pub(crate) fn chord_lock(self) -> ChordLock {
        if CHORUS_STRUCTURES.contains(&self) {
            ChordLock::Locked
        } else {
            ChordLock::Floating
        }
    }

    /// The line the hook is first heard in: where its chords are the ones the hook is written over.
    pub fn hook_line(self) -> usize {
        self.lines().iter().position(|asked| asked.role == LineRole::Hook).unwrap_or(0)
    }
}

/// What a chorus is written from: its chords, a bar each, its writer and its structure.
pub struct ChorusInputs<'a> {
    chords: &'a [Numeral],
    writer: &'a dyn Writer,
    structure: PhraseStructure,
    /// How much of the chorus is long notes, where its subgenre says; the hook is chosen to hold them.
    sustained_notes: Option<Strength>,
}

impl<'a> ChorusInputs<'a> {
    pub fn new(
        chords: &'a [Numeral],
        writer: &'a dyn Writer,
        structure: PhraseStructure,
    ) -> ChorusInputs<'a> {
        ChorusInputs { chords, writer, structure, sustained_notes: None }
    }

    /// The request with the chorus's long notes as its subgenre has them.
    pub(crate) fn with_sustained_notes(self, sustained_notes: Strength) -> ChorusInputs<'a> {
        ChorusInputs { sustained_notes: Some(sustained_notes), ..self }
    }
}

impl ChorusInputs<'_> {
    /// How badly a hook's long notes miss their chords: a miss over the hook's own line's chords counts as one over
    /// every line, and a miss over each other line its structure may say it unchanged in counts once.
    fn hook_misses(&self, hook: &[TuneNote]) -> usize {
        let own = self.structure.hook_line();
        let short_of_long_notes =
            self.sustained_notes.map_or(0, |strength| strength.long_notes_short_by(hook) * LINES);
        let at_home = long_notes_off_chords(hook, line_chords(self.chords, own)) * LINES;
        let elsewhere: usize = self
            .structure
            .lines_saying_the_hook()
            .into_iter()
            .filter(|place| *place != own)
            .map(|place| long_notes_off_chords(hook, line_chords(self.chords, place)))
            .sum();
        at_home + elsewhere + short_of_long_notes
    }
}

/// The lines a chorus is built from as they are written: the hook, and the answer, the higher line and the building
/// line once each is first needed.
struct ComposedLines<'a> {
    request: &'a ChorusInputs<'a>,
    hook: Vec<TuneNote>,
    answer: Option<Vec<TuneNote>>,
    higher: Option<Vec<TuneNote>>,
    build: Option<Vec<TuneNote>>,
    operations: [Option<LineOperation>; LINES],
}

/// A chorus as written: its notes, and the operation that made each line from another, where one did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ComposedChorus {
    pub(crate) notes: Vec<TuneNote>,
    pub(crate) operations: [Option<LineOperation>; LINES],
}

impl ComposedChorus {
    /// A chorus a person wrote by hand, no line made by an operation.
    pub(crate) fn by_hand(notes: &[TuneNote]) -> ComposedChorus {
        ComposedChorus { notes: notes.to_vec(), operations: [None; LINES] }
    }
}

/// A chorus written by a writer to a structure.
pub fn written_chorus(
    request: &ChorusInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let hook = written_hook(request, generator);
    written_chorus_on(request, hook, generator).notes
}

/// The hook a writer writes for a structure, over the chords of the line the structure puts it on, ending unresolved.
pub(crate) fn written_hook(
    request: &ChorusInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let chords = line_chords(request.chords, request.structure.hook_line());
    let lock = request.structure.chord_lock();
    let misses = |hook: &[TuneNote]| request.hook_misses(hook);
    let mut hook = lock.drawn(misses, generator, |drawing| request.writer.hook(chords, drawing));
    end(&mut hook, Ending::Unresolved);
    hook
}

/// A chorus written by a writer to a structure on a given hook.
pub(crate) fn written_chorus_on(
    request: &ChorusInputs<'_>,
    hook: Vec<TuneNote>,
    generator: &mut MersenneTwister,
) -> ComposedChorus {
    let mut written = ComposedLines {
        request,
        hook,
        answer: None,
        higher: None,
        build: None,
        operations: [None; LINES],
    };
    let asked = request.structure.lines();
    let lines: [Vec<TuneNote>; LINES] =
        std::array::from_fn(|place| written.line(place, asked[place], generator));
    ComposedChorus { notes: chorus_of(&lines), operations: written.operations }
}

impl ComposedLines<'_> {
    /// One line of the structure, ended as the structure says.
    fn line(
        &mut self,
        place: usize,
        asked: StructureLine,
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        let chords = line_chords(self.request.chords, place);
        let base = self.base_of(asked.role, chords, generator);
        let mut notes = match asked.role.operations() {
            Some(operations) => self.made_by(operations, (place, &base), generator),
            None => base,
        };
        end(&mut notes, asked.ending);
        notes
    }

    /// A line made from another by one of its role's operations, drawn; where the structure locks onto the chords and
    /// the drawn operation leaves a long note off its chord, the role's first other operation that does not, in their
    /// order, else the drawn one. The operation used is kept for the line's place.
    fn made_by(
        &mut self,
        operations: &[LineOperation],
        (place, base): (usize, &[TuneNote]),
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        let chords = line_chords(self.request.chords, place);
        let drawn = *generator.choice(operations);
        let first = (drawn, drawn.line(&self.source(base, chords), generator));
        let floats = self.request.structure.chord_lock() == ChordLock::Floating;
        let (used, line) = if floats || long_notes_off_chords(&first.1, chords) == 0 {
            first
        } else {
            operations
                .iter()
                .filter(|other| **other != drawn)
                .map(|other| (*other, other.line(&self.source(base, chords), generator)))
                .find(|(_, line)| long_notes_off_chords(line, chords) == 0)
                .unwrap_or(first)
        };
        self.operations[place] = Some(used);
        line
    }

    /// The line a role's line is made from: the hook, the answer, the higher line, the building line, the chant, or a
    /// new closing phrase.
    fn base_of(
        &mut self,
        role: LineRole,
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        match role {
            LineRole::Hook | LineRole::BasedOnHook(_) => self.hook.clone(),
            LineRole::Answer | LineRole::AnswerRepeated | LineRole::BasedOnAnswer(_) => {
                self.answer(chords, generator)
            }
            LineRole::Higher | LineRole::HigherRepeated => self.higher(chords, generator),
            LineRole::Building | LineRole::BasedOnBuilding(_) => self.build(chords, generator),
            LineRole::Chant | LineRole::ChantVaried => chanted(&self.hook),
            LineRole::Closing => self.closing(chords, generator),
        }
    }

    /// What an operation works on: a line, its chords, and this chorus's writer.
    fn source<'b>(&'b self, line: &'b [TuneNote], chords: &'b [Numeral]) -> OperationInputs<'b> {
        OperationInputs { hook: line, chords, writer: self.request.writer }
    }

    fn answer(&mut self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        if self.answer.is_none() {
            let lock = self.request.structure.chord_lock();
            let writer = self.request.writer;
            let hook = &self.hook;
            let answer = lock.drawn(
                |line: &[TuneNote]| long_notes_off_chords(line, chords),
                generator,
                |drawing| writer.answer(hook, chords, drawing),
            );
            self.answer = Some(answer);
        }
        self.answer.clone().unwrap_or_default()
    }

    fn higher(&mut self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        if self.higher.is_none() {
            let from = self.hook.first().map_or(0, |note| note.step) + HIGHER_BY;
            let rhythm = rhythm_of(&self.hook);
            let line = NewLineInputs { rhythm: &rhythm, from, chords };
            let lock = self.request.structure.chord_lock();
            let writer = self.request.writer;
            let higher = lock.drawn(
                |line: &[TuneNote]| long_notes_off_chords(line, chords),
                generator,
                |drawing| writer.notes_on(&line, drawing),
            );
            self.higher = Some(higher);
        }
        self.higher.clone().unwrap_or_default()
    }

    fn build(&mut self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        if self.build.is_none() {
            let lock = self.request.structure.chord_lock();
            let writer = self.request.writer;
            let hook = &self.hook;
            let build = lock.drawn(
                |line: &[TuneNote]| long_notes_off_chords(line, chords),
                generator,
                |drawing| writer.answer(hook, chords, drawing),
            );
            self.build = Some(build);
        }
        self.build.clone().unwrap_or_default()
    }

    /// New notes on the hook's rhythm, its last notes replaced by a stock close.
    fn closing(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let from = self.hook.last().map_or(0, |note| note.step);
        let rhythm = rhythm_of(&self.hook);
        let line = NewLineInputs { rhythm: &rhythm, from, chords };
        let writer = self.request.writer;
        let lock = self.request.structure.chord_lock();
        lock.drawn(
            |line: &[TuneNote]| long_notes_off_chords(line, chords),
            generator,
            |drawing| closing_line(writer, &line, drawing),
        )
    }
}

/// New notes on a line's rhythm, their last ones replaced by a stock close, drawn.
fn closing_line(
    writer: &dyn Writer,
    line: &NewLineInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut notes = writer.notes_on(line, generator);
    laid_close(&mut notes, generator.choice(&CLOSES));
    notes
}

/// The hook's first bar said twice: a one-bar cell over and over.
fn chanted(hook: &[TuneNote]) -> Vec<TuneNote> {
    let cell: Vec<TuneNote> =
        hook.iter().filter(|note| note.start < TICKS_IN_A_BAR).copied().collect();
    let mut notes = cell.clone();
    notes.extend(cell.iter().map(|note| TuneNote { start: note.start + TICKS_IN_A_BAR, ..*note }));
    notes
}

/// A stock close laid over a line's last notes in its second bar, in the octave whose first note of the close lies
/// nearest the note before it, so that the line joins its close by step or a short move.
fn laid_close(notes: &mut [TuneNote], close: &[i64]) {
    let tail_first =
        notes.iter().position(|note| note.start >= TICKS_IN_A_BAR).unwrap_or(notes.len());
    let room = (notes.len() - tail_first).min(close.len());
    let first = notes.len() - room;
    let used = &close[close.len() - room..];
    let before = first.checked_sub(1).and_then(|place| notes.get(place)).map(|note| note.step);
    let home = home_near(before, used.first().copied().unwrap_or(0));
    for (note, from_home) in notes[first..].iter_mut().zip(used) {
        note.step = home + from_home;
    }
}

/// The home note, in the octave that puts a step some distance above it nearest a step before it.
fn home_near(before: Option<i64>, above_home: i64) -> i64 {
    let home = home_step(HOME_DEGREE);
    let Some(before) = before else {
        return home;
    };
    [home - OCTAVE_STEPS, home, home + OCTAVE_STEPS]
        .into_iter()
        .min_by_key(|each| (each + above_home - before).abs())
        .unwrap_or(home)
}
