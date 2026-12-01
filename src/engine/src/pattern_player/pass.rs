// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One pass through a pattern, as its steps are played: what stays the same for every step, what the steps played so
//! far add up to, and the step the pass has reached.

use llamatron_math::Rational;

use crate::clip::Control;
use crate::keyswitch::SwitchedSlots;
use crate::order::DrawnWhenAsked;
use crate::pattern_player::step_values::{PatternSteps, StatementKind, StepValues};
use crate::pattern_player::ties::tied;
use crate::pattern_player::StepDraws;
use crate::registers::{holds, Registers, Values};
use crate::sound::Sound;
use crate::units::DRAW_COUNT;

/// What a pass keeps the same for every step: where it starts in the clip, the registers its statements read, its
/// pattern's steps and what each one draws, how long a step and the whole pass last, and what the pass does and does not
/// do.
pub(super) struct PassPlan<'p> {
    pub(super) start: Rational,
    pub(super) registers: &'p Registers,
    pub(super) steps: &'p PatternSteps,
    /// What each step draws, or None for a pass that draws nothing.
    pub(super) step_draws: Option<Vec<StepDraws>>,
    pub(super) step_length: Rational,
    pub(super) pass_length: Rational,
    pub(super) drum: bool,
    /// Where the pass is in the song, for messages.
    pub(super) where_: &'p str,
    /// Whether the clip plays the pass, which then grabs and changes the registers; the pass a morph aims at does
    /// neither.
    pub(super) played: bool,
    /// Whether the pass's steps add what the draws hold to their notes and velocities.
    pub(super) draws: bool,
    /// Whether any step reads the registers, for a statement or a draw.
    pub(super) uses_registers: bool,
    /// Whether the pass only counts what its steps draw.
    pub(super) counting: bool,
}

/// A step as the pass reaches it: its values, its places in its pattern and in the pass's order, and when it starts,
/// in the pass and in the clip.
#[derive(Clone, Copy)]
pub(super) struct StepNow<'v> {
    pub(super) values: &'v StepValues,
    /// The step's place in its pattern.
    pub(super) step: usize,
    /// The step's place in the order the pass plays its steps in.
    pub(super) slot: usize,
    pub(super) time: Rational,
    pub(super) moment: Rational,
}

impl StepNow<'_> {
    /// Whether the step is the first the pass plays.
    fn is_first(&self) -> bool {
        self.slot == 0
    }
}

/// How a step leaves the pass: going on to the next step, starting the pattern over, or stopping the clip.
pub(super) enum StepEnd {
    GoesOn,
    Restarts,
    Stops,
}

/// What the draws add to a step: scale notes to its note, and velocity.
#[derive(Default)]
pub(super) struct DrawsAdded {
    pub(super) note: i64,
    pub(super) velocity: i64,
}

