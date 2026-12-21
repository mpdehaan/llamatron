// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Musician's settings for one kind of section, found by the Musician's address and the kind, and changed through the
//! Musician.

use std::borrow::Cow;

use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet as _;

use crate::addresses::addressed::AddressedObject;
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::objects::choices::scene_section::SceneSection;
use crate::objects::generators::musician::{self, MusicianSection};

/// A Musician's settings for a kind of section: whether it plays there, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MusicianSectionRef {
    pub musician: GeneratorAddress,
    pub kind: SceneSection,
}

impl AddressedObject for MusicianSectionRef {
    type Object = MusicianSection;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::MusicianSection(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, MusicianSection>, ())> {
        let settings = self.musician.settings(scope)?;
        Some((Cow::Owned(musician::section(&settings, self.kind.word())), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut MusicianSection) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let kind = self.kind.word();
        self.musician.change_in(edited, |settings| {
            let mut section = musician::section(settings, kind);
            change(&mut section)?;
            musician::set_section(settings, kind, &section)
        })
    }
}
