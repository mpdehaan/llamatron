// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The manipulations' table: each manipulation of a pattern's Manipulate list one row, with its label, its tab, what it
//! needs of the pattern, what it asks before it is made, and the change it makes through the pattern's own methods.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_strings::labels::{ManipulationLabel, ManipulationTabLabel};
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, messages, named, names};

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Check, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::{PatternRowWords, SetSectionWords};
use crate::objects::instrument::previews::is_preview;
use crate::objects::naming::{new_name, split_trailing_number, MAX_NAME_LENGTH};
use crate::objects::pattern::notes::{covering_notes, pattern_chord_scale, value};
use crate::objects::pattern::voice_leading::apply_voice_leading;
use crate::objects::pattern::whole_pattern::{
    change_pattern, choose_pattern, patterns_to_mix_in, WholePattern,
};
use crate::objects::pattern::{Pattern, MAX_STEPS, MIN_STEPS, WORDS};
use crate::objects::setlist::{Item, Setlist};

/// The fewest steps a roll or a split moves, and the steps a split's parts have unless told.
const MIN_ROLL: i64 = 1;
const SPLIT_STEPS: i64 = 16;
/// The most new patterns a split's message names.
const MAX_LISTED_SPLITS: usize = 8;
const MIN_CHORDS_TO_LEAD: usize = 2;
const MIN_STEPS_TO_REORDER: usize = 2;
const DOUBLED: usize = 2;
/// Clear all clears the sound of every step, as clearing every first step does.
const EVERY_STEP: i64 = 1;

/// The tabs of Manipulate's dialog, in their order, each manipulation in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManipulationTab {
    Clear,
    Copy,
    Random,
    Reverse,
    Roll,
    Shape,
    Splice,
}

impl ManipulationTab {
    /// Every tab, in order.
    pub const ALL: [ManipulationTab; 7] = [
        ManipulationTab::Clear,
        ManipulationTab::Copy,
        ManipulationTab::Random,
        ManipulationTab::Reverse,
        ManipulationTab::Roll,
        ManipulationTab::Shape,
        ManipulationTab::Splice,
    ];

    /// The tab's title.
    pub fn label(self) -> &'static str {
        match self {
            ManipulationTab::Clear => ManipulationTabLabel::CLEAR,
            ManipulationTab::Copy => ManipulationTabLabel::COPY,
            ManipulationTab::Random => ManipulationTabLabel::RANDOM,
            ManipulationTab::Reverse => ManipulationTabLabel::REVERSE,
            ManipulationTab::Roll => ManipulationTabLabel::ROLL,
            ManipulationTab::Shape => ManipulationTabLabel::SHAPE,
            ManipulationTab::Splice => ManipulationTabLabel::SPLICE,
        }
    }
}

/// A manipulation: its label, its tab, what it needs of the pattern (each need with the words refusing it), what it
/// asks and the change it makes.
pub struct Manipulation {
    pub label: &'static str,
    pub tab: ManipulationTab,
    needs: &'static [(Need, &'static str)],
    asks: Asks,
    make: Make,
}

/// What a manipulation needs of the pattern before it asks anything.
#[derive(Clone, Copy)]
enum Need {
    /// A step after the cursor's.
    StepAfter,
    /// A step before the cursor's.
    StepBefore,
    /// Two steps or more.
    TwoSteps,
    /// A pattern of the set's own, not an instrument's preview.
    OwnPattern,
}

/// What a manipulation asks before it is made: nothing; a whole number between bounds, the box showing a first one
/// where it has one; or another pattern of the set.
enum Asks {
    Nothing,
    Number {
        title: &'static str,
        range: fn(&WholePattern) -> WholeRange,
        first: fn(&WholePattern) -> Option<i64>,
    },
    Pattern {
        title: &'static str,
    },
}

/// The change a manipulation makes: of the pattern alone, the cursor staying where it is; or one that reads more of the
/// set, adds to it or moves the cursor.
enum Make {
    Pattern(
        fn(
            &mut Pattern,
            &mut ManipulationInput<'_>,
            &mut MersenneTwister,
        ) -> Result<(), NearestValueError>,
    ),
    Set(fn(&mut EditScope<'_>, &mut ManipulationInput<'_>) -> Result<Outcome, Refused>),
}

/// What a manipulation is made with: the pattern as its page is now, and the answer it was given.
pub struct ManipulationInput<'a> {
    target: &'a WholePattern,
    answer: Option<&'a Answer>,
}

