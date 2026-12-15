// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The munges' table: each munge of a pattern's Munge list one row, with its label, its group, what it needs of the
//! pattern, what it asks before it is made, and the change it makes through the pattern's own methods.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_strings::labels::{MungeGroup, MungeLabel};
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, messages, named, names};

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::commands::prompt::{Answer, Check, ChoiceRow, Prompt};
use crate::file::constants::file_format::{PatternRowWords, SetSectionWords};
use crate::objects::instrument::previews::is_preview;
use crate::objects::naming::{new_name, split_trailing_number, MAX_NAME_LENGTH};
use crate::objects::pattern::notes::{covering_notes, pattern_chord_scale, value};
use crate::objects::pattern::voice_leading::apply_voice_leading;
use crate::objects::pattern::whole_pattern::{other_pattern_names, WholePattern};
use crate::objects::pattern::{Pattern, MAX_STEPS, MIN_STEPS, SCALE_LENGTH};
use crate::objects::setlist::{Item, Setlist};
use crate::objects::track_type::TRACK_TYPE;

/// The fewest steps a roll or a split moves, and the steps a split's parts have unless told.
const MIN_ROLL: i64 = 1;
const SPLIT_STEPS: i64 = 16;
/// The most new patterns a split's message names.
const MAX_LISTED_SPLITS: usize = 8;
const MIN_CHORDS_TO_LEAD: usize = 2;
const MIN_STEPS_TO_REORDER: usize = 2;
const DOUBLED: usize = 2;

/// A munge: its label, its group, what it needs of the pattern (each need with the words refusing it), what it asks
/// and the change it makes.
pub struct Munge {
    pub label: &'static str,
    pub group: &'static str,
    needs: &'static [(Need, &'static str)],
    asks: Asks,
    make: Make,
}

/// What a munge needs of the pattern before it asks anything.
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

/// What a munge asks before it is made: nothing; a whole number between bounds, the box holding a first one where
/// it has one; or another pattern of the set.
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

/// The change a munge makes: of the pattern alone, the cursor staying where it is; or one that reads more of the set,
/// adds to it or moves the cursor.
enum Make {
    Pattern(
        fn(
            &mut Pattern,
            &mut MungeInput<'_>,
            &mut MersenneTwister,
        ) -> Result<(), NearestValueError>,
    ),
    Set(fn(&mut EditScope<'_>, &mut MungeInput<'_>) -> Result<Outcome, Refused>),
}

/// What a munge is made with: the pattern as its page stands, and the answer it was given.
pub struct MungeInput<'a> {
    target: &'a WholePattern,
    answer: Option<&'a Answer>,
}

/// Munge: the munges listed, each beside its group, the one chosen asking what it takes, then made.
pub static MUNGE: Operation = Operation::new(ActionTitle::MUNGE, munge_prompt, apply_munge);

