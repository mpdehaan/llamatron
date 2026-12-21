// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page's tab names, read without building its tabs, are the names of the tabs it builds, so that whatever a page
//! answers from its names alone, such as which side of a track's page a tab stands on, is what its tabs show.

use llamatron_document::testing::fixtures::{Fixture, FIXTURES};
use llamatron_model::addresses::{GeneratorOwner, TrackRef};
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::TRACK_PAGE;

#[test]
fn every_tracks_page_names_the_tabs_it_builds_in_every_fixture() {
    for Fixture { name, build } in FIXTURES {
        let document = build();
        let scope = document.scope();
        for track in scope.song().tracks() {
            let object = PageObject::Holder(GeneratorOwner::Track(TrackRef { id: track.id() }));
            let built: Vec<_> =
                TRACK_PAGE.tabs(&object, scope).into_iter().map(|tab| tab.name).collect();
            assert_eq!(
                TRACK_PAGE.tab_names(&object, scope),
                built,
                "{name}: track {:?}",
                track.id()
            );
        }
    }
}
