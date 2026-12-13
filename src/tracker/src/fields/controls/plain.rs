// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row whose value is worked out by its page.

use llamatron_strings::legends;

use crate::fields::controls::FieldControl;
use crate::fields::field::EnterAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EnterTarget {
    Nothing,
    PageOrPrompt,
    Picker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKeys {
    Off,
    On,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PlainControl {
    enter_target: EnterTarget,
    step_keys: StepKeys,
}

impl PlainControl {
    pub(crate) fn fixed() -> PlainControl {
        PlainControl { enter_target: EnterTarget::Nothing, step_keys: StepKeys::Off }
    }

    pub(crate) fn opener() -> PlainControl {
        PlainControl { enter_target: EnterTarget::PageOrPrompt, step_keys: StepKeys::Off }
    }

    pub(crate) fn picker() -> PlainControl {
        PlainControl { enter_target: EnterTarget::Picker, step_keys: StepKeys::Off }
    }

    pub(crate) fn stepped_picker() -> PlainControl {
        PlainControl { enter_target: EnterTarget::Picker, step_keys: StepKeys::On }
    }

    pub(crate) fn stepped_prompt() -> PlainControl {
        PlainControl { enter_target: EnterTarget::PageOrPrompt, step_keys: StepKeys::On }
    }
}

impl FieldControl for PlainControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(*self)
    }

    fn is_steppable(&self) -> bool {
        self.step_keys == StepKeys::On
    }

    fn enter(&self) -> Option<EnterAction> {
        match self.enter_target {
            EnterTarget::Nothing => None,
            EnterTarget::PageOrPrompt => EnterAction::with_legend(legends::LegendWord::EDIT),
            EnterTarget::Picker => Some(EnterAction::OpensPicker),
        }
    }
}