/// Every munge, one row each.
pub static MUNGES: [Munge; 37] = [
    Munge::changing(MungeGroup::CLEAR, MungeLabel::CLEAR_ALL_BUT_PITCH, |pattern, _, _| {
        pattern.clear_all_but_pitch();
        Ok(())
    }),
    Munge::changing(MungeGroup::CLEAR, MungeLabel::CLEAR_CHORDS, |pattern, _, _| {
        pattern.clear_chords();
        Ok(())
    }),
    Munge::changing(MungeGroup::CLEAR, MungeLabel::CLEAR_STATEMENTS, |pattern, _, _| {
        pattern.clear_statements();
        Ok(())
    }),
    Munge {
        asks: Asks::Number {
            title: messages::MSG_CLEAR_EVERY_PROMPT,
            range: |target| up_to_steps(target, MIN_STEPS, errors::ERR_MUNGE_NUMBER_OUT_OF_RANGE),
            first: no_first,
        },
        ..Munge::changing(MungeGroup::CLEAR, MungeLabel::CLEAR_EVERY, |pattern, input, _| {
            pattern.clear_every(input.number())
        })
    },
    Munge {
        needs: &[(Need::StepAfter, errors::ERR_NOTHING_TO_CROP)],
        ..Munge::changing(MungeGroup::CLEAR, MungeLabel::CROP, |pattern, input, _| {
            pattern.set_steps(input.target.step as i128 + 1)
        })
    },
    Munge::making(MungeGroup::COPY, MungeLabel::COPY_BEFORE_TO_END, |scope, input| {
        copy_steps(scope, input.target, Copied { before: true, to_start: false })
    }),
    Munge::making(MungeGroup::COPY, MungeLabel::COPY_AFTER_TO_END, |scope, input| {
        copy_steps(scope, input.target, Copied { before: false, to_start: false })
    }),
    Munge::making(MungeGroup::COPY, MungeLabel::COPY_BEFORE_TO_START, |scope, input| {
        copy_steps(scope, input.target, Copied { before: true, to_start: true })
    }),
    Munge::making(MungeGroup::COPY, MungeLabel::COPY_AFTER_TO_START, |scope, input| {
        copy_steps(scope, input.target, Copied { before: false, to_start: true })
    }),
    Munge::making(MungeGroup::COPY, MungeLabel::MIRROR, |scope, input| {
        refuse_if_too_long(input.target.steps * DOUBLED)?;
        change_pattern(scope.setlist, input.target, Pattern::mirror)?;
        Ok(Outcome::default())
    }),
    Munge {
        asks: Asks::Pattern { title: messages::MSG_INTERLEAVE_CHOICE_TITLE },
        ..Munge::making(MungeGroup::OTHER_PATTERNS, MungeLabel::INTERLEAVE, |scope, input| {
            combine(scope, input, Combined::Interleave)
        })
    },
    Munge {
        asks: Asks::Pattern { title: messages::MSG_SPLICE_CHOICE_TITLE },
        ..Munge::making(MungeGroup::OTHER_PATTERNS, MungeLabel::SPLICE, |scope, input| {
            combine(scope, input, Combined::SpliceAfter)
        })
    },
    Munge {
        asks: Asks::Pattern { title: messages::MSG_SPLICE_BEFORE_CHOICE_TITLE },
        ..Munge::making(MungeGroup::OTHER_PATTERNS, MungeLabel::SPLICE_BEFORE, |scope, input| {
            combine(scope, input, Combined::SpliceBefore)
        })
    },
    Munge {
        asks: Asks::Pattern { title: messages::MSG_SPLICE_AT_CURSOR_CHOICE_TITLE },
        ..Munge::making(MungeGroup::OTHER_PATTERNS, MungeLabel::SPLICE_AT_CURSOR, |scope, input| {
            combine(scope, input, Combined::SpliceAtCursor)
        })
    },
    Munge {
        needs: &[
            (Need::OwnPattern, errors::ERR_PREVIEW_KEEPS_ITS_NAME),
            (Need::TwoSteps, errors::ERR_ONE_STEP),
        ],
        asks: Asks::Number {
            title: messages::MSG_SPLIT_PROMPT,
            range: |target| WholeRange {
                lowest: MIN_ROLL,
                highest: last_step(target),
                refusal: errors::ERR_SPLIT_OUT_OF_RANGE,
            },
            first: |target| Some(SPLIT_STEPS.min(last_step(target))),
        },
        ..Munge::making(MungeGroup::OTHER_PATTERNS, MungeLabel::SPLIT, split)
    },
    Munge::changing(MungeGroup::PITCH, MungeLabel::REVERSE_PITCHES, |pattern, _, _| {
        pattern.reverse_pitches();
        Ok(())
    }),
    Munge::changing(MungeGroup::PITCH, MungeLabel::RANDOMIZE_PITCHES, |pattern, _, random| {
        pattern.randomize_pitches(random);
        Ok(())
    }),
    Munge::making(MungeGroup::PITCH, MungeLabel::INVERT_MELODY, invert_melody),
    Munge::making(MungeGroup::PITCH, MungeLabel::VOICE_LEADING, |scope, input| {
        lead_voices(scope, input.target, Octaves::Stay)
    }),
    Munge::making(MungeGroup::PITCH, MungeLabel::VOICE_LEADING_OCTAVES, |scope, input| {
        lead_voices(scope, input.target, Octaves::Move)
    }),
    Munge {
        needs: &[(Need::StepAfter, errors::ERR_NOTHING_AFTER)],
        ..Munge::changing(MungeGroup::REORDER, MungeLabel::REVERSE_AFTER, |pattern, input, _| {
            pattern.reverse_after(input.target.step)
        })
    },
    Munge {
        needs: &[(Need::StepBefore, errors::ERR_NOTHING_BEFORE)],
        ..Munge::changing(MungeGroup::REORDER, MungeLabel::REVERSE_BEFORE, |pattern, input, _| {
            pattern.reverse_before(input.target.step)
        })
    },
    Munge {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Munge::changing(MungeGroup::REORDER, MungeLabel::REVERSE, |pattern, _, _| {
            pattern.reverse()
        })
    },
    Munge {
        needs: &[(Need::TwoSteps, errors::ERR_NOTHING_TO_PIVOT)],
        ..Munge::making(MungeGroup::REORDER, MungeLabel::PIVOT, |scope, input| {
            let mut moved = input.target.step;
            change_pattern(scope.setlist, input.target, |pattern| {
                pattern.pivot_around(input.target.step).map(|to| moved = to)
            })?;
            Ok(Outcome::at_step(Some(moved)))
        })
    },
    Munge {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Munge::changing(MungeGroup::REORDER, MungeLabel::RANDOMIZE, |pattern, _, random| {
            pattern.shuffle(random)
        })
    },
    Munge {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Munge::changing(
            MungeGroup::REORDER,
            MungeLabel::RANDOMIZE_AFTER,
            |pattern, input, random| pattern.shuffle_from(input.target.step, random),
        )
    },
    Munge {
        needs: &[(Need::TwoSteps, errors::ERR_ONE_STEP)],
        ..Munge::changing(
            MungeGroup::REORDER,
            MungeLabel::RANDOMIZE_BEFORE,
            |pattern, input, random| pattern.shuffle_through(input.target.step, random),
        )
    },
    Munge::changing(MungeGroup::RHYTHM, MungeLabel::JOIN_NOTES, |pattern, _, _| {
        pattern.join_repeated_notes();
        Ok(())
    }),
    Munge::changing(MungeGroup::RHYTHM, MungeLabel::DIVIDE_NOTES, |pattern, input, _| {
        let covering = covering_notes(pattern, input.target.step_size);
        pattern.divide_long_notes(&covering);
        Ok(())
    }),
    Munge::changing(MungeGroup::RHYTHM, MungeLabel::RANDOMIZE_RHYTHM, |pattern, _, random| {
        pattern.randomize_rhythm(random)
    }),
    Munge {
        asks: Asks::Number {
            title: messages::MSG_ROLL_LEFT_PROMPT,
            range: roll_range,
            first: no_first,
        },
        ..Munge::changing(MungeGroup::ROLL, MungeLabel::ROLL_LEFT, |pattern, input, _| {
            pattern.roll(input.number())
        })
    },
    Munge {
        asks: Asks::Number {
            title: messages::MSG_ROLL_RIGHT_PROMPT,
            range: roll_range,
            first: no_first,
        },
        ..Munge::changing(MungeGroup::ROLL, MungeLabel::ROLL_RIGHT, |pattern, input, _| {
            pattern.roll(-input.number())
        })
    },
    Munge {
        needs: &[(Need::StepBefore, errors::ERR_NOTHING_BEFORE)],
        ..Munge::changing(MungeGroup::ROLL, MungeLabel::ROLL_LEFT_AT_CURSOR, |pattern, input, _| {
            pattern.roll_through(input.target.step)
        })
    },
    Munge {
        needs: &[(Need::StepAfter, errors::ERR_NOTHING_AFTER)],
        ..Munge::changing(
            MungeGroup::ROLL,
            MungeLabel::ROLL_RIGHT_AT_CURSOR,
            |pattern, input, _| pattern.roll_from(input.target.step),
        )
    },
    Munge {
        asks: Asks::Number {
            title: messages::MSG_HUMANIZE_PROMPT,
            range: |_| WholeRange {
                lowest: MIN_VELOCITY,
                highest: MAX_VELOCITY,
                refusal: errors::ERR_MUNGE_NUMBER_OUT_OF_RANGE,
            },
            first: no_first,
        },
        ..Munge::changing(
            MungeGroup::VELOCITY_AND_CCS,
            MungeLabel::HUMANIZE_VELOCITY,
            |pattern, input, random| {
                pattern.humanize_velocity(input.number(), random);
                Ok(())
            },
        )
    },
    Munge::changing(MungeGroup::VELOCITY_AND_CCS, MungeLabel::SMOOTH_VELOCITY, |pattern, _, _| {
        pattern.smooth_velocity();
        Ok(())
    }),
    Munge::changing(MungeGroup::VELOCITY_AND_CCS, MungeLabel::SMOOTH_CCS, |pattern, _, _| {
        pattern.smooth_ccs();
        Ok(())
    }),
];

