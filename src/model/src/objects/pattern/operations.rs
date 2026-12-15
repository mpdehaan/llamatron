// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The operations of a whole pattern but its munges: Size, Load over, and Reconfigure, which lists Load over and the
//! pattern's settings it asks, each choice running its own operation.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::typed::WholeRange;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::spoken::as_words;
use llamatron_strings::text::fill;
use llamatron_strings::text::marks::MSG_ANY_SCALE_LENGTH;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, legends, messages, named};

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::PatternRef;
use crate::commands::operation::{Operation, Request};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::commands::prompt::{Answer, Check, ChoiceRow, Prompt};
use crate::fields::field_edits::FieldEdit;
use crate::objects::choices::step_direction::StepDirection;
use crate::objects::instrument::previews::preview_instrument;
use crate::objects::pattern::notes::{scales_of_pattern, shown_pattern_name};
use crate::objects::pattern::whole_pattern::{
    change_pattern, choose_pattern, patterns_to_load_over, WholePattern,
};
use crate::objects::pattern::{
    Pattern, DIRECTION, GROUP, MAX_SCALE_LENGTH, MAX_STEPS, MIN_SCALE_LENGTH, MIN_STEPS,
    SCALE_LENGTH, STEP_SIZE, TIME_SIGNATURE,
};
use crate::objects::setlist::uses::counted;
use crate::objects::setlist::Setlist;

/// The steps a pattern may have, as Size asks for them.
pub const STEPS_RANGE: WholeRange =
    WholeRange { lowest: MIN_STEPS, highest: MAX_STEPS, refusal: errors::ERR_STEPS_OUT_OF_RANGE };

/// Size: the steps asked, the pattern's own in the box first, then whether to cut steps that hold anything.
pub static SIZE: Operation = Operation::new(ActionTitle::SIZE, size_prompt, apply_size);

/// Load over: the set's other patterns of the pattern's kind listed, then whether to replace the notes it has.
pub static LOAD_OVER: Operation =
    Operation::new(ActionTitle::LOAD_OVER, load_over_prompt, apply_load_over);

/// Reconfigure: what it changes listed, the one chosen asking its own prompts.
pub static RECONFIGURE: Operation =
    Operation::new(ActionTitle::RECONFIGURE, reconfigure_prompt, apply_reconfigure);

/// A choice of Reconfigure's list: its label, the operation it runs, and whether only a melodic pattern offers it.
pub struct Reconfiguration {
    pub label: &'static str,
    operation: &'static Operation,
    is_melodic_only: bool,
}

/// What Reconfigure lists, in its order.
pub static RECONFIGURATIONS: [Reconfiguration; 5] = [
    Reconfiguration::new(legends::MSG_LOAD_OVER_WHAT, &LOAD_OVER, false),
    Reconfiguration::new(legends::MSG_STEP_SIZE_WHAT, &STEP_SIZE_ASKED, false),
    Reconfiguration::new(legends::MSG_TIME_SIGNATURE_WHAT, &TIME_SIGNATURE_ASKED, false),
    Reconfiguration::new(legends::MSG_DIRECTION_WHAT, &DIRECTION_ASKED, false),
    Reconfiguration::new(legends::MSG_SCALE_LENGTH_WHAT, &SCALE_LENGTH_ASKED, true),
];

static STEP_SIZE_ASKED: Operation =
    Operation::new(ActionTitle::RECONFIGURE, step_size_prompt, |scope, request, _| {
        edit_setting(scope, request, STEP_SIZE.id(), typed_edit)
    });
static TIME_SIGNATURE_ASKED: Operation =
    Operation::new(ActionTitle::RECONFIGURE, time_signature_prompt, |scope, request, _| {
        edit_setting(scope, request, TIME_SIGNATURE.id(), typed_edit)
    });
static DIRECTION_ASKED: Operation =
    Operation::new(ActionTitle::RECONFIGURE, direction_prompt, |scope, request, _| {
        edit_setting(scope, request, DIRECTION.id(), |answer| match answer {
            Answer::Word(word) => FieldEdit::Choose(Some(word)),
            _ => FieldEdit::Choose(None),
        })
    });
static SCALE_LENGTH_ASKED: Operation =
    Operation::new(ActionTitle::RECONFIGURE, scale_length_prompt, |scope, request, _| {
        edit_setting(scope, request, SCALE_LENGTH.id(), typed_edit)
    });

impl Reconfiguration {
    const fn new(
        label: &'static str,
        operation: &'static Operation,
        is_melodic_only: bool,
    ) -> Reconfiguration {
        Reconfiguration { label, operation, is_melodic_only }
    }