/// Manipulate: the manipulations listed in their tabs, the one chosen asking what it takes, then made.
pub static MANIPULATE: Operation = Operation::asks_each(
    ActionTitle::MANIPULATE,
    manipulation_prompt,
    Change::Edit(apply_manipulation),
);

/// Every manipulation, one row each.
pub static MANIPULATIONS: [Manipulation; 38] = [
    Manipulation::changing(
        ManipulationTab::Clear,
        ManipulationLabel::CLEAR_ALL,
        |pattern, _, _| pattern.clear_every(EVERY_STEP),
    ),
    Manipulation::changing(
        ManipulationTab::Clear,
        ManipulationLabel::CLEAR_ALL_BUT_PITCH,
        |pattern, _, _| {
            pattern.clear_all_but_pitch();
            Ok(())
        },
    ),
    Manipulation::changing(
        ManipulationTab::Clear,
        ManipulationLabel::CLEAR_CHORDS,
        |pattern, _, _| {
            pattern.clear_chords();
            Ok(())
        },
    ),
    Manipulation::changing(
        ManipulationTab::Clear,
        ManipulationLabel::CLEAR_STATEMENTS,
        |pattern, _, _| {
            pattern.clear_statements();
            Ok(())
        },
    ),
    Manipulation {
        asks: Asks::Number {
            title: messages::MSG_CLEAR_EVERY_PROMPT,
            range: |target| up_to_steps(target, MIN_STEPS),
            first: no_first,
        },
        ..Manipulation::changing(
            ManipulationTab::Clear,
            ManipulationLabel::CLEAR_EVERY,
            |pattern, input, _| pattern.clear_every(input.number()),
        )
    },
    Manipulation {
        needs: &[(Need::StepAfter, errors::ERR_NOTHING_TO_CROP)],
        ..Manipulation::changing(
            ManipulationTab::Clear,
            ManipulationLabel::CROP,
            |pattern, input, _| pattern.set_steps(input.target.step as i128 + 1),
        )
    },
    Manipulation::making(
        ManipulationTab::Copy,
        ManipulationLabel::COPY_BEFORE_TO_END,
        |scope, input| copy_steps(scope, input.target, Copied { before: true, to_start: false }),
    ),
    Manipulation::making(
        ManipulationTab::Copy,
        ManipulationLabel::COPY_AFTER_TO_END,
        |scope, input| copy_steps(scope, input.target, Copied { before: false, to_start: false }),
    ),
    Manipulation::making(
        ManipulationTab::Copy,
        ManipulationLabel::COPY_BEFORE_TO_START,
        |scope, input| copy_steps(scope, input.target, Copied { before: true, to_start: true }),
    ),
    Manipulation::making(
        ManipulationTab::Copy,
        ManipulationLabel::COPY_AFTER_TO_START,
        |scope, input| copy_steps(scope, input.target, Copied { before: false, to_start: true }),
    ),
    Manipulation::making(ManipulationTab::Copy, ManipulationLabel::MIRROR, |scope, input| {
        refuse_if_too_long(input.target.steps * DOUBLED)?;
        change_pattern(scope.setlist, input.target, Pattern::mirror)?;
        Ok(Outcome::default())
    }),
    Manipulation {
        asks: Asks::Pattern { title: messages::MSG_INTERLEAVE_CHOICE_TITLE },
        ..Manipulation::making(
            ManipulationTab::Splice,
            ManipulationLabel::INTERLEAVE,
            |scope, input| combine(scope, input, Combined::Interleave),
        )
    },
    Manipulation {
        asks: Asks::Pattern { title: messages::MSG_SPLICE_CHOICE_TITLE },
        ..Manipulation::making(
            ManipulationTab::Splice,
            ManipulationLabel::SPLICE,
            |scope, input| combine(scope, input, Combined::SpliceAfter),
        )
    },
    Manipulation {
        asks: Asks::Pattern { title: messages::MSG_SPLICE_BEFORE_CHOICE_TITLE },
        ..Manipulation::making(
            ManipulationTab::Splice,
            ManipulationLabel::SPLICE_BEFORE,
            |scope, input| combine(scope, input, Combined::SpliceBefore),
        )
    },
    Manipulation {
        asks: Asks::Pattern { title: messages::MSG_SPLICE_AT_CURSOR_CHOICE_TITLE },
        ..Manipulation::making(
            ManipulationTab::Splice,
            ManipulationLabel::SPLICE_AT_CURSOR,
            |scope, input| combine(scope, input, Combined::SpliceAtCursor),
        )
    },
    Manipulation {
        needs: &[
            (Need::OwnPattern, errors::ERR_PREVIEW_KEEPS_ITS_NAME),
            (Need::TwoSteps, errors::ERR_ONE_STEP),
        ],
        asks: Asks::Number {
            title: messages::MSG_SPLIT_PROMPT,
            range: |target| WholeRange { lowest: MIN_ROLL, highest: last_step(target) },
            first: |target| Some(SPLIT_STEPS.min(last_step(target))),
        },
        ..Manipulation::making(ManipulationTab::Splice, ManipulationLabel::SPLIT, split)
    },
    Manipulation::changing(
        ManipulationTab::Reverse,
        ManipulationLabel::REVERSE_PITCHES,
        |pattern, _, _| {
            pattern.reverse_pitches();
            Ok(())
        },
    ),
    Manipulation::changing(
        ManipulationTab::Random,
        ManipulationLabel::RANDOMIZE_PITCHES,
        |pattern, _, random| {
            pattern.randomize_pitches(random);
            Ok(())
        },
    ),
    Manipulation::making(ManipulationTab::Shape, ManipulationLabel::INVERT_MELODY, invert_melody),
    Manipulation::making(
        ManipulationTab::Shape,
        ManipulationLabel::VOICE_LEADING,
        |scope, input| lead_voices(scope, input.target, Octaves::Stay),
    ),
    Manipulation::making(
        ManipulationTab::Shape,
        ManipulationLabel::VOICE_LEADING_OCTAVES,
        |scope, input| lead_voices(scope, input.target, Octaves::Move),
    ),
    Manipulation {
        needs: &[(Need::StepAfter, errors::ERR_NOTHING_AFTER)],
        ..Manipulation::changing(
            ManipulationTab::Reverse,
            ManipulationLabel::REVERSE_AFTER,
            |pattern, input, _| pattern.reverse_after(input.target.step),
        )
    },
    Manipulation {
        needs: &[(Need::StepBefore, errors::ERR_NOTHING_BEFORE)],
        ..Manipulation::changing(
            ManipulationTab::Reverse,
            ManipulationLabel::REVERSE_BEFORE,
            |pattern, input, _| pattern.reverse_before(input.target.step),
        )
    },
    Manipulation {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Manipulation::changing(
            ManipulationTab::Reverse,
            ManipulationLabel::REVERSE,
            |pattern, _, _| pattern.reverse(),
        )
    },
    Manipulation {
        needs: &[(Need::TwoSteps, errors::ERR_NOTHING_TO_PIVOT)],
        ..Manipulation::making(
            ManipulationTab::Reverse,
            ManipulationLabel::PIVOT,
            |scope, input| {
                let mut moved = input.target.step;
                change_pattern(scope.setlist, input.target, |pattern| {
                    pattern.pivot_around(input.target.step).map(|to| moved = to)
                })?;
                Ok(Outcome::at_step(Some(moved)))
            },
        )
    },
    Manipulation {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Manipulation::changing(
            ManipulationTab::Random,
            ManipulationLabel::RANDOMIZE,
            |pattern, _, random| pattern.shuffle(random),
        )
    },
    Manipulation {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Manipulation::changing(
            ManipulationTab::Random,
            ManipulationLabel::RANDOMIZE_AFTER,
            |pattern, input, random| pattern.shuffle_from(input.target.step, random),
        )
    },
    Manipulation {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Manipulation::changing(
            ManipulationTab::Random,
            ManipulationLabel::RANDOMIZE_BEFORE,
            |pattern, input, random| pattern.shuffle_through(input.target.step, random),
        )
    },
    Manipulation::changing(
        ManipulationTab::Shape,
        ManipulationLabel::JOIN_NOTES,
        |pattern, _, _| {
            pattern.join_repeated_notes();
            Ok(())
        },
    ),
    Manipulation::changing(
        ManipulationTab::Shape,
        ManipulationLabel::DIVIDE_NOTES,
        |pattern, input, _| {
            let covering = covering_notes(pattern, input.target.step_size);
            pattern.divide_long_notes(&covering);
            Ok(())
        },
    ),
    Manipulation::changing(
        ManipulationTab::Random,
        ManipulationLabel::RANDOMIZE_RHYTHM,
        |pattern, _, random| pattern.randomize_rhythm(random),
    ),
    Manipulation {
        asks: Asks::Number {
            title: messages::MSG_ROLL_LEFT_PROMPT,
            range: roll_range,
            first: no_first,
        },
        ..Manipulation::changing(
            ManipulationTab::Roll,
            ManipulationLabel::ROLL_LEFT,
            |pattern, input, _| pattern.roll(input.number()),
        )
    },
    Manipulation {
        asks: Asks::Number {
            title: messages::MSG_ROLL_RIGHT_PROMPT,
            range: roll_range,
            first: no_first,
        },
        ..Manipulation::changing(
            ManipulationTab::Roll,
            ManipulationLabel::ROLL_RIGHT,
            |pattern, input, _| pattern.roll(-input.number()),
        )
    },
    Manipulation {
        needs: &[(Need::StepBefore, errors::ERR_NOTHING_BEFORE)],
        ..Manipulation::changing(
            ManipulationTab::Roll,
            ManipulationLabel::ROLL_LEFT_AT_CURSOR,
            |pattern, input, _| pattern.roll_through(input.target.step),
        )
    },
    Manipulation {
        needs: &[(Need::StepAfter, errors::ERR_NOTHING_AFTER)],
        ..Manipulation::changing(
            ManipulationTab::Roll,
            ManipulationLabel::ROLL_RIGHT_AT_CURSOR,
            |pattern, input, _| pattern.roll_from(input.target.step),
        )
    },
    Manipulation {
        asks: Asks::Number {
            title: messages::MSG_HUMANIZE_PROMPT,
            range: |_| WholeRange { lowest: MIN_VELOCITY, highest: MAX_VELOCITY },
            first: no_first,
        },
        ..Manipulation::changing(
            ManipulationTab::Random,
            ManipulationLabel::HUMANIZE_VELOCITY,
            |pattern, input, random| {
                pattern.humanize_velocity(input.number(), random);
                Ok(())
            },
        )
    },
    Manipulation::changing(
        ManipulationTab::Shape,
        ManipulationLabel::SMOOTH_VELOCITY,
        |pattern, _, _| {
            pattern.smooth_velocity();
            Ok(())
        },
    ),
    Manipulation::changing(
        ManipulationTab::Shape,
        ManipulationLabel::SMOOTH_CCS,
        |pattern, _, _| {
            pattern.smooth_ccs();
            Ok(())
        },
    ),
];