impl PassPlan<'_> {
    /// The step at a slot of the pass's order.
    pub(super) fn step_now(&self, slot: usize, step: usize) -> StepNow<'_> {
        let time = self.step_length * Rational::whole(slot as i128);
        StepNow {
            values: &self.steps.values[step],
            step,
            slot,
            time,
            moment: self.start + time,
        }
    }

    /// Take every draw a step takes, before its statements read the values: the step's one draw from each.
    pub(super) fn take_draws(&self, now: &StepNow<'_>) {
        let Some(drawing) = self.step_draws.as_ref().map(|steps| &steps[now.step]) else {
            return;
        };
        if !drawing.drawn.is_empty() || !drawing.resets.is_empty() {
            let first = now.is_first();
            self.registers
                .before_statements(now.moment, &drawing.drawn, &drawing.resets, first);
        }
    }

    /// Whether a step's statement of a kind holds, read before the step changes anything.
    fn statement_holds(&self, now: &StepNow<'_>, kind: StatementKind) -> bool {
        let Some(statement) = now.values.statement(kind) else {
            return false;
        };
        holds(
            statement,
            self.registers.before_step(now.moment, now.is_first()),
        )
    }

    /// How a step's statements cut the pass short, if they do: stop is read before restart; a morph's target is never
    /// cut short, and the first step played never starts the pattern over, which would take no time.
    pub(super) fn cut_by(&self, now: &StepNow<'_>) -> Option<StepEnd> {
        if !self.played {
            return None;
        }
        if self.statement_holds(now, StatementKind::Stop) {
            return Some(StepEnd::Stops);
        }
        if !now.is_first() && self.statement_holds(now, StatementKind::Restart) {
            return Some(StepEnd::Restarts);
        }
        None
    }

    /// Whether a step's statement mutes it; a pass that only counts plays every step.
    pub(super) fn is_muted(&self, now: &StepNow<'_>) -> bool {
        !self.counting && self.statement_holds(now, StatementKind::Mute)
    }

    /// What the draws hold as a step starts, or nothing for a pass no step of which reads them.
    pub(super) fn draws_at(&self, now: &StepNow<'_>) -> Values {
        if self.uses_registers {
            self.registers.at_step(now.moment)
        } else {
            [0; DRAW_COUNT]
        }
    }

    /// What the draws add to a step's note and velocity; a drum's note is never moved.
    pub(super) fn added_by_draws(&self, values: &StepValues, current: &Values) -> DrawsAdded {
        if !self.draws {
            return DrawsAdded::default();
        }
        let velocity = (0..DRAW_COUNT)
            .map(|name| current[name] * values.velocity_adds[name])
            .sum::<i64>();
        if self.drum {
            return DrawsAdded { note: 0, velocity };
        }
        let note = (0..DRAW_COUNT)
            .map(|name| current[name] * values.note_adds[name])
            .sum::<i64>();
        DrawsAdded { note, velocity }
    }
}

/// What the steps of a pass played so far: what each sounds, when it starts in the pass, as a note or chord for each
/// ratchet; the CC values and the keyswitch slots; which sound and which keyswitch a tie would lengthen; how many ties
/// the pass started with; and the draws of the steps' Probability, which each step that plays takes from.
pub(super) struct PassSoFar<'r> {
    pub(super) rolls: &'r mut DrawnWhenAsked,
    pub(super) sounding: Vec<(Rational, Vec<Sound>)>,
    pub(super) controls: Vec<Control>,
    pub(super) keyswitches: Vec<SwitchedSlots>,
    pub(super) tied_to: Option<usize>,
    switch_tied_to: Option<usize>,
    pub(super) leading_ties: usize,
}

impl<'r> PassSoFar<'r> {
    /// A pass with nothing played yet.
    pub(super) fn new(rolls: &'r mut DrawnWhenAsked) -> PassSoFar<'r> {
        PassSoFar {
            rolls,
            sounding: Vec::new(),
            controls: Vec::new(),
            keyswitches: Vec::new(),
            tied_to: None,
            switch_tied_to: None,
            leading_ties: 0,
        }
    }

    /// The CC values a step sends, which a step with no note can send too.
    pub(super) fn add_controls(&mut self, now: &StepNow<'_>) {
        for (lane, value) in now.values.cc.iter().enumerate() {
            if let Some(value) = value {
                self.controls.push(Control {
                    time: now.time,
                    number: lane as i64,
                    value: *value,
                    slide: now.values.slide,
                });
            }
        }
    }

    /// A tie: the sound before it, and its keyswitch, last to the tie's end; a tie with no sound before it in the pass
    /// is one of the ties the pass starts with, where no other step came first.
    pub(super) fn hold_tie(&mut self, now: &StepNow<'_>, end: Rational) {
        let Some(place) = self.tied_to else {
            if now.slot == self.leading_ties {
                self.leading_ties += 1;
            }
            return;
        };
        self.sounding[place] = tied(&self.sounding[place], end);
        if let Some(switch) = self.switch_tied_to {
            self.keyswitches[switch].end = end;
        }
    }

    /// The keyswitch slots of a step that plays, which last as long as its note is written, whatever the note's
    /// probability or conditions decide; a step with none leaves no keyswitch for a tie to lengthen.
    pub(super) fn switch_on(&mut self, now: &StepNow<'_>, gate: Rational) {
        self.switch_tied_to = None;
        if now.values.keyswitch.is_empty() {
            return;
        }
        self.switch_tied_to = Some(self.keyswitches.len());
        self.keyswitches.push(SwitchedSlots {
            start: now.time,
            end: now.time + gate,
            slots: now.values.keyswitch.clone(),
        });
    }
}