impl Munge {
    /// A munge that changes the pattern alone, needing and asking nothing.
    const fn changing(
        group: &'static str,
        label: &'static str,
        change: fn(
            &mut Pattern,
            &mut MungeInput<'_>,
            &mut MersenneTwister,
        ) -> Result<(), NearestValueError>,
    ) -> Munge {
        Munge { label, group, needs: &[], asks: Asks::Nothing, make: Make::Pattern(change) }
    }

    /// A munge that reads more of the set, adds to it or moves the cursor, needing and asking nothing.
    const fn making(
        group: &'static str,
        label: &'static str,
        make: fn(&mut EditScope<'_>, &mut MungeInput<'_>) -> Result<Outcome, Refused>,
    ) -> Munge {
        Munge { label, group, needs: &[], asks: Asks::Nothing, make: Make::Set(make) }
    }

    /// The munge of a label.
    pub fn named(label: &str) -> Option<&'static Munge> {
        MUNGES.iter().find(|munge| munge.label == label)
    }

    /// Every munge under its group's heading, as the munges' list shows them: the groups by heading, each group's
    /// munges by label, whatever their letters' case.
    pub fn groups() -> Vec<(&'static str, Vec<&'static Munge>)> {
        let mut groups: Vec<(&str, Vec<&Munge>)> = Vec::new();
        for munge in &MUNGES {
            match groups.iter_mut().find(|(group, _)| *group == munge.group) {
                Some((_, munges)) => munges.push(munge),
                None => groups.push((munge.group, vec![munge])),
            }
        }
        groups.sort_by_key(|(heading, _)| *heading);
        for (_, munges) in &mut groups {
            munges.sort_by_key(|munge| munge.label.to_lowercase());
        }
        groups
    }

    /// What the munge asks of a pattern before it is made: a whole number typed, the box holding a first one where the
    /// munge gives one, or another pattern chosen; none where it asks nothing. Refused where it cannot be made whatever
    /// the answer.
    pub fn prompt(
        &self,
        setlist: &Setlist,
        target: &WholePattern,
    ) -> Result<Option<Prompt>, Refused> {
        if let Some((_, refusal)) = self.needs.iter().find(|(need, _)| !need.is_met(target)) {
            return Err(Refused::said(refusal.to_string()));
        }
        match &self.asks {
            Asks::Nothing => Ok(None),
            Asks::Number { title, range, first } => Ok(Some(Prompt::Type {
                title,
                first_text: first(target).map(|first| first.to_string()).unwrap_or_default(),
                check: Check::Whole(range(target)),
            })),
            Asks::Pattern { title } => {
                let names = other_pattern_names(setlist, &target.name);
                if names.is_empty() {
                    return Err(Refused::said(errors::ERR_NO_OTHER_PATTERNS.to_string()));
                }
                let rows = names.into_iter().map(|name| ChoiceRow {
                    cells: vec![name.clone()],
                    answer: Answer::Name(name),
                });
                Ok(Some(Prompt::Choose { title, rows: rows.collect() }))
            }
        }
    }

    /// Makes the munge of a pattern with the answer it asked for, drawing what is random from a generator; refused,
    /// the set as it was, where it cannot be made.
    pub fn make(
        &self,
        scope: &mut EditScope<'_>,
        mut input: MungeInput<'_>,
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

impl<'a> MungeInput<'a> {
    pub fn new(target: &'a WholePattern, answer: Option<&'a Answer>) -> MungeInput<'a> {
        MungeInput { target, answer }
    }

    /// The number the munge was given, none counting as 0.
    fn number(&self) -> i64 {
        match self.answer {
            Some(Answer::Number(number)) => *number,
            _ => 0,
        }
    }
}