impl Manipulation {
    /// A manipulation that changes the pattern alone, needing and asking nothing.
    const fn changing(
        tab: ManipulationTab,
        label: &'static str,
        change: fn(
            &mut Pattern,
            &mut ManipulationInput<'_>,
            &mut MersenneTwister,
        ) -> Result<(), NearestValueError>,
    ) -> Manipulation {
        Manipulation { label, tab, needs: &[], asks: Asks::Nothing, make: Make::Pattern(change) }
    }

    /// A manipulation that reads more of the set, adds to it or moves the cursor, needing and asking nothing.
    const fn making(
        tab: ManipulationTab,
        label: &'static str,
        make: fn(&mut EditScope<'_>, &mut ManipulationInput<'_>) -> Result<Outcome, Refused>,
    ) -> Manipulation {
        Manipulation { label, tab, needs: &[], asks: Asks::Nothing, make: Make::Set(make) }
    }

    /// The manipulation of a label.
    pub fn named(label: &str) -> Option<&'static Manipulation> {
        MANIPULATIONS.iter().find(|manipulation| manipulation.label == label)
    }

    /// Every manipulation in its tab, as Manipulate's dialog shows them: the tabs in their order, each tab's
    /// manipulations by label, whatever their letters' case.
    pub fn tabs() -> Vec<(ManipulationTab, Vec<&'static Manipulation>)> {
        let in_tab = |tab: ManipulationTab| {
            let mut manipulations: Vec<&Manipulation> =
                MANIPULATIONS.iter().filter(|manipulation| manipulation.tab == tab).collect();
            manipulations.sort_by_key(|manipulation| manipulation.label.to_lowercase());
            (tab, manipulations)
        };
        ManipulationTab::ALL.into_iter().map(in_tab).collect()
    }

    /// What the manipulation asks of a pattern before it is made: a whole number typed, the box showing a first one
    /// where the manipulation gives one, or another pattern chosen among those whose steps it can take; none where it
    /// asks nothing. Refused where it cannot be made whatever the answer.
    pub fn prompt(
        &self,
        setlist: &Setlist,
        target: &WholePattern,
    ) -> Result<Option<Dialog>, Refused> {
        if let Some((_, refusal)) = self.needs.iter().find(|(need, _)| !need.is_met(target)) {
            return Err(Refused::said(refusal.to_string()));
        }
        match &self.asks {
            Asks::Nothing => Ok(None),
            Asks::Number { title, range, first } => Ok(Some(Dialog::text_input(
                title.to_string(),
                first(target).map(|first| first.to_string()).unwrap_or_default(),
                Check::Whole(range(target)),
            ))),
            Asks::Pattern { title } => {
                choose_pattern(title, patterns_to_mix_in(setlist, &target.name)).map(Some)
            }
        }
    }

    /// Makes the manipulation of a pattern with the answer it asked for, drawing what is random from a generator;
    /// refused, the set as it was, where it cannot be made.
    pub fn make(
        &self,
        scope: &mut EditScope<'_>,
        mut input: ManipulationInput<'_>,
        random: &mut MersenneTwister,
    ) -> Result<Outcome, Refused> {
        let target = input.target;
        self.prompt(scope.setlist, target)?;
        match self.make {
            Make::Pattern(change) => {
                change_pattern(scope.setlist, target, |pattern| {
                    change(pattern, &mut input, random)
                })?;
                Ok(Outcome::default())
            }
            Make::Set(make) => make(scope, &mut input),
        }
    }
}

