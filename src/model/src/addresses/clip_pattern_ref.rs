// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The address of an entry of a clip's list of patterns.

use std::borrow::Cow;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;

use crate::addresses::addressed::AddressedObject;
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::ClipRef;
use crate::objects::clip::clip_pattern::ClipPattern;
use crate::objects::clip::settings::PATTERNS;

/// `index` counts from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipPatternRef {
    pub clip: ClipRef,
    pub index: usize,
}

impl AddressedObject for ClipPatternRef {
    type Object = ClipPattern;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::ClipPattern(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, ClipPattern>, ())> {
        let mut entries = self.clip.clip_in(scope.song())?.get(&PATTERNS);
        (self.index < entries.len()).then(|| (Cow::Owned(entries.swap_remove(self.index)), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut ClipPattern) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        self.clip.change_in(edited, |clip| {
            let mut entries = clip.get(&PATTERNS);
            let Some(entry) = entries.get_mut(self.index) else { return Ok(()) };
            change(entry)?;
            clip.set_patterns(Some(entries))
        })
    }
}
