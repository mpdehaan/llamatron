// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page's edits of the whole pattern by keys, as the tracker's makes them, each through the session and
//! one undo step: Size (S) asks the steps, and before cutting steps that hold anything; Munge (M) lists every munge by
//! its group, then asks the number or the other pattern a munge takes; Reconfigure (R) lists Load over, Step size, Time
//! signature, Direction and, on a melodic pattern, Scale length; Load over (O) lists the patterns of its kind, and asks
//! before replacing notes. A refusal shows in the status; a split's new patterns are named in a dialog.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::PatternRef;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::pattern::munge_table::{
    Munge, MungeAnswer, MungeInput, MungeQuestion,
};
use llamatron_model::objects::pattern::notes::shown_pattern_name;
use llamatron_model::objects::pattern::whole_pattern::{other_pattern_names, WholePattern};
use llamatron_model::objects::pattern::{DIRECTION, SCALE_LENGTH, STEP_SIZE, TIME_SIGNATURE};
use llamatron_session::document::whole_pattern::{scale_lengths, Reconfiguration, STEPS_RANGE};
use llamatron_strings::named;
use llamatron_strings::spoken::as_words;
use llamatron_strings::text::errors::ERR_NO_OTHER_PATTERNS;
use llamatron_strings::text::fill;
use llamatron_strings::text::marks::MSG_ANY_SCALE_LENGTH;
use llamatron_strings::text::messages::{
    MSG_LOAD_OVER_CHOICE_TITLE, MSG_MUNGE_TITLE, MSG_PLAY_DIRECTION_TITLE, MSG_RECONFIGURE_TITLE,
    MSG_SCALE_LENGTH_TITLE, MSG_SPLIT_TITLE, MSG_STEPS_PROMPT, MSG_STEP_SIZE_PROMPT,
    MSG_TIME_SIGNATURE_PROMPT,
};

use crate::description::sidebar::UiModeId;
use crate::subwindows::confirmation::{telling, UiConfirmation};
use crate::window::field_edit::{refusal_text, UiFieldInput};
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

impl UiWindow {
    /// The pattern the page shown edits, the cursor on its step; none on any other page.
    pub(crate) fn whole_pattern(&self) -> Option<WholePattern> {
        let visit = self.trail.top();
        let UiPageAddress::Item { mode: UiModeId::Patterns, name } = &visit.address else {
            return None;
        };
        WholePattern::new(self.session.document.scope(), name, visit.pattern.step())
    }

    /// Ask the pattern's count of steps, its own in the box first.
    pub(crate) fn ask_size(&mut self) {
        let Some(target) = self.whole_pattern() else { return };
        let question = UiQuestion::Size(target.name);
        let asked = UiConfirmation::of_question(question, MSG_STEPS_PROMPT, Vec::new());
        self.confirm(asked.with_text(target.steps.to_string()));
    }

