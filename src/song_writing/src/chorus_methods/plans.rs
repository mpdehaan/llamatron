// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The line plans of a chorus: what each of its four lines is and how it ends (Caplin, *Classical Form*; Nobile, *Form
//! as Harmony in Rock Music*; Summach 2011; Everett, *The Foundations of Rock*). A line is the hook, a line made from the
//! hook by an operation, the writer's answer, a departure, or a closing line. The plan sets the endings, so that the
//! chorus closes on its last line only. The three-line blues is not among them: its four-bar lines need a frame of
//! their own.

use llamatron_core::editing::allowed::LabeledChoice;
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
use crate::constants::wizard::LinePlanWord;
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
/// The operations the plans offer for a line that restates the hook, one drawn.
const RESTATEMENTS: [LineOperation; 3] =
    [LineOperation::Exact, LineOperation::Sequence, LineOperation::StayPut];
const RETURNS: [LineOperation; 2] = [LineOperation::Exact, LineOperation::PeakLift];
const LAST_HOOKS: [LineOperation; 2] = [LineOperation::Exact, LineOperation::HeadKeptNewTail];
const CLIMBS: [LineOperation; 2] = [LineOperation::SequenceUp, LineOperation::CutShortAndRepeated];

/// What one line of a plan is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineRole {
    /// The hook itself.
    Hook,
    /// The hook, made into this line by one of these operations, drawn.
    FromHook(&'static [LineOperation]),
    /// The writer's answer to the hook.
    Answer,
    /// The answer again, its ending changed.
    AnswerAgain,
    /// The answer, made into this line by one of these operations, drawn.
    FromAnswer(&'static [LineOperation]),
    /// The hook's rhythm with new notes, starting a third higher.
    Higher,
    /// The higher line again, its ending changed.
    HigherAgain,
    /// Material other than the hook, building toward it.
    Build,
    /// The building line, made into this line by one of these operations, drawn.
    FromBuild(&'static [LineOperation]),
    /// The hook's first bar said twice.
    Chant,
    /// The chant with a new second bar.
    ChantTurned,
    /// A new first bar and a stock close.
    Closing,
}

impl LineRole {
    /// The name a person sees the line by on the wizard's Composition tab.
    pub fn name(self) -> &'static str {
        match self {
            LineRole::Hook => labels::MSG_WIZARD_ROLE_HOOK,
            LineRole::FromHook(_) => labels::MSG_WIZARD_ROLE_FROM_HOOK,
            LineRole::Answer => labels::MSG_WIZARD_ROLE_ANSWER,
            LineRole::AnswerAgain => labels::MSG_WIZARD_ROLE_ANSWER_AGAIN,
            LineRole::FromAnswer(_) => labels::MSG_WIZARD_ROLE_FROM_ANSWER,
            LineRole::Higher => labels::MSG_WIZARD_ROLE_HIGHER,
            LineRole::HigherAgain => labels::MSG_WIZARD_ROLE_HIGHER_AGAIN,
            LineRole::Build => labels::MSG_WIZARD_ROLE_BUILD,
            LineRole::FromBuild(_) => labels::MSG_WIZARD_ROLE_FROM_BUILD,
            LineRole::Chant => labels::MSG_WIZARD_ROLE_CHANT,
            LineRole::ChantTurned => labels::MSG_WIZARD_ROLE_CHANT_TURNED,
            LineRole::Closing => labels::MSG_WIZARD_ROLE_CLOSING,
        }
    }

    /// Whether the line may be the hook unchanged: the hook, or made from it by an operation that may leave it exact.
    fn may_say_the_hook(self) -> bool {
        match self {
            LineRole::Hook => true,
            LineRole::FromHook(operations) => {
                operations.contains(&LineOperation::Exact)
                    || operations.contains(&LineOperation::StayPut)
            }
            _ => false,
        }
    }

    /// The operations that make this line from the line it is made from, where it is not that line itself.
    fn operations(self) -> Option<&'static [LineOperation]> {
        match self {
            LineRole::FromHook(operations)
            | LineRole::FromAnswer(operations)
            | LineRole::FromBuild(operations) => Some(operations),
            LineRole::ChantTurned => Some(&[LineOperation::HeadKeptNewTail]),
            _ => None,
        }
    }
}

