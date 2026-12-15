// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An operation: an edit of the set declared beside the object it changes, with the prompts it asks of what it acts
//! on and the change it makes once answered.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;

use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_resets::SoundReset;
use crate::commands::outcome::Outcome;
use crate::commands::prompt::{Answer, Prompt};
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

/// The prompt an operation asks next of a request, reading the set on the current song: none once it can be applied;
/// refused where it cannot be made whatever the answer.
type Prompting = fn(ReadScope<'_>, &Request) -> Result<Option<Prompt>, Refused>;
/// The change an operation makes of a request answered, drawing what is random from a generator.
type Applying = fn(&mut EditScope<'_>, &Request, &mut MersenneTwister) -> Result<Outcome, Refused>;

/// An operation: the title of the command it is, its prompts and its change.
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
    pub const fn new(title: &'static str, prompting: Prompting, applying: Applying) -> Operation {
        Operation { title, prompting, applying }
    }

    /// The prompt asked next of a request; none once the operation can be applied.
    pub fn prompt(
        &self,
        scope: ReadScope<'_>,
        request: &Request,
    ) -> Result<Option<Prompt>, Refused> {
        (self.prompting)(scope, request)
    }

    /// The change made to the set of a request answered; refused, the set as it was, where it cannot be made.
    pub fn apply(
        &self,
        scope: &mut EditScope<'_>,
        request: &Request,
        random: &mut MersenneTwister,
    ) -> Result<Outcome, Refused> {
        (self.applying)(scope, request, random)
    }
}
