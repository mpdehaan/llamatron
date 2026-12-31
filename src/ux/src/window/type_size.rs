// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The size of the glass's type, which a person changes from the window.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::global::type_size::{TYPE_SIZE, TYPE_SIZES};

use crate::window::UiWindow;

/// A step of the glass's type size: a size larger or a size smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UiTypeSizeStep {
    Larger,
    Smaller,
}

impl UiTypeSizeStep {
    /// The size this step from another, the same at the largest or smallest.
    fn after(self, size: i64) -> i64 {
        let next = match self {
            UiTypeSizeStep::Larger => TYPE_SIZES.into_iter().find(|each| *each > size),
            UiTypeSizeStep::Smaller => TYPE_SIZES.into_iter().rfind(|each| *each < size),
        };
        next.unwrap_or(size)
    }
}

impl UiWindow {
    /// The size of the glass's type, as a percentage of the size its tokens declare.
    pub(crate) fn type_size(&self) -> i64 {
        self.session.document.global().get(&TYPE_SIZE)
    }

    /// Make the glass's type a size larger or smaller, saved with the global settings.
    pub(super) fn step_type_size(&mut self, step: UiTypeSizeStep) {
        let size = step.after(self.type_size());
        let edited = self.session.edit(|scope, _| Ok(scope.global.set(&TYPE_SIZE, Some(size))?));
        if let Err(refusal) = edited {
            self.session.show_refusal(refusal);
        }
    }
}
