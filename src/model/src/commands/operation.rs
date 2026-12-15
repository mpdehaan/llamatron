// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An operation: an edit of the set declared beside the object it changes, with the question it asks of what it acts
//! on and the change it makes once answered.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;

use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_resets::SoundReset;
use crate::commands::outcome::Outcome;
use crate::commands::prompt::{Answer, Choice, Prompt, Question, TextBox};
use crate::objects::ids::TrackId;
use crate::objects::pattern::whole_pattern::WholePattern;
use crate::objects::song::clipboard::{ArrangeItem, ArrangePlace, Taking};

/// What an operation acts on: the current song; a pattern as its page stands, the cursor on a step; what Arrange's
/// cursor is on, with whether the song is playing; a place on Arrange to paste what the clipboard holds, with how it
/// came there; an item a list shows, with whether the song is playing; the place of a new track, after a track or last,
/// with whether it goes among the drums; or a part of a sound to put back.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Song,
    Pattern(WholePattern),
    Arranged { place: ArrangePlace, is_playing: bool },
    Paste { item: ArrangeItem, taking: Taking, after: ArrangePlace },
    Listed { item: ListedItem, is_playing: bool },
    NewTrack { after: Option<TrackId>, is_drums: bool },
    Reset(SoundReset),
}

/// An operation asked of a target, with the answers its prompts were given so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub target: Target,
    pub answers: Vec<Answer>,
}

/// A question an operation asks once of its target, reading the set on the current song: none where it asks nothing of
/// this target; refused where it cannot be made whatever the answer.
type Asking<T> = fn(ReadScope<'_>, &Target) -> Result<Option<T>, Refused>;
/// The prompt an operation that asks more than once asks next of a request: none once it can be applied.
type NextPrompt = fn(ReadScope<'_>, &Request) -> Result<Option<Prompt>, Refused>;
/// The change an operation makes of a request answered, drawing what is random from a generator.
type Applying = fn(&mut EditScope<'_>, &Request, &mut MersenneTwister) -> Result<Outcome, Refused>;

/// What an operation asks before it is applied: nothing; once, a question answered YES, a choice among rows or a text
/// typed in a box; or prompts one after another, each depending on the answers before.
enum Prompting {
    Nothing,
    YesNo(Asking<Question>),
    Choice(Asking<Choice>),
    Text(Asking<TextBox>),
    Each(NextPrompt),
}

/// An operation: the title of the command it is, what it asks and its change.
pub struct Operation {
    pub title: &'static str,
    prompting: Prompting,
    applying: Applying,
}

impl Request {
    /// A request of a target, nothing answered yet.
    pub fn new(target: Target) -> Request {
        Request { target, answers: Vec::new() }
    }

    /// The pattern the request acts on; none for a request of anything else.
    pub fn pattern(&self) -> Option<&WholePattern> {
        match &self.target {
            Target::Pattern(pattern) => Some(pattern),
            _ => None,
        }
    }
}

impl Operation {
    /// An operation applied at once, asking nothing.
    pub const fn immediate(title: &'static str, applying: Applying) -> Operation {
        Operation { title, prompting: Prompting::Nothing, applying }
    }

    /// An operation asking a question once, applied when answered YES.
    pub const fn asks_yes_no(
        title: &'static str,
        question: Asking<Question>,
        applying: Applying,
    ) -> Operation {
        Operation { title, prompting: Prompting::YesNo(question), applying }
    }

    /// An operation asking once for a choice among rows, applied with the row's answer.
    pub const fn chooses_once(
        title: &'static str,
        choice: Asking<Choice>,
        applying: Applying,
    ) -> Operation {
        Operation { title, prompting: Prompting::Choice(choice), applying }
    }

    /// An operation asking once for a text typed in a box, applied with the text checked.
    pub const fn types_once(
        title: &'static str,
        text_box: Asking<TextBox>,
        applying: Applying,
    ) -> Operation {
        Operation { title, prompting: Prompting::Text(text_box), applying }
    }

    /// An operation asking its prompts one after another, each depending on the answers before.
    pub const fn asks_each(
        title: &'static str,
        next_prompt: NextPrompt,
        applying: Applying,
    ) -> Operation {
        Operation { title, prompting: Prompting::Each(next_prompt), applying }
    }

    /// The prompt asked next of a request; none once the operation can be applied. An operation asking once asks
    /// nothing more once answered.
    pub fn prompt(
        &self,
        scope: ReadScope<'_>,
        request: &Request,
    ) -> Result<Option<Prompt>, Refused> {
        let target = &request.target;
        match self.prompting {
            Prompting::Each(next_prompt) => next_prompt(scope, request),
            Prompting::Nothing => Ok(None),
            _ if !request.answers.is_empty() => Ok(None),
            Prompting::YesNo(question) => Ok(question(scope, target)?.map(Prompt::Confirm)),
            Prompting::Choice(choice) => Ok(choice(scope, target)?.map(Prompt::Choose)),
            Prompting::Text(text_box) => Ok(text_box(scope, target)?.map(Prompt::Type)),
        }
    }

    /// The change made to the set of a request answered; refused where it cannot be made.
    pub fn apply(
        &self,
        scope: &mut EditScope<'_>,
        request: &Request,
        random: &mut MersenneTwister,
    ) -> Result<Outcome, Refused> {
        (self.applying)(scope, request, random)
    }
}