/// Munge's prompts: the munges listed, each beside its group, choosing one giving its label; then what the munge
/// chosen asks.
fn munge_prompt(setlist: &Setlist, request: &Request) -> Result<Option<Prompt>, Refused> {
    let Target::Pattern(pattern) = &request.target;
    match request.answers.as_slice() {
        [] => Ok(Some(Prompt::Choose { title: messages::MSG_MUNGE_TITLE, rows: munge_rows() })),
        [chosen] => chosen_munge(chosen).map_or(Ok(None), |munge| munge.prompt(setlist, pattern)),
        _ => Ok(None),
    }
}

/// Every munge, by its group, as a row of Munge's list: its label beside its group.
fn munge_rows() -> Vec<ChoiceRow> {
    let munges = Munge::groups().into_iter().flat_map(|(_, munges)| munges);
    let rows = munges.map(|munge| ChoiceRow {
        cells: vec![munge.label.to_string(), munge.group.to_string()],
        answer: Answer::Word(munge.label),
    });
    rows.collect()
}

/// The munge an answer chose, by its label.
fn chosen_munge(answer: &Answer) -> Option<&'static Munge> {
    match answer {
        Answer::Word(label) => Munge::named(label),
        _ => None,
    }
}

/// Munge made: the munge chosen, with the answer it asked for.
fn apply_munge(
    scope: &mut EditScope<'_>,
    request: &Request,
    random: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Pattern(pattern) = &request.target;
    let Some((munge, asked)) = request
        .answers
        .split_first()
        .and_then(|(chosen, asked)| chosen_munge(chosen).map(|munge| (munge, asked.first())))
    else {
        return Ok(Outcome::default());
    };
    munge.make(scope, MungeInput::new(pattern, asked), random)
}

