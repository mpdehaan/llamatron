// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The line plans of a chorus: what each of its four lines is and how it ends (Caplin, *Classical Form*; Nobile, *Form
//! as Harmony in Rock Music*; Summach 2011; Everett, *The Foundations of Rock*). A line is the hook, a line made from the
//! hook by an operation, the writer's answer, a departure, or a closing line. The plan sets the endings, so that the
//! chorus closes on its last line only. The three-line blues is not among them: its four-bar lines need a frame of
//! their own.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;

use crate::chorus_methods::chord_lock::{long_notes_off_chords, ChordLock};
use crate::chorus_methods::lines::{chorus_of, end, home_step, line_chords, Ending, LINES};
use crate::chorus_methods::operations::{LineSource, Operation};
use crate::chorus_methods::writer::{rhythm_of, NewNotes, Writer};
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
const RESTATEMENTS: [Operation; 3] = [Operation::Exact, Operation::Sequence, Operation::StayPut];
const RETURNS: [Operation; 2] = [Operation::Exact, Operation::PeakLift];
const LAST_HOOKS: [Operation; 2] = [Operation::Exact, Operation::HeadKeptNewTail];
const CLIMBS: [Operation; 2] = [Operation::SequenceUp, Operation::CutShortAndRepeated];

/// What one line of a plan is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The hook itself.
    Hook,
    /// The hook, made into this line by one of these operations, drawn.
    FromHook(&'static [Operation]),
    /// The writer's answer to the hook.
    Answer,
    /// The answer again, its ending changed.
    AnswerAgain,
    /// The answer, made into this line by one of these operations, drawn.
    FromAnswer(&'static [Operation]),
    /// The hook's rhythm with new notes, starting a third higher.
    Higher,
    /// The higher line again, its ending changed.
    HigherAgain,
    /// Material other than the hook, building toward it.
    Build,
    /// The building line, made into this line by one of these operations, drawn.
    FromBuild(&'static [Operation]),
    /// The hook's first bar said twice.
    Chant,
    /// The chant with a new second bar.
    ChantTurned,
    /// A new first bar and a stock close.
    Closing,
}

impl Role {
    /// Whether the line may be the hook unchanged: the hook, or made from it by an operation that may leave it exact.
    fn may_say_the_hook(self) -> bool {
        match self {
            Role::Hook => true,
            Role::FromHook(operations) => {
                operations.contains(&Operation::Exact) || operations.contains(&Operation::StayPut)
            }
            _ => false,
        }
    }

    /// The operations that make this line from the line it is made from, where it is not that line itself.
    fn operations(self) -> Option<&'static [Operation]> {
        match self {
            Role::FromHook(operations)
            | Role::FromAnswer(operations)
            | Role::FromBuild(operations) => Some(operations),
            Role::ChantTurned => Some(&[Operation::HeadKeptNewTail]),
            _ => None,
        }
    }
}

/// A line of a plan: what it is and how it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannedLine {
    pub role: Role,
    pub ending: Ending,
}

