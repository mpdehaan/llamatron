// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses.

use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::pages::page::{Page, PageHead, TabSource};
use llamatron_model::pages::SCENE_PAGE;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_SCENE_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::looks::bespoke::describe_bespoke;
use crate::looks::clip_page::describe_clip_page;
use crate::looks::details::{describe_sourced_page, UiHeadFields, UiSourcedPage, UiSourcedTab};
use crate::looks::listed_generators::list_generators;
use crate::looks::set_page::describe_set_page;
use crate::looks::track_page::describe_track_page;
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;

/// The page a visit shows as the open set shows it, on the tab of its title, else its first; None on Arrange, the
/// stress table, and a page of something the set does not hold.
pub fn describe_live_page(
    document: &Document,
    visit: &UiPageVisit,
) -> Option<UiDetailsDescription> {
    let song = document.song();
    let tab = visit.tab.as_deref();
    let owner = visit.address.generator_owner(song);
    let mut described = match visit.address {
        UiPageAddress::Scene { scene } => {
            let name = song.scene_name(song.scene_index(scene)?);
            let caption = named(MSG_WINDOW_SCENE_CAPTION, &[(fill::NAME, name.as_str().into())]);
            let stripe = UiPageStripe { color: UiPageColor::Arrange, caption };
            let page = sourced_page(&SCENE_PAGE, owner.as_ref()?, stripe, document);
            describe_sourced_page(page, tab, document)
        }
        UiPageAddress::Item { .. } => describe_bespoke(document, visit),
        UiPageAddress::Track { track } => describe_track_page(document, track, visit),
        UiPageAddress::Clip { track, scene } => describe_clip_page(document, scene, track, tab),
        UiPageAddress::SetFile => describe_set_page(document, tab),
        _ => None,
    }?;
    if let Some(holder) = owner {
        list_generators(&mut described, document, &holder);
    }
    Some(described)
}

/// An object's page as its declaration places it, under its stripe, its first tab starting a group.
fn sourced_page(
    page: &Page,
    owner: &GeneratorOwner,
    stripe: UiPageStripe,
    document: &Document,
) -> UiSourcedPage {
    let mut tabs: Vec<UiSourcedTab> =
        page.tabs().iter().flat_map(|source| source_tabs(*source, owner)).collect();
    if let Some(first) = tabs.first_mut() {
        first.is_group_start = true;
    }
    let head = match page.head() {
        PageHead::Name => Some(UiHeadFields::name(&owner.own_name(document.song()))),
        PageHead::Nothing => None,
    };
    UiSourcedPage { stripe, sides: None, tabs, head }
}

/// The tabs a source of a page gives, each on the object's own rows.
fn source_tabs(source: TabSource, owner: &GeneratorOwner) -> Vec<UiSourcedTab> {
    let own =
        |placed| UiSourcedTab { placed, rows: owner.rows(), is_on: None, is_group_start: false };
    match source {
        TabSource::Own(placed) => placed().into_iter().map(own).collect(),
        TabSource::One(placed) => vec![own(placed())],
    }
}