impl Need {
    fn is_met(self, target: &WholePattern) -> bool {
        match self {
            Need::StepAfter => target.step < last_step(target) as usize,
            Need::StepBefore => target.step > 0,
            Need::TwoSteps => target.steps >= MIN_STEPS_TO_REORDER,
            Need::OwnPattern => !is_preview(&target.name),
        }
    }
}

impl<'a> ManipulationInput<'a> {
    pub fn new(target: &'a WholePattern, answer: Option<&'a Answer>) -> ManipulationInput<'a> {
        ManipulationInput { target, answer }
    }

    /// The number the manipulation was given, none counting as 0.
    fn number(&self) -> i64 {
        match self.answer {
            Some(Answer::Number(number)) => *number,
            _ => 0,
        }
    }
}

/// Manipulate's prompts: the manipulations listed in their tabs, choosing one giving its label; then what the
/// manipulation chosen asks.
fn manipulation_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Dialog>, Refused> {
    let setlist = scope.setlist();
    let Some(pattern) = request.pattern() else { return Ok(None) };
    match request.answers.as_slice() {
        [] => Ok(Some(Dialog::choice_in_tabs(messages::MSG_MANIPULATE_TITLE, manipulation_tabs()))),
        [chosen] => chosen_manipulation(chosen)
            .map_or(Ok(None), |manipulation| manipulation.prompt(setlist, pattern)),
        _ => Ok(None),
    }
}