    /// The choices Reconfigure offers a pattern.
    pub fn offered(target: &WholePattern) -> impl Iterator<Item = &'static Reconfiguration> {
        let is_drum = target.kind.is_drum();
        RECONFIGURATIONS.iter().filter(move |choice| !choice.is_melodic_only || !is_drum)
    }

    /// The choice an answer chose, by its label.
    fn chosen(answer: &Answer) -> Option<&'static Reconfiguration> {
        RECONFIGURATIONS.iter().find(|choice| *answer == Answer::Word(choice.label))
    }
}

/// The pattern a request acts on, as the set holds it.
fn pattern_in<'a>(setlist: &'a Setlist, request: &Request) -> Option<&'a Pattern> {
    setlist.pattern(&request.pattern()?.name)
}

/// The pattern's steps asked, then, where cutting to them loses steps that hold anything, whether to.
fn size_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let Some(target) = request.pattern() else { return Ok(None) };
    Ok(match request.answers.as_slice() {
        [] => Some(Prompt::Type {
            title: messages::MSG_STEPS_PROMPT.to_string(),
            first_text: target.steps.to_string(),
            check: Check::Whole(STEPS_RANGE),
        }),
        [Answer::Number(steps)] => {
            let pattern = setlist.pattern(&target.name);
            let lost =
                pattern.map_or(0, |pattern| pattern.steps_with_anything_from(*steps as usize));
            (lost > 0).then(|| Prompt::confirm(counted(lost, messages::MSG_SHORTEN_QUESTION)))
        }
        _ => None,
    })
}

fn apply_size(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    if let (Some(Answer::Number(steps)), Some(target)) =
        (request.answers.first(), request.pattern())
    {
        change_pattern(scope.setlist, target, |pattern| pattern.set_steps(i128::from(*steps)))?;
    }
    Ok(Outcome::default())
}

/// The patterns that may be loaded over the pattern listed, refused where there are none; then, where it has notes they
/// would replace, whether to.
fn load_over_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let Some(WholePattern { name, .. }) = request.pattern() else { return Ok(None) };
    let shown = shown_pattern_name(setlist, name);
    match request.answers.as_slice() {
        [] => {
            let title =
                named(messages::MSG_LOAD_OVER_CHOICE_TITLE, &[(fill::NAME, shown.as_str().into())]);
            choose_pattern(&title, patterns_to_load_over(setlist, name)).map(Some)
        }
        [Answer::Name(other)] => {
            let has_notes = setlist.pattern(name).is_some_and(Pattern::has_note_steps);
            let words = [(fill::NAME, shown.as_str().into()), (fill::OTHER, other.as_str().into())];
            Ok(has_notes.then(|| Prompt::confirm(named(messages::MSG_LOAD_OVER_QUESTION, &words))))
        }
        _ => Ok(None),
    }
}

/// The pattern chosen loaded over the pattern, a preview taking the scale the other plays in; the cursor on the
/// rows' top.
fn apply_load_over(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(Answer::Name(other)), Some(target)) = (request.answers.first(), request.pattern())
    else {
        return Ok(Outcome::default());
    };
    let scale = scope.read_scope().and_then(|read| {
        let is_drum = read.setlist().pattern(other).is_some_and(Pattern::is_drum);
        let scales = scales_of_pattern(read.setlist(), read.song(), other);
        scales.into_iter().next().filter(|_| !is_drum)
    });
    load_pattern_over(scope.setlist, &target.name, other, scale.as_deref())?;
    Ok(Outcome::at(FocusAfter::Top))
}

/// Replaces a pattern with a copy of another. A preview also takes the scale that the other plays in.
pub fn load_pattern_over(
    setlist: &mut Setlist,
    name: &str,
    other: &str,
    scale: Option<&str>,
) -> Result<(), Refused> {
    let Some(mut copy) = setlist.pattern(other).cloned() else {
        let words = [(fill::NAME, other.into())];
        return Err(Refused::said(named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &words)));
    };
    if let Some(instrument) = preview_instrument(name) {
        let scale = scale.and_then(|scale| setlist.named_scale(scale).cloned());
        // A preview pattern is in no group.
        copy.unset(&GROUP);
        // A preview pattern is no setting the instrument refuses.
        let _ = setlist.change_instrument(instrument, |held| {
            held.set_preview(copy, scale);
            Ok(())
        });
        return Ok(());
    }
    if let Some(pattern) = setlist.pattern_mut(name) {
        *pattern = copy;
    }
    Ok(())
}