/// A line of a plan: what it is and how it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannedLine {
    pub role: LineRole,
    pub ending: Ending,
}

const fn line(role: LineRole, ending: Ending) -> PlannedLine {
    PlannedLine { role, ending }
}

/// A plan of a chorus's four lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinePlan {
    StatementRestatementDepartureReturn,
    HookEveryLine,
    ThreeHooksAndATail,
    QuestionAndAnswerTwice,
    HookAnswerHookClose,
    TwoPairs,
    BuildToTheHook,
    Chant,
    /// A verse ending on its refrain: an opening line, the opening changed, a departure, the refrain (the hook).
    VerseWithRefrain,
    /// A verse whose second and fourth lines are the refrain.
    LineRefrainLineRefrain,
    /// A verse of a line and its answer, twice, never closing.
    VerseLineAndAnswer,
    /// A verse of two pairs: a line and the line again, then another line and its answer, never closing.
    VerseTwoPairs,
    /// A verse of one line said four times, turning the last time: only with a busy band under it.
    VerseOneLineTurning,
}

impl ClosedSet for LinePlan {
    const ALL: &'static [LinePlan] = &[
        LinePlan::StatementRestatementDepartureReturn,
        LinePlan::HookEveryLine,
        LinePlan::ThreeHooksAndATail,
        LinePlan::QuestionAndAnswerTwice,
        LinePlan::HookAnswerHookClose,
        LinePlan::TwoPairs,
        LinePlan::BuildToTheHook,
        LinePlan::Chant,
        LinePlan::VerseWithRefrain,
        LinePlan::LineRefrainLineRefrain,
        LinePlan::VerseLineAndAnswer,
        LinePlan::VerseTwoPairs,
        LinePlan::VerseOneLineTurning,
    ];
    const WORDS: &'static [&'static str] = &[
        LinePlanWord::OUT_AND_BACK,
        LinePlanWord::HOOK_EVERY_LINE,
        LinePlanWord::THREE_HOOKS,
        LinePlanWord::ASK_AND_ANSWER,
        LinePlanWord::HOOK_AND_ANSWER,
        LinePlanWord::TWO_PAIRS,
        LinePlanWord::BUILD_TO_HOOK,
        LinePlanWord::CHANT,
        LinePlanWord::ENDS_ON_REFRAIN,
        LinePlanWord::REFRAIN_TWICE,
        LinePlanWord::LINE_AND_ANSWER,
        LinePlanWord::VERSE_TWO_PAIRS,
        LinePlanWord::ONE_LINE_TURNS,
    ];
}

/// Each plan's word and the name a person sees it by.
pub(crate) static LINE_PLAN_NAMES: &[(&str, &str)] = &[
    (LinePlanWord::OUT_AND_BACK, labels::MSG_WIZARD_PLAN_OUT_AND_BACK),
    (LinePlanWord::HOOK_EVERY_LINE, labels::MSG_WIZARD_PLAN_HOOK_EVERY_LINE),
    (LinePlanWord::THREE_HOOKS, labels::MSG_WIZARD_PLAN_THREE_HOOKS),
    (LinePlanWord::ASK_AND_ANSWER, labels::MSG_WIZARD_PLAN_ASK_AND_ANSWER),
    (LinePlanWord::HOOK_AND_ANSWER, labels::MSG_WIZARD_PLAN_HOOK_AND_ANSWER),
    (LinePlanWord::TWO_PAIRS, labels::MSG_WIZARD_PLAN_TWO_PAIRS),
    (LinePlanWord::BUILD_TO_HOOK, labels::MSG_WIZARD_PLAN_BUILD_TO_HOOK),
    (LinePlanWord::CHANT, labels::MSG_WIZARD_PLAN_CHANT),
    (LinePlanWord::ENDS_ON_REFRAIN, labels::MSG_WIZARD_PLAN_ENDS_ON_REFRAIN),
    (LinePlanWord::REFRAIN_TWICE, labels::MSG_WIZARD_PLAN_REFRAIN_TWICE),
    (LinePlanWord::LINE_AND_ANSWER, labels::MSG_WIZARD_PLAN_LINE_AND_ANSWER),
    (LinePlanWord::VERSE_TWO_PAIRS, labels::MSG_WIZARD_PLAN_TWO_PAIRS),
    (LinePlanWord::ONE_LINE_TURNS, labels::MSG_WIZARD_PLAN_ONE_LINE_TURNS),
];