/// Manipulate's tabs, each by its title with its manipulations' rows, each row a manipulation's label.
fn manipulation_tabs() -> Vec<(&'static str, Vec<ChoiceRow>)> {
    let row = |manipulation: &&Manipulation| {
        ChoiceRow::new(vec![manipulation.label.to_string()], Answer::Word(manipulation.label))
    };
    let tab = |(tab, manipulations): (ManipulationTab, Vec<&Manipulation>)| {
        (tab.label(), manipulations.iter().map(row).collect())
    };
    Manipulation::tabs().into_iter().map(tab).collect()
}

/// The manipulation an answer chose, by its label.
fn chosen_manipulation(answer: &Answer) -> Option<&'static Manipulation> {
    match answer {
        Answer::Word(label) => Manipulation::named(label),
        _ => None,
    }
}

/// Manipulate made: the manipulation chosen, with the answer it asked for.
fn apply_manipulation(
    scope: &mut EditScope<'_>,
    request: &Request,
    random: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(pattern) = request.pattern() else { return Ok(Outcome::default()) };
    let Some((manipulation, asked)) = request.answers.split_first().and_then(|(chosen, asked)| {
        chosen_manipulation(chosen).map(|manipulation| (manipulation, asked.first()))
    }) else {
        return Ok(Outcome::default());
    };
    manipulation.make(scope, ManipulationInput::new(pattern, asked), random)
}

