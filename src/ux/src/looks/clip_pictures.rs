// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of the patterns shown, each drawn again only where what it is made from changed.

use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;

use llamatron_document::Document;
use llamatron_drawing::clip_picture::{ClipPicture, DrawnPicture, PictureSource};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::playing_clips::ClipsByPattern;
use llamatron_model::objects::scene::Scene;

/// The patterns whose pictures are shown: those of the current song's clips, a clip of several its first; or every
/// pattern of the set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiPicturedPatterns {
    OfClips,
    All,
}

impl UiPicturedPatterns {
    fn names(self, document: &Document) -> BTreeSet<String> {
        match self {
            UiPicturedPatterns::OfClips => {
                let clips = document.song().scenes().iter().flat_map(Scene::clip_slots);
                clips.map(|(_, clip)| clip.first_pattern_name()).collect()
            }
            UiPicturedPatterns::All => {
                document.setlist().names_of(SetSectionWords::PATTERNS).into_iter().collect()
            }
        }
    }
}

/// The pictures as last described, by their patterns' names.
#[derive(Default)]
pub struct UiClipPictures(BTreeMap<String, DrawnPicture>);

impl UiClipPictures {
    /// The picture of each pattern shown, by the pattern's name.
    pub fn describe(
        &mut self,
        document: &Document,
        pictured: UiPicturedPatterns,
    ) -> BTreeMap<String, ClipPicture> {
        let scope = document.scope();
        let clips = ClipsByPattern::of(scope.setlist());
        let mut last = take(&mut self.0);
        for name in pictured.names(document) {
            let Some(source) = PictureSource::of(scope, &clips.playing(&name)) else {
                continue;
            };
            let same = last.remove(&name).filter(|drawn| drawn.is_of(&source));
            self.0.insert(name, same.unwrap_or_else(|| DrawnPicture::new(&source)));
        }
        self.0.iter().map(|(name, drawn)| (name.clone(), drawn.picture().clone())).collect()
    }
}