/// The plans of a verse that carries the song's refrain.
pub const REFRAIN_PLANS: [LinePlan; 2] =
    [LinePlan::VerseWithRefrain, LinePlan::LineRefrainLineRefrain];

/// The plans of a verse written against its chorus.
pub(crate) const VERSE_PLANS: [LinePlan; 3] =
    [LinePlan::VerseLineAndAnswer, LinePlan::VerseTwoPairs, LinePlan::VerseOneLineTurning];

/// The plans of a chorus.
pub const LINE_PLANS: [LinePlan; 8] = [
    LinePlan::StatementRestatementDepartureReturn,
    LinePlan::HookEveryLine,
    LinePlan::ThreeHooksAndATail,
    LinePlan::QuestionAndAnswerTwice,
    LinePlan::HookAnswerHookClose,
    LinePlan::TwoPairs,
    LinePlan::BuildToTheHook,
    LinePlan::Chant,
];

/// Each plan's four lines, written as the professor's table gives them.
const STATEMENT_RESTATEMENT_DEPARTURE_RETURN: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::FromHook(&RESTATEMENTS), Ending::Half),
    line(LineRole::FromHook(&[LineOperation::CutShortAndRepeated]), Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Closed),
];
const HOOK_EVERY_LINE: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Half),
    line(LineRole::FromHook(&RETURNS), Ending::Open),
    line(LineRole::FromHook(&LAST_HOOKS), Ending::Closed),
];
const THREE_HOOKS_AND_A_TAIL: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::FromHook(&RESTATEMENTS), Ending::Open),
    line(LineRole::FromHook(&RETURNS), Ending::Open),
    line(LineRole::Closing, Ending::Closed),
];
const QUESTION_AND_ANSWER_TWICE: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::Answer, Ending::Half),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Open),
    line(LineRole::AnswerAgain, Ending::Closed),
];
const HOOK_ANSWER_HOOK_CLOSE: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::Answer, Ending::Half),
    line(LineRole::FromHook(&RETURNS), Ending::Open),
    line(LineRole::Closing, Ending::Closed),
];
const TWO_PAIRS: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Half),
    line(LineRole::Higher, Ending::Open),
    line(LineRole::HigherAgain, Ending::Closed),
];
const BUILD_TO_THE_HOOK: [PlannedLine; LINES] = [
    line(LineRole::Build, Ending::Open),
    line(LineRole::FromBuild(&[LineOperation::SequenceUp]), Ending::Open),
    line(LineRole::FromBuild(&CLIMBS), Ending::Open),
    line(LineRole::Hook, Ending::Closed),
];
const VERSE_WITH_REFRAIN: [PlannedLine; LINES] = [
    line(LineRole::Answer, Ending::Open),
    line(LineRole::AnswerAgain, Ending::Half),
    line(LineRole::FromAnswer(&[LineOperation::CutShortAndRepeated]), Ending::Open),
    line(LineRole::Hook, Ending::Closed),
];
const LINE_REFRAIN_LINE_REFRAIN: [PlannedLine; LINES] = [
    line(LineRole::Answer, Ending::Open),
    line(LineRole::Hook, Ending::Half),
    line(LineRole::AnswerAgain, Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Closed),
];
const VERSE_LINE_AND_ANSWER: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::Answer, Ending::Half),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Open),
    line(LineRole::AnswerAgain, Ending::Open),
];
const VERSE_TWO_PAIRS: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Half),
    line(LineRole::Answer, Ending::Open),
    line(LineRole::AnswerAgain, Ending::Open),
];
const VERSE_ONE_LINE_TURNING: [PlannedLine; LINES] = [
    line(LineRole::Hook, Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Open),
    line(LineRole::FromHook(&[LineOperation::Exact]), Ending::Open),
    line(LineRole::FromHook(&[LineOperation::HeadKeptNewTail]), Ending::Open),
];
const CHANT: [PlannedLine; LINES] = [
    line(LineRole::Chant, Ending::Open),
    line(LineRole::ChantTurned, Ending::Open),
    line(LineRole::Chant, Ending::Open),
    line(LineRole::ChantTurned, Ending::Closed),
];