const fn line(role: Role, ending: Ending) -> PlannedLine {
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

/// The plans of a verse that carries the song's refrain.
pub const REFRAIN_PLANS: [LinePlan; 2] =
    [LinePlan::VerseWithRefrain, LinePlan::LineRefrainLineRefrain];

/// The plans of a verse written against its chorus.
pub const VERSE_PLANS: [LinePlan; 3] = [
    LinePlan::VerseLineAndAnswer,
    LinePlan::VerseTwoPairs,
    LinePlan::VerseOneLineTurning,
];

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
    line(Role::Hook, Ending::Open),
    line(Role::FromHook(&RESTATEMENTS), Ending::Half),
    line(
        Role::FromHook(&[Operation::CutShortAndRepeated]),
        Ending::Open,
    ),
    line(Role::FromHook(&[Operation::Exact]), Ending::Closed),
];
const HOOK_EVERY_LINE: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::FromHook(&[Operation::Exact]), Ending::Half),
    line(Role::FromHook(&RETURNS), Ending::Open),
    line(Role::FromHook(&LAST_HOOKS), Ending::Closed),
];
const THREE_HOOKS_AND_A_TAIL: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::FromHook(&RESTATEMENTS), Ending::Open),
    line(Role::FromHook(&RETURNS), Ending::Open),
    line(Role::Closing, Ending::Closed),
];
const QUESTION_AND_ANSWER_TWICE: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::Answer, Ending::Half),
    line(Role::FromHook(&[Operation::Exact]), Ending::Open),
    line(Role::AnswerAgain, Ending::Closed),
];
const HOOK_ANSWER_HOOK_CLOSE: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::Answer, Ending::Half),
    line(Role::FromHook(&RETURNS), Ending::Open),
    line(Role::Closing, Ending::Closed),
];
const TWO_PAIRS: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::FromHook(&[Operation::Exact]), Ending::Half),
    line(Role::Higher, Ending::Open),
    line(Role::HigherAgain, Ending::Closed),
];
const BUILD_TO_THE_HOOK: [PlannedLine; LINES] = [
    line(Role::Build, Ending::Open),
    line(Role::FromBuild(&[Operation::SequenceUp]), Ending::Open),
    line(Role::FromBuild(&CLIMBS), Ending::Open),
    line(Role::Hook, Ending::Closed),
];
const VERSE_WITH_REFRAIN: [PlannedLine; LINES] = [
    line(Role::Answer, Ending::Open),
    line(Role::AnswerAgain, Ending::Half),
    line(
        Role::FromAnswer(&[Operation::CutShortAndRepeated]),
        Ending::Open,
    ),
    line(Role::Hook, Ending::Closed),
];
const LINE_REFRAIN_LINE_REFRAIN: [PlannedLine; LINES] = [
    line(Role::Answer, Ending::Open),
    line(Role::Hook, Ending::Half),
    line(Role::AnswerAgain, Ending::Open),
    line(Role::FromHook(&[Operation::Exact]), Ending::Closed),
];
const VERSE_LINE_AND_ANSWER: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::Answer, Ending::Half),
    line(Role::FromHook(&[Operation::Exact]), Ending::Open),
    line(Role::AnswerAgain, Ending::Open),
];
const VERSE_TWO_PAIRS: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::FromHook(&[Operation::Exact]), Ending::Half),
    line(Role::Answer, Ending::Open),
    line(Role::AnswerAgain, Ending::Open),
];
const VERSE_ONE_LINE_TURNING: [PlannedLine; LINES] = [
    line(Role::Hook, Ending::Open),
    line(Role::FromHook(&[Operation::Exact]), Ending::Open),
    line(Role::FromHook(&[Operation::Exact]), Ending::Open),
    line(Role::FromHook(&[Operation::HeadKeptNewTail]), Ending::Open),
];
const CHANT: [PlannedLine; LINES] = [
    line(Role::Chant, Ending::Open),
    line(Role::ChantTurned, Ending::Open),
    line(Role::Chant, Ending::Open),
    line(Role::ChantTurned, Ending::Closed),
];

impl LinePlan {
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
    pub fn chord_lock(self) -> ChordLock {
        if LINE_PLANS.contains(&self) {
            ChordLock::Locked
        } else {
            ChordLock::Floating
        }
    }

    /// The line the hook is first heard in: where its chords are the ones the hook is written over.
    pub fn hook_line(self) -> usize {
        self.lines()
            .iter()
            .position(|planned| planned.role == Role::Hook)
            .unwrap_or(0)
    }
}

/// What a chorus is written from: its chords, a bar each, its writer and its plan.
pub struct ChorusRequest<'a> {
    chords: &'a [Numeral],
    writer: &'a dyn Writer,
    plan: LinePlan,
    /// How much of the chorus is long notes, where its subgenre says; the hook is chosen to hold them.
    long_notes: Option<Strength>,
}

impl<'a> ChorusRequest<'a> {
    pub fn new(chords: &'a [Numeral], writer: &'a dyn Writer, plan: LinePlan) -> ChorusRequest<'a> {
        ChorusRequest {
            chords,
            writer,
            plan,
            long_notes: None,
        }
    }

    /// The request with the chorus's long notes as its subgenre has them.
    pub fn with_long_notes(self, long_notes: Strength) -> ChorusRequest<'a> {
        ChorusRequest {
            long_notes: Some(long_notes),
            ..self
        }
    }
}