/// The pattern's last step, counted from 0.
fn last_step(target: &WholePattern) -> i64 {
    target.steps.saturating_sub(1) as i64
}

/// The numbers from a lowest to the pattern's count of steps.
fn up_to_steps(target: &WholePattern, lowest: i64) -> WholeRange {
    WholeRange { lowest, highest: target.steps as i64 }
}

fn roll_range(target: &WholePattern) -> WholeRange {
    up_to_steps(target, MIN_ROLL)
}

fn no_first(_: &WholePattern) -> Option<i64> {
    None
}

/// Refused where a manipulation would leave the pattern more steps than a pattern has.
fn refuse_if_too_long(steps: usize) -> Result<(), Refused> {
    if steps > MAX_STEPS as usize {
        let words = [(fill::STEPS, steps.into()), (fill::MOST, MAX_STEPS.into())];
        return Err(Refused::said(named(errors::ERR_MANIPULATION_TOO_MANY_STEPS, &words)));
    }
    Ok(())
}

/// Which steps a copy copies, the cursor's among them, and where it puts them.
#[derive(Clone, Copy)]
struct Copied {
    before: bool,
    to_start: bool,
}

/// Copies the steps before or after the cursor's, it among them, to the pattern's start or end; the cursor stays on
/// its note.
fn copy_steps(
    scope: &mut EditScope<'_>,
    target: &WholePattern,
    copied: Copied,
) -> Result<Outcome, Refused> {
    let (first, last) =
        if copied.before { (0, target.step) } else { (target.step, target.steps - 1) };
    let count = last - first + 1;
    refuse_if_too_long(target.steps + count)?;
    change_pattern(scope.setlist, target, |pattern| {
        if copied.to_start {
            pattern.repeat_at_start(first, last)
        } else {
            pattern.repeat_at_end(first, last)
        }
    })?;
    Ok(Outcome::at_step(copied.to_start.then_some(target.step + count)))
}

/// How another pattern goes into the pattern: step by step between its steps, or whole after it, before it or at the
/// cursor.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Combined {
    Interleave,
    SpliceAfter,
    SpliceBefore,
    SpliceAtCursor,
}

/// Interleaves or splices another pattern into the pattern; the cursor stays on its note.
fn combine(
    scope: &mut EditScope<'_>,
    input: &ManipulationInput<'_>,
    combined: Combined,
) -> Result<Outcome, Refused> {
    let target = input.target;
    let Some(Answer::Name(other)) = input.answer else {
        return Ok(Outcome::default());
    };
    let Some(other) = scope.setlist.pattern(other).cloned() else {
        return Ok(Outcome::default());
    };
    let added = match combined {
        Combined::Interleave => target.steps,
        _ => other.step_count() as usize,
    };
    refuse_if_too_long(target.steps + added)?;
    let at = match combined {
        Combined::Interleave => {
            change_pattern(scope.setlist, target, |pattern| pattern.interleave(&other))?;
            return Ok(Outcome::at_step(Some(target.step * DOUBLED)));
        }
        Combined::SpliceAfter => None,
        Combined::SpliceBefore => Some(0),
        Combined::SpliceAtCursor => Some(target.step),
    };
    change_pattern(scope.setlist, target, |pattern| pattern.splice(&other, at))?;
    Ok(Outcome::at_step(at.map(|_| target.step + added)))
}

/// Splits the pattern into new patterns of the steps given, named after it; the message names them.
fn split(scope: &mut EditScope<'_>, input: &mut ManipulationInput<'_>) -> Result<Outcome, Refused> {
    let made = split_pattern(scope, &input.target.name, input.number() as usize)?;
    Ok(Outcome::with_notice(messages::MSG_SPLIT_TITLE, vec![split_message(&made)]))
}