impl LinePlan {
    /// The name a person sees the plan by.
    pub fn name(self) -> &'static str {
        lookup(LINE_PLAN_NAMES, &self.word()).copied().unwrap_or_default()
    }

    /// The plan offered by its word, shown by its name.
    pub(crate) fn offered(self) -> LabeledChoice {
        LabeledChoice::word(self.word(), self.name().to_string())
    }

    /// The plan's four lines.
    pub fn lines(self) -> [PlannedLine; LINES] {
        match self {
            LinePlan::StatementRestatementDepartureReturn => STATEMENT_RESTATEMENT_DEPARTURE_RETURN,
            LinePlan::HookEveryLine => HOOK_EVERY_LINE,
            LinePlan::ThreeHooksAndATail => THREE_HOOKS_AND_A_TAIL,
            LinePlan::QuestionAndAnswerTwice => QUESTION_AND_ANSWER_TWICE,
            LinePlan::HookAnswerHookClose => HOOK_ANSWER_HOOK_CLOSE,
            LinePlan::TwoPairs => TWO_PAIRS,
            LinePlan::BuildToTheHook => BUILD_TO_THE_HOOK,
            LinePlan::Chant => CHANT,
            LinePlan::VerseWithRefrain => VERSE_WITH_REFRAIN,
            LinePlan::LineRefrainLineRefrain => LINE_REFRAIN_LINE_REFRAIN,
            LinePlan::VerseLineAndAnswer => VERSE_LINE_AND_ANSWER,
            LinePlan::VerseTwoPairs => VERSE_TWO_PAIRS,
            LinePlan::VerseOneLineTurning => VERSE_ONE_LINE_TURNING,
        }
    }

    /// The lines that may say the hook unchanged: the hook's own, and those made from it by an operation that may leave
    /// it exact.
    fn lines_saying_the_hook(self) -> Vec<usize> {
        self.lines()
            .iter()
            .enumerate()
            .filter(|(_, planned)| planned.role.may_say_the_hook())
            .map(|(place, _)| place)
            .collect()
    }

    /// Whether the plan's lines lock onto their chords, as a chorus's do, or float over them, as a verse's do.
    pub(crate) fn chord_lock(self) -> ChordLock {
        if LINE_PLANS.contains(&self) {
            ChordLock::Locked
        } else {
            ChordLock::Floating
        }
    }

    /// The line the hook is first heard in: where its chords are the ones the hook is written over.
    pub fn hook_line(self) -> usize {
        self.lines().iter().position(|planned| planned.role == LineRole::Hook).unwrap_or(0)
    }
}

/// What a chorus is written from: its chords, a bar each, its writer and its plan.
pub struct ChorusInputs<'a> {
    chords: &'a [Numeral],
    writer: &'a dyn Writer,
    plan: LinePlan,
    /// How much of the chorus is long notes, where its subgenre says; the hook is chosen to hold them.
    long_notes: Option<Strength>,
}