impl ChorusRequest<'_> {
    /// How badly a hook's long notes miss their chords: a miss over the hook's own line's chords counts as one over
    /// every line, and a miss over each other line its plan may say it unchanged in counts once.
    fn hook_misses(&self, hook: &[TuneNote]) -> usize {
        let own = self.plan.hook_line();
        let short_of_long_notes = self
            .long_notes
            .map_or(0, |long_notes| long_notes.long_notes_short_by(hook) * LINES);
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
struct WrittenLines<'a> {
    request: &'a ChorusRequest<'a>,
    hook: Vec<TuneNote>,
    answer: Option<Vec<TuneNote>>,
    higher: Option<Vec<TuneNote>>,
    build: Option<Vec<TuneNote>>,
    operations: [Option<Operation>; LINES],
}

/// A chorus as written: its notes, and the operation that made each line from another, where one did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenChorus {
    pub notes: Vec<TuneNote>,
    pub operations: [Option<Operation>; LINES],
}

impl WrittenChorus {
    /// A chorus a person wrote by hand, no line made by an operation.
    pub fn by_hand(notes: &[TuneNote]) -> WrittenChorus {
        WrittenChorus {
            notes: notes.to_vec(),
            operations: [None; LINES],
        }
    }
}

/// A chorus written by a writer to a plan.
pub fn written_chorus(
    request: &ChorusRequest<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let hook = written_hook(request, generator);
    written_chorus_on(request, hook, generator).notes
}

/// The hook a writer writes for a plan, over the chords of the line the plan puts it on, ending open.
pub fn written_hook(request: &ChorusRequest<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
    let chords = line_chords(request.chords, request.plan.hook_line());
    let lock = request.plan.chord_lock();
    let misses = |hook: &[TuneNote]| request.hook_misses(hook);
    let mut hook = lock.drawn(misses, generator, |drawing| {
        request.writer.hook(chords, drawing)
    });
    end(&mut hook, Ending::Open);
    hook
}

/// A chorus written by a writer to a plan on a given hook.
pub fn written_chorus_on(
    request: &ChorusRequest<'_>,
    hook: Vec<TuneNote>,
    generator: &mut MersenneTwister,
) -> WrittenChorus {
    let mut written = WrittenLines {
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
    WrittenChorus {
        notes: chorus_of(&lines),
        operations: written.operations,
    }
}

impl WrittenLines<'_> {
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
        operations: &[Operation],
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
        role: Role,
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        match role {
            Role::Hook | Role::FromHook(_) => self.hook.clone(),
            Role::Answer | Role::AnswerAgain | Role::FromAnswer(_) => {
                self.answer(chords, generator)
            }
            Role::Higher | Role::HigherAgain => self.higher(chords, generator),
            Role::Build | Role::FromBuild(_) => self.build(chords, generator),
            Role::Chant | Role::ChantTurned => chanted(&self.hook),
            Role::Closing => self.closing(chords, generator),
        }
    }

    /// What an operation works on: a line, its chords, and this chorus's writer.
    fn source<'b>(&'b self, line: &'b [TuneNote], chords: &'b [Numeral]) -> LineSource<'b> {
        LineSource {
            hook: line,
            chords,
            writer: self.request.writer,
        }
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
            let line = NewNotes {
                rhythm: &rhythm,
                from,
                chords,
            };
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
        let line = NewNotes {
            rhythm: &rhythm,
            from,
            chords,
        };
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
    line: &NewNotes<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let mut notes = writer.notes_on(line, generator);
    laid_close(&mut notes, generator.choice(&CLOSES));
    notes
}

/// The hook's first bar said twice: a one-bar cell over and over.
fn chanted(hook: &[TuneNote]) -> Vec<TuneNote> {
    let cell: Vec<TuneNote> = hook
        .iter()
        .filter(|note| note.start < TICKS_IN_A_BAR)
        .copied()
        .collect();
    let mut notes = cell.clone();
    notes.extend(cell.iter().map(|note| TuneNote {
        start: note.start + TICKS_IN_A_BAR,
        ..*note
    }));
    notes
}

/// A stock close laid over a line's last notes in its second bar, in the octave whose first note of the close lies
/// nearest the note before it, so that the line joins its close by step or a short move.
fn laid_close(notes: &mut [TuneNote], close: &[i64]) {
    let tail_first = notes
        .iter()
        .position(|note| note.start >= TICKS_IN_A_BAR)
        .unwrap_or(notes.len());
    let room = (notes.len() - tail_first).min(close.len());
    let first = notes.len() - room;
    let used = &close[close.len() - room..];
    let before = first
        .checked_sub(1)
        .and_then(|place| notes.get(place))
        .map(|note| note.step);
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
