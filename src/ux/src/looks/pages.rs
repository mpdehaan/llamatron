// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: an object's page as the model declares it,
//! under its stripe.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::objects::generators::registry::kind_of;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_strings::text::window::{
    MSG_WINDOW_CLIP_CAPTION, MSG_WINDOW_FILE_SETTINGS_CAPTION, MSG_WINDOW_GENERATOR_CAPTION,
    MSG_WINDOW_SCENE_CAPTION, MSG_WINDOW_TRACK_CAPTION,
};
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::describe_bespoke;
use crate::looks::details::{describe_sourced_page, UiSides, UiSourcedPage};
use crate::looks::track_page::describe_track_page;
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;

/// The page a visit shows as the open set shows it, on the tab it names, else its first; None on Arrange, the stress
/// table, and a page of something the set does not hold.
pub fn describe_live_page(
    document: &Document,
    visit: &UiPageVisit,
) -> Option<UiDetailsDescription> {
    let tab = visit.tab;
    match &visit.address {
        UiPageAddress::Item { mode: UiModeId::Generators, name } => {
            let object = PageObject::generator(document.scope(), name)?;
            describe_object_page(&object, tab, document)
        }
        UiPageAddress::Item { .. } => describe_bespoke(document, visit),
        UiPageAddress::Track { track } => describe_track_page(document, *track, visit),
        UiPageAddress::SetFile => describe_object_page(&PageObject::Set, tab, document),
        address => {
            let song = document.song();
            let holder = address.generator_owner(song).filter(|holder| holder.exists(song))?;
            describe_object_page(&PageObject::Holder(holder), tab, document)
        }
    }
}

/// An object's page as the model declares it, under its stripe, on the tab of a name, else its first; None for an object
/// the set does not hold.
fn describe_object_page(
    object: &PageObject,
    tab: Option<TabName>,
    document: &Document,
) -> Option<UiDetailsDescription> {
    describe_sourced_page(object_page(object, document)?, tab, document)
}

/// An object's page as the model declares it, under its stripe, on its first side where it has sides; None for an
/// object the set does not hold.
pub fn object_page(object: &PageObject, document: &Document) -> Option<UiSourcedPage> {
    let page = Page::of(object);
    let sides = page.sides().first().map(|first| UiSides { names: page.sides(), chosen: *first });
    let tabs = page.tabs(object, document.scope());
    Some(UiSourcedPage { stripe: stripe_of(object, document)?, sides, tabs })
}

/// The stripe over an object's page: its color, and its caption naming it; None for an object the set does not hold.
fn stripe_of(object: &PageObject, document: &Document) -> Option<UiPageStripe> {
    let song = document.song();
    let arrange = |caption| Some(UiPageStripe { color: UiPageColor::Arrange, caption });
    match object {
        PageObject::Holder(GeneratorOwner::Track(track)) => {
            let name = song.track_name(track.id);
            arrange(named(MSG_WINDOW_TRACK_CAPTION, &[(fill::NAME, name.into())]))
        }
        PageObject::Holder(GeneratorOwner::Scene(scene)) => {
            let name = song.scene_name(scene.index);
            arrange(named(MSG_WINDOW_SCENE_CAPTION, &[(fill::NAME, name.as_str().into())]))
        }
        PageObject::Holder(GeneratorOwner::Clip(clip)) => {
            let words = [
                (fill::SCENE, song.scene_name(clip.scene).into()),
                (fill::TRACK, song.track_name(clip.track).into()),
            ];
            arrange(named(MSG_WINDOW_CLIP_CAPTION, &words))
        }
        PageObject::Generator(generator) => {
            let name = generator.name()?;
            let entry = kind_of(document.setlist(), name)?;
            let words =
                [(fill::KIND, entry.label.to_uppercase().into()), (fill::NAME, name.into())];
            let caption = named(MSG_WINDOW_GENERATOR_CAPTION, &words);
            Some(UiPageStripe { color: UiPageColor::Generators, caption })
        }
        PageObject::Set => {
            let caption = MSG_WINDOW_FILE_SETTINGS_CAPTION.to_string();
            Some(UiPageStripe { color: UiPageColor::SetFile, caption })
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::addresses::generator_address::GeneratorAddress;
    use llamatron_model::fields::shown_rows::shown_row;
    use llamatron_model::objects::generators::constants::generators;
    use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
    use llamatron_model::objects::generators::ENABLED;
    use llamatron_strings::labels;

    use super::*;

    /// Every kind of named generator opens from its sidebar row on a page of its own: its name above its kind's tab,
    /// each field as the generator's own rows show it, its tab marked on or off as it plays.
    #[test]
    fn a_named_generator_of_every_kind_shows_its_name_above_its_rows() {
        let mut document = empty_set();
        for entry in GENERATOR_REGISTRY {
            let name = format!("{} one", entry.name);
            let added = document.change_set_in(|scope| scope.setlist.add_generator(entry, &name));
            added.expect("a generator is added");
            let address = UiPageAddress::Item { mode: UiModeId::Generators, name: name.clone() };
            let page = describe_live_page(&document, &UiPageVisit::of(address))
                .unwrap_or_else(|| panic!("{} opens", entry.name));
            let fields: Vec<_> = page.fields().collect();
            assert_eq!(fields[0].label, labels::MSG_NAME_LABEL, "{}", entry.name);
            assert_eq!(fields[0].value_text, name);
            let generator = GeneratorAddress::Named { section: entry.section, name: name.clone() };
            let enabled = generator.row(document.scope(), ENABLED.id()).expect("an Enabled row");
            let shown = shown_row(&enabled, document.setlist());
            assert_eq!(fields[1].value_text, shown.text, "{}", entry.name);
            let tab = page.chosen_tab().expect("a tab");
            assert_eq!(tab.is_on, Some(generator.is_enabled(document.scope())), "{}", entry.name);
            assert_eq!(page.stripe.color, UiPageColor::Generators);
        }
        let missing =
            UiPageAddress::Item { mode: UiModeId::Generators, name: generators::ARPS.into() };
        assert!(describe_live_page(&document, &UiPageVisit::of(missing)).is_none());
    }
}