impl<'a> ChorusInputs<'a> {
    pub fn new(chords: &'a [Numeral], writer: &'a dyn Writer, plan: LinePlan) -> ChorusInputs<'a> {
        ChorusInputs { chords, writer, plan, long_notes: None }
    }

    /// The request with the chorus's long notes as its subgenre has them.
    pub(crate) fn with_long_notes(self, long_notes: Strength) -> ChorusInputs<'a> {
        ChorusInputs { long_notes: Some(long_notes), ..self }
    }
}

impl ChorusInputs<'_> {
    /// How badly a hook's long notes miss their chords: a miss over the hook's own line's chords counts as one over
    /// every line, and a miss over each other line its plan may say it unchanged in counts once.
    fn hook_misses(&self, hook: &[TuneNote]) -> usize {
        let own = self.plan.hook_line();
        let short_of_long_notes =
            self.long_notes.map_or(0, |long_notes| long_notes.long_notes_short_by(hook) * LINES);
        let at_home = long_notes_off_chords(hook, line_chords(self.chords, own)) * LINES;
        let elsewhere: usize = self
            .plan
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

/// A chorus written by a writer to a plan.
pub fn written_chorus(
    request: &ChorusInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let hook = written_hook(request, generator);
    written_chorus_on(request, hook, generator).notes
}

/// The hook a writer writes for a plan, over the chords of the line the plan puts it on, ending open.
pub(crate) fn written_hook(
    request: &ChorusInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let chords = line_chords(request.chords, request.plan.hook_line());
    let lock = request.plan.chord_lock();
    let misses = |hook: &[TuneNote]| request.hook_misses(hook);
    let mut hook = lock.drawn(misses, generator, |drawing| request.writer.hook(chords, drawing));
    end(&mut hook, Ending::Open);
    hook
}

/// A chorus written by a writer to a plan on a given hook.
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
    let planned = request.plan.lines();
    let lines: [Vec<TuneNote>; LINES] =
        std::array::from_fn(|place| written.line(place, planned[place], generator));
    ComposedChorus { notes: chorus_of(&lines), operations: written.operations }
}

impl ComposedLines<'_> {
    /// One line of the plan, ended as the plan says.
    fn line(
        &mut self,
        place: usize,
        planned: PlannedLine,
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        let chords = line_chords(self.request.chords, place);
        let base = self.base_of(planned.role, chords, generator);
        let mut notes = match planned.role.operations() {
            Some(operations) => self.made_by(operations, (place, &base), generator),
            None => base,
        };
        end(&mut notes, planned.ending);
        notes
    }

    /// A line made from another by one of its role's operations, drawn; where the plan locks onto the chords and the
    /// drawn operation leaves a long note off its chord, the role's first other operation that does not, in their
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
        let floats = self.request.plan.chord_lock() == ChordLock::Floating;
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
    /// new closing line.
    fn base_of(
        &mut self,
        role: LineRole,
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        match role {
            LineRole::Hook | LineRole::FromHook(_) => self.hook.clone(),
            LineRole::Answer | LineRole::AnswerAgain | LineRole::FromAnswer(_) => {
                self.answer(chords, generator)
            }
            LineRole::Higher | LineRole::HigherAgain => self.higher(chords, generator),
            LineRole::Build | LineRole::FromBuild(_) => self.build(chords, generator),
            LineRole::Chant | LineRole::ChantTurned => chanted(&self.hook),
            LineRole::Closing => self.closing(chords, generator),
        }
    }

    /// What an operation works on: a line, its chords, and this chorus's writer.
    fn source<'b>(&'b self, line: &'b [TuneNote], chords: &'b [Numeral]) -> OperationInputs<'b> {
        OperationInputs { hook: line, chords, writer: self.request.writer }
    }

    fn answer(&mut self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        if self.answer.is_none() {
            let lock = self.request.plan.chord_lock();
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
            let lock = self.request.plan.chord_lock();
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
            let lock = self.request.plan.chord_lock();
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
        let lock = self.request.plan.chord_lock();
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