/// What Reconfigure changes listed; then the prompts of the operation chosen, given the answers after the choice.
fn reconfigure_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let Some(target) = request.pattern() else { return Ok(None) };
    let Some((chosen, rest)) = request.answers.split_first() else {
        let rows = Reconfiguration::offered(target).map(|choice| ChoiceRow {
            cells: vec![choice.label.to_string()],
            answer: Answer::Word(choice.label),
        });
        return Ok(Some(Prompt::choose(messages::MSG_RECONFIGURE_TITLE, rows.collect())));
    };
    match Reconfiguration::chosen(chosen) {
        Some(choice) => choice.operation.prompt(scope, &chosen_request(request, rest)),
        None => Ok(None),
    }
}

fn apply_reconfigure(
    scope: &mut EditScope<'_>,
    request: &Request,
    random: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((chosen, rest)) = request.answers.split_first() else {
        return Ok(Outcome::default());
    };
    match Reconfiguration::chosen(chosen) {
        Some(choice) => choice.operation.apply(scope, &chosen_request(request, rest), random),
        None => Ok(Outcome::default()),
    }
}

/// The request of the operation chosen: the same target, with the answers given after the choice.
fn chosen_request(request: &Request, rest: &[Answer]) -> Request {
    Request { target: request.target.clone(), answers: rest.to_vec() }
}

/// A text asked once under a title, the box holding the pattern's own value of a setting first.
fn ask_text(
    request: &Request,
    title: &str,
    own: impl FnOnce(&Pattern) -> Option<String>,
    setlist: &Setlist,
) -> Option<Prompt> {
    let first_text = pattern_in(setlist, request).and_then(own).unwrap_or_default();
    request.answers.is_empty().then(|| Prompt::Type {
        title: title.to_string(),
        first_text,
        check: Check::Text,
    })
}

fn step_size_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let own = |pattern: &Pattern| pattern.own(&STEP_SIZE).map(|size| size.to_string());
    Ok(ask_text(request, messages::MSG_STEP_SIZE_PROMPT, own, setlist))
}

fn time_signature_prompt(
    scope: ReadScope<'_>,
    request: &Request,
) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let own = |pattern: &Pattern| pattern.own(&TIME_SIGNATURE).map(|signature| signature.to_text());
    Ok(ask_text(request, messages::MSG_TIME_SIGNATURE_PROMPT, own, setlist))
}

/// The directions listed by their words and what each does, the cursor on the pattern's.
fn direction_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let Some(pattern) = pattern_in(setlist, request) else { return Ok(None) };
    let rows = StepDirection::ALL.iter().map(|direction| ChoiceRow {
        cells: vec![as_words(direction.word()), direction.description().to_string()],
        answer: Answer::Word(direction.word()),
    });
    let current = pattern.get(&DIRECTION).index();
    Ok(request.answers.is_empty().then(|| Prompt::Choose {
        title: messages::MSG_PLAY_DIRECTION_TITLE.to_string(),
        rows: rows.collect(),
        current,
    }))
}

/// Any length, then each length of scale a pattern may be written for, the cursor on the pattern's own.
fn scale_length_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let setlist = scope.setlist();
    let Some(pattern) = pattern_in(setlist, request) else { return Ok(None) };
    let lengths = MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH;
    let own = pattern.own(&SCALE_LENGTH);
    let current =
        own.and_then(|own| lengths.clone().position(|length| length == own)).map_or(0, |at| at + 1);
    let any = ChoiceRow {
        cells: vec![MSG_ANY_SCALE_LENGTH.to_string()],
        answer: Answer::Word(MSG_ANY_SCALE_LENGTH),
    };
    let rows = std::iter::once(any).chain(lengths.map(|length| ChoiceRow {
        cells: vec![length.to_string()],
        answer: Answer::Text(length.to_string()),
    }));
    Ok(request.answers.is_empty().then(|| Prompt::Choose {
        title: messages::MSG_SCALE_LENGTH_TITLE.to_string(),
        rows: rows.collect(),
        current,
    }))
}

/// A setting of the pattern changed as its field changes it, by the edit the answer gives; refused in the setting's
/// own words, nothing changed.
fn edit_setting(
    scope: &mut EditScope<'_>,
    request: &Request,
    setting: SettingId,
    edit: fn(&Answer) -> FieldEdit<'_>,
) -> Result<Outcome, Refused> {
    let (Some(answer), Some(target)) = (request.answers.first(), request.pattern()) else {
        return Ok(Outcome::default());
    };
    let rows = PatternRef { name: target.name.clone() };
    rows.edit(scope, setting, edit(answer))?;
    Ok(Outcome::default())
}

/// The edit a text gives, as typed in the setting's box; any other answer, such as a choice of any length, clears the
/// setting.
fn typed_edit(answer: &Answer) -> FieldEdit<'_> {
    match answer {
        Answer::Text(text) => FieldEdit::Type(text),
        _ => FieldEdit::Choose(None),
    }
}