/// The pattern's last step, counted from 0.
fn last_step(target: &WholePattern) -> i64 {
    target.steps.saturating_sub(1) as i64
}

/// The numbers from a lowest to the pattern's count of steps.
fn up_to_steps(target: &WholePattern, lowest: i64, refusal: &'static str) -> WholeRange {
    WholeRange { lowest, highest: target.steps as i64, refusal }
}

fn roll_range(target: &WholePattern) -> WholeRange {
    up_to_steps(target, MIN_ROLL, errors::ERR_ROLL_OUT_OF_RANGE)
}

fn no_first(_: &WholePattern) -> Option<i64> {
    None
}

/// Changes the pattern through its own methods; refused, the pattern as it was, where they refuse. A name the set
/// holds no pattern by changes nothing.
fn change_pattern(
    setlist: &mut Setlist,
    target: &WholePattern,
    change: impl FnOnce(&mut Pattern) -> Result<(), NearestValueError>,
) -> Result<(), Refused> {
    let Some(pattern) = setlist.pattern_mut(&target.name) else {
        return Ok(());
    };
    let mut changed = pattern.clone();
    change(&mut changed).map_err(|problem| Refused::said(problem.error.into_message()))?;
    *pattern = changed;
    Ok(())
}

/// Refused where a munge would leave the pattern more steps than a pattern has.
fn refuse_if_too_long(steps: usize) -> Result<(), Refused> {
    if steps > MAX_STEPS as usize {
        let words = [(fill::STEPS, steps.into()), (fill::MOST, MAX_STEPS.into())];
        return Err(Refused::said(named(errors::ERR_MUNGE_TOO_MANY_STEPS, &words)));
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

/// Interleaves or splices another pattern of the same kind into the pattern; the cursor stays on its note.
fn combine(
    scope: &mut EditScope<'_>,
    input: &MungeInput<'_>,
    combined: Combined,
) -> Result<Outcome, Refused> {
    let target = input.target;
    let Some(Answer::Name(other)) = input.answer else {
        return Ok(Outcome::default());
    };
    let Some(other) = scope.setlist.pattern(other).cloned() else {
        return Ok(Outcome::default());
    };
    if other.get(&TRACK_TYPE) != target.kind {
        return Err(Refused::said(errors::ERR_INTERLEAVE_DRUM_MISMATCH.to_string()));
    }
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
fn split(scope: &mut EditScope<'_>, input: &mut MungeInput<'_>) -> Result<Outcome, Refused> {
    let made =
        split_pattern(scope, &input.target.name, input.number() as usize).map_err(Refused::said)?;
    Ok(Outcome::with_notice(messages::MSG_SPLIT_TITLE, vec![split_message(&made)]))
}

fn split_pattern(
    scope: &mut EditScope<'_>,
    name: &str,
    steps: usize,
) -> Result<Vec<String>, String> {
    let pattern = scope.setlist.pattern(name).cloned().ok_or_else(|| {
        named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &[(fill::NAME, name.into())])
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
        return Err(named(
            errors::ERR_GROUP_COPY_NAME_TOO_LONG,
            &[(fill::NAME, long.as_str().into()), (fill::MOST, max_length.into())],
        ));
    }
    let mut changed = scope.setlist.clone();
    for (part, start) in part_names.iter().zip(&starts) {
        let mut copy = pattern.clone();
        let order: Vec<usize> = (*start..(*start + steps).min(count)).collect();
        copy.take_steps(&order).map_err(|problem| problem.error.into_message())?;
        changed
            .add_item(SetSectionWords::PATTERNS, part, Item::Pattern(copy))
            .map_err(ValueError::into_message)?;
    }
    *scope.setlist = changed;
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

/// Turns the melody upside down around the cursor's note, in the scale the pattern plays in or is written for.
fn invert_melody(
    scope: &mut EditScope<'_>,
    input: &mut MungeInput<'_>,
) -> Result<Outcome, Refused> {
    let target = input.target;
    let pattern = scope.setlist.pattern(&target.name);
    let written = pattern.and_then(|pattern| pattern.own(&SCALE_LENGTH));
    let size = target
        .scale_size
        .or(written)
        .ok_or_else(|| Refused::said(errors::ERR_MUNGE_NO_SCALE.to_string()))?;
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
        return Err(Refused::said(errors::ERR_MUNGE_NO_SCALE.to_string()));
    }
    let is_chord = |pattern: &Pattern, step: usize| {
        value(pattern, PatternRowWords::DEGREE, step).is_some()
            && value(pattern, PatternRowWords::CHORD, step).is_some()
    };
    let setlist = &*scope.setlist;
    let pattern = setlist.pattern(&target.name);
    let chords = pattern
        .map_or(0, |pattern| (0..target.steps).filter(|step| is_chord(pattern, *step)).count());
    if chords < MIN_CHORDS_TO_LEAD {
        return Err(Refused::said(errors::ERR_VOICE_LEADING_NEEDS_CHORDS.to_string()));
    }
    let Some(song) = setlist.song(scope.song) else {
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
