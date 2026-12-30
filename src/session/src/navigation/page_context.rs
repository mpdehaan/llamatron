// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a page was opened from, which every page opened from it shares: the clip, scene or track chosen on Arrange, or
//! the row of the sidebar's list; and the pages that belong to it, which the line over the page names.

use llamatron_document::history::Renames;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::objects::ids::{ClipId, SceneId, TrackId};
use llamatron_model::objects::pattern::playing_clips::PlayingClips;
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;

use crate::navigation::page_address::PageAddress;

/// What a page was opened from: nothing in particular, as the set's page; a clip, a scene or a track; or a row of one of
/// the sidebar's lists, by its mode and its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PageContext {
    #[default]
    Nothing,
    Clip(ClipId),
    Scene(SceneId),
    Track(TrackId),
    Row {
        mode: SidebarMode,
        name: String,
    },
}

impl PageContext {
    /// The context of a row of a sidebar's list, where a page is one's; none for any other page.
    pub(crate) fn from_row(address: &PageAddress) -> Option<PageContext> {
        let PageAddress::Item { mode, name } = address else { return None };
        Some(PageContext::Row { mode: *mode, name: name.clone() })
    }

    /// The context of a page opened from a page of this context: the same, but a clip, and a scene or a track that is not
    /// this context's own, start their own; and the pages of the set and of an object a person fills in have none.
    pub(crate) fn of_page_opened(&self, address: &PageAddress) -> PageContext {
        match *address {
            PageAddress::Clip { track, scene } => PageContext::Clip(ClipId { scene, track }),
            PageAddress::Scene { scene } if self.scene() != Some(scene) => {
                PageContext::Scene(scene)
            }
            PageAddress::Track { track, .. } if self.track() != Some(track) => {
                PageContext::Track(track)
            }
            PageAddress::Item { .. } if *self == PageContext::Nothing => {
                PageContext::from_row(address).unwrap_or_default()
            }
            PageAddress::Scene { .. }
            | PageAddress::Track { .. }
            | PageAddress::Item { .. }
            | PageAddress::OwnEditor(_)
            | PageAddress::Note { .. }
            | PageAddress::Window { .. } => self.clone(),
            PageAddress::Arrange
            | PageAddress::SetFile
            | PageAddress::Global
            | PageAddress::StressTable => PageContext::Nothing,
        }
    }

    /// The clip it is; none for any other context.
    pub fn clip(&self) -> Option<ClipId> {
        match self {
            PageContext::Clip(clip) => Some(*clip),
            _ => None,
        }
    }

    /// The scene it is, or is in.
    fn scene(&self) -> Option<SceneId> {
        match self {
            PageContext::Clip(clip) => Some(clip.scene),
            PageContext::Scene(scene) => Some(*scene),
            _ => None,
        }
    }

    /// The track it is, or is on.
    pub fn track(&self) -> Option<TrackId> {
        match self {
            PageContext::Clip(clip) => Some(clip.track),
            PageContext::Track(track) => Some(*track),
            _ => None,
        }
    }

    pub fn opened_from(&self) -> OpenedFrom {
        match self {
            PageContext::Clip(clip) => OpenedFrom::Clip(*clip),
            PageContext::Track(track) => OpenedFrom::Track(*track),
            PageContext::Nothing | PageContext::Scene(_) | PageContext::Row { .. } => {
                OpenedFrom::Elsewhere
            }
        }
    }

    /// The one track of the current song that plays the pattern it is; none for any other context, and for a pattern that
    /// no track or several tracks play.
    fn pattern_track(&self, scope: ReadScope<'_>) -> Option<TrackId> {
        let PageContext::Row { mode: SidebarMode::Patterns, name } = self else { return None };
        PlayingClips::of(scope.setlist(), name).only_track(scope)
    }

    /// The pages that belong to it whether or not a person has opened them: a clip's own, its scene's and its track's two;
    /// a scene's; a track's two; or a row's own, with the two of the one track that plays it where it is a pattern.
    pub(crate) fn pages(&self, scope: ReadScope<'_>) -> Vec<PageAddress> {
        let own = match self {
            PageContext::Clip(ClipId { scene, track }) => {
                Some(PageAddress::Clip { track: *track, scene: *scene })
            }
            PageContext::Row { mode, name } => {
                Some(PageAddress::Item { mode: *mode, name: name.clone() })
            }
            _ => None,
        };
        let scene = self.scene().map(|scene| PageAddress::Scene { scene });
        let track = self.track().or_else(|| self.pattern_track(scope));
        let of_track = track.into_iter().flat_map(|track| {
            TrackHalf::ALL.into_iter().map(move |half| PageAddress::Track { track, half })
        });
        own.into_iter().chain(scene).chain(of_track).collect()
    }

    /// The context of what it was opened from under its new name, where an edit or an undo renamed it.
    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        if let PageContext::Row { mode, name } = self {
            if let Some(section) = mode.list().section {
                renames.follow(name, section);
            }
        }
    }
}