fn split_pattern(
    scope: &mut EditScope<'_>,
    name: &str,
    steps: usize,
) -> Result<Vec<String>, ValueError> {
    let pattern = scope.setlist.pattern(name).cloned().ok_or_else(|| {
        ValueError::new(named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &[(fill::NAME, name.into())]))
    })?;
    let count = pattern.step_count() as usize;
    let starts: Vec<usize> = (0..count).step_by(steps.max(1)).collect();
    let word = named(names::MSG_SPLIT_BASE, &[(fill::NAME, name.into())]);
    let taken: Vec<&String> =
        scope.setlist.items(SetSectionWords::PATTERNS).iter().map(|(each, _)| each).collect();
    let first = split_trailing_number(&new_name(&word, &taken)).map_or(1, |(_, _, number)| number);
    let part_names: Vec<String> = (0..starts.len())
        .map(|part| {
            named(
                names::MSG_NUMBERED_NAME,
                &[(fill::BASE, word.as_str().into()), (fill::NUMBER, (first + part as i64).into())],
            )
        })
        .collect();
    let max_length = MAX_NAME_LENGTH as usize;
    if let Some(long) = part_names.iter().find(|part| part.chars().count() > max_length) {
        return Err(ValueError::new(named(
            errors::ERR_GROUP_COPY_NAME_TOO_LONG,
            &[(fill::NAME, long.as_str().into()), (fill::MOST, max_length.into())],
        )));
    }
    for (part, start) in part_names.iter().zip(&starts) {
        let mut copy = pattern.clone();
        let order: Vec<usize> = (*start..(*start + steps).min(count)).collect();
        copy.take_steps(&order)?;
        // The first part says the Words written, once; Words left out stay so in every part.
        if *start > 0 && copy.own(&WORDS).is_some() {
            copy.put(&WORDS, Some(Vec::new()));
        }
        (scope.setlist).add_item(SetSectionWords::PATTERNS, part, Item::Pattern(copy))?;
    }
    Ok(part_names)
}

/// The message naming a split's new patterns, the first few where it made many.
fn split_message(made: &[String]) -> String {
    let shown = listed(&made[..made.len().min(MAX_LISTED_SPLITS)]);
    if made.len() > MAX_LISTED_SPLITS {
        let words = [
            (fill::COUNT, made.len().into()),
            (fill::NAMES, shown.as_str().into()),
            (fill::MORE, (made.len() - MAX_LISTED_SPLITS).into()),
        ];
        return named(messages::MSG_SPLIT_CREATED_MANY, &words);
    }
    named(
        messages::MSG_SPLIT_CREATED,
        &[(fill::COUNT, made.len().into()), (fill::NAMES, shown.as_str().into())],
    )
}

/// Turns the melody upside down around the cursor's note, in the scale the pattern plays in.
fn invert_melody(
    scope: &mut EditScope<'_>,
    input: &mut ManipulationInput<'_>,
) -> Result<Outcome, Refused> {
    let target = input.target;
    let size = target
        .scale_size
        .ok_or_else(|| Refused::said(errors::ERR_MANIPULATION_NO_SCALE.to_string()))?;
    let (step, octave) = (target.step, target.default_octave);
    change_pattern(scope.setlist, target, |pattern| pattern.invert_melody(step, size, octave))?;
    Ok(Outcome::default())
}

/// Whether voice leading may move a chord's notes to another octave.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Octaves {
    Stay,
    Move,
}

/// Moves each chord's notes to the nearest of the chord before, in the first scale the pattern plays in.
fn lead_voices(
    scope: &mut EditScope<'_>,
    target: &WholePattern,
    octaves: Octaves,
) -> Result<Outcome, Refused> {
    if target.scale_size.is_none() {
        return Err(Refused::said(errors::ERR_MANIPULATION_NO_SCALE.to_string()));
    }
    let is_chord = |pattern: &Pattern, step: usize| {
        pattern.has_note(step) && value(pattern, PatternRowWords::CHORD, step).is_some()
    };
    let setlist = &*scope.setlist;
    let pattern = setlist.pattern(&target.name);
    let chords = pattern
        .map_or(0, |pattern| (0..target.steps).filter(|step| is_chord(pattern, *step)).count());
    if chords < MIN_CHORDS_TO_LEAD {
        return Err(Refused::said(errors::ERR_VOICE_LEADING_NEEDS_CHORDS.to_string()));
    }
    let Some(song) = setlist.song(&scope.song) else {
        return Ok(Outcome::default());
    };
    let Some(scale) = pattern_chord_scale(setlist, song, &target.name) else {
        return Ok(Outcome::default());
    };
    let octave = target.default_octave;
    let can_move = octaves == Octaves::Move;
    change_pattern(scope.setlist, target, |pattern| {
        apply_voice_leading(pattern, &scale, octave, can_move)
    })?;
    Ok(Outcome::default())
}