    /// Size the pattern to the steps typed, asking first where steps that hold anything would go.
    pub(crate) fn resize(&mut self, name: &str, text: &str) {
        match STEPS_RANGE.whole(text, "") {
            Ok(steps) => self.resize_to(name, steps),
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// What a key does to the Size field on a pattern's Details: ENTER asks the steps as Size does, and `[` and `]` take
    /// a step away or add one, within the steps a pattern may have.
    pub(crate) fn edit_size(&mut self, input: UiFieldInput) {
        let Some(target) = self.whole_pattern() else { return };
        match input {
            UiFieldInput::Prompt => self.ask_size(),
            UiFieldInput::Step(by) => {
                let steps =
                    (target.steps as i64 + by).clamp(STEPS_RANGE.lowest, STEPS_RANGE.highest);
                self.resize_to(&target.name, steps);
            }
            UiFieldInput::Clear
            | UiFieldInput::Digit(_)
            | UiFieldInput::Flip
            | UiFieldInput::Drag(_) => {}
        }
    }

    /// Size the pattern to a count of steps, asking first where steps that hold anything would go.
    fn resize_to(&mut self, name: &str, steps: i64) {
        match self.session.document.shortening_question(name, steps) {
            Some(title) => {
                let question = UiQuestion::Shorten { name: name.to_string(), steps };
                self.confirm(UiConfirmation::of_question(question, &title, Vec::new()));
            }
            None => self.set_steps(name, steps),
        }
    }

    pub(crate) fn set_steps(&mut self, name: &str, steps: i64) {
        let set = self.session.document.set_pattern_steps(name, steps);
        self.finish_pattern_edit(set);
    }

    /// One undo step of a pattern's edit, or its refusal in the status.
    pub(crate) fn finish_pattern_edit(&mut self, edit: Result<(), String>) {
        match edit {
            Ok(()) => self.finish_edit(None),
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Change a setting of a pattern as its field changes it, through the setting's row, as one undo step; refused in
    /// the setting's own words, nothing changed.
    pub(crate) fn edit_pattern_setting(
        &mut self,
        name: &str,
        setting: SettingId,
        edit: FieldEdit<'_>,
    ) {
        let rows = PatternRef { name: name.to_string() };
        let edited = self.session.document.change_set_in(|scope| rows.edit(scope, setting, edit));
        self.finish_pattern_edit(edited.map_err(|refusal| refusal_text(&refusal)));
    }

    /// Every munge, by its group, the rows of Munge's list.
    fn munges() -> Vec<&'static Munge> {
        Munge::groups().into_iter().flat_map(|(_, munges)| munges).collect()
    }

    /// List every munge, each beside its group.
    pub(crate) fn ask_munge(&mut self) {
        let Some(target) = self.whole_pattern() else { return };
        let rows = UiWindow::munges()
            .into_iter()
            .map(|munge| vec![munge.label.to_string(), munge.group.to_string()]);
        self.ask_rows(UiQuestion::Munge(target), MSG_MUNGE_TITLE, rows.collect());
    }

    /// The munge chosen, by its row: made at once, or after asking the number or the other pattern it takes.
    pub(crate) fn choose_munge(&mut self, target: WholePattern, row: usize) {
        let Some(munge) = UiWindow::munges().get(row).copied() else { return };
        let label = munge.label;
        match munge.question(self.session.document.setlist(), &target) {
            Err(refusal) => self.refuse(refusal_text(&refusal)),
            Ok(MungeQuestion::Nothing) => self.make_munge(&target, label, &MungeAnswer::Nothing),
            Ok(MungeQuestion::Number(number)) => {
                let text = number.initial.map(|initial| initial.to_string()).unwrap_or_default();
                let question = UiQuestion::MungeNumber { target, munge: label, number };
                let asked = UiConfirmation::of_question(question, number.title, Vec::new());
                self.confirm(asked.with_text(text));
            }
            Ok(MungeQuestion::Pattern { title, names }) => {
                self.ask_rows(
                    UiQuestion::MungePattern { target, munge: label },
                    title,
                    names.into_iter().map(|name| vec![name]).collect(),
                );
            }
        }
    }

    /// Make a munge, by its label, with its answer: the cursor stays on its note, and a split's new patterns are named
    /// in a dialog.
    pub(crate) fn make_munge(&mut self, target: &WholePattern, label: &str, answer: &MungeAnswer) {
        let Some(munge) = Munge::named(label) else { return };
        let session = &mut self.session;
        let random = &mut session.random;
        let made = session
            .document
            .change_set_in(|scope| munge.make(scope, MungeInput::new(target, answer, random)));
        match made {
            Ok(done) => {
                self.finish_edit(None);
                if let Some(step) = done.step {
                    self.trail.top_mut().pattern.go_to_step(step);
                }
                if let Some(message) = done.message {
                    self.open_subwindow(telling(MSG_SPLIT_TITLE, &[&message]));
                }
            }
            Err(refusal) => self.refuse(refusal_text(&refusal)),
        }
    }

    /// The other pattern a munge takes, by its row among the set's others.
    pub(crate) fn munge_with_pattern(&mut self, target: &WholePattern, label: &str, row: usize) {
        let names = other_pattern_names(self.session.document.setlist(), &target.name);
        if let Some(other) = names.get(row) {
            self.make_munge(target, label, &MungeAnswer::Pattern(other.clone()));
        }
    }

    /// List what Reconfigure changes.
    pub(crate) fn ask_reconfigure(&mut self) {
        let Some(target) = self.whole_pattern() else { return };
        let rows = Reconfiguration::offered(target.kind)
            .into_iter()
            .map(|choice| vec![choice.label().to_string()]);
        self.ask_rows(UiQuestion::Reconfigure(target), MSG_RECONFIGURE_TITLE, rows.collect());
    }

    /// What Reconfigure changes, by its row: each asks its own question.
    pub(crate) fn reconfigure(&mut self, target: &WholePattern, row: usize) {
        let Some(choice) = Reconfiguration::offered(target.kind).get(row).copied() else { return };
        let pattern = self.session.document.setlist().pattern(&target.name).cloned();
        let Some(pattern) = pattern else { return };
        let name = target.name.clone();
        match choice {
            Reconfiguration::LoadOver => self.ask_load_over_of(target),
            Reconfiguration::StepSize => {
                let text = pattern.own(&STEP_SIZE).map(|size| size.to_string()).unwrap_or_default();
                let asked = UiConfirmation::of_question(
                    UiQuestion::StepSize(name),
                    MSG_STEP_SIZE_PROMPT,
                    Vec::new(),
                );
                self.confirm(asked.with_text(text));
            }
            Reconfiguration::TimeSignature => {
                let text = pattern
                    .own(&TIME_SIGNATURE)
                    .map(|signature| signature.to_text())
                    .unwrap_or_default();
                let question = UiQuestion::TimeSignature(name);
                let asked =
                    UiConfirmation::of_question(question, MSG_TIME_SIGNATURE_PROMPT, Vec::new());
                self.confirm(asked.with_text(text));
            }
            Reconfiguration::Direction => {
                let rows = StepDirection::ALL.iter().map(|direction| {
                    vec![as_words(direction.word()), direction.description().to_string()]
                });
                let current = pattern.get(&DIRECTION).index();
                let subject = UiPickerSubject::Question(UiQuestion::Direction(name));
                let picker =
                    UiPicker::asking(subject, MSG_PLAY_DIRECTION_TITLE, rows.collect(), current);
                self.open_picker(picker);
            }
            Reconfiguration::ScaleLength => {
                let lengths = scale_lengths();
                let current = pattern
                    .own(&SCALE_LENGTH)
                    .and_then(|own| lengths.iter().position(|length| *length == own))
                    .map_or(0, |at| at + 1);
                let rows = std::iter::once(MSG_ANY_SCALE_LENGTH.to_string())
                    .chain(lengths.iter().map(i64::to_string));
                let subject = UiPickerSubject::Question(UiQuestion::ScaleLength(name));
                let rows = rows.map(|row| vec![row]).collect();
                self.open_picker(UiPicker::asking(subject, MSG_SCALE_LENGTH_TITLE, rows, current));
            }
        }
    }

    /// O: list the patterns of its kind that may be loaded over the pattern.
    pub(crate) fn ask_load_over(&mut self) {
        if let Some(target) = self.whole_pattern() {
            self.ask_load_over_of(&target);
        }
    }

    fn ask_load_over_of(&mut self, target: &WholePattern) {
        let names = self.session.document.patterns_to_load_over(&target.name);
        if names.is_empty() {
            return self.refuse(ERR_NO_OTHER_PATTERNS.to_string());
        }
        let shown = shown_pattern_name(self.session.document.setlist(), &target.name);
        let title = named(MSG_LOAD_OVER_CHOICE_TITLE, &[(fill::NAME, shown.as_str().into())]);
        let question = UiQuestion::LoadOver(target.name.clone());
        self.ask_rows(question, &title, names.into_iter().map(|name| vec![name]).collect());
    }

    /// The pattern chosen loaded over the pattern, after asking where it has notes it would replace.
    pub(crate) fn choose_load_over(&mut self, name: &str, row: usize) {
        let names = self.session.document.patterns_to_load_over(name);
        let Some(other) = names.get(row).cloned() else { return };
        match self.session.document.load_over_question(name, &other) {
            Some(title) => {
                let question = UiQuestion::ConfirmLoadOver { name: name.to_string(), other };
                self.confirm(UiConfirmation::of_question(question, &title, Vec::new()));
            }
            None => self.load_over(name, &other),
        }
    }

    pub(crate) fn load_over(&mut self, name: &str, other: &str) {
        let loaded = self.session.document.load_pattern_over(name, other);
        self.trail.top_mut().pattern.go_to_top();
        self.finish_pattern_edit(loaded);
    }
}
