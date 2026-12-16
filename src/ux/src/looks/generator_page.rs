// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's own page, which its row of the sidebar's Generators opens, drawn from the open set: its name above its
//! kind's tab as a track's built-in generator's tab shows it.

use std::sync::Arc;

use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_GENERATOR_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiHeadFields, UiSourcedPage, UiSourcedTab};

/// A generator's page, which its row of the sidebar's Generators opens.
pub const GENERATOR_PAGE: UiBespokePage = UiBespokePage {
    mode: UiModeId::Generators,
    describe: |document, name, _| describe_generator_page(document, name),
};

/// A named generator's page; None where the set holds no generator by that name.
pub fn describe_generator_page(document: &Document, name: &str) -> Option<UiDetailsDescription> {
    let generators = document.setlist().generators_in_order();
    let (_, section) = generators.into_iter().find(|(listed, _)| listed == name)?;
    let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section)?;
    let address = GeneratorAddress::Named { section, name: name.to_string() };
    let placed = address.shown_tab(document.scope())?;
    let is_on = Some(address.is_enabled(document.scope()));
    let words = [(fill::KIND, entry.label.to_uppercase().into()), (fill::NAME, name.into())];
    let caption = named(MSG_WINDOW_GENERATOR_CAPTION, &words);
    let page = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Generators, caption },
        sides: None,
        tabs: vec![UiSourcedTab { placed, rows: Arc::new(address), is_on, is_group_start: true }],
        head: Some(UiHeadFields::name(name)),
    };
    describe_sourced_page(page, None, document)
}

#[cfg(test)]
mod tests {
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::fields::shown_rows::shown_row;
    use llamatron_model::objects::generators::constants::generators;
    use llamatron_model::objects::generators::ENABLED;
    use llamatron_session::testing::fixtures::empty_set;
    use llamatron_strings::labels;

    use super::*;
    use crate::window::page_address::UiPageAddress;
    use crate::window::page_trail::UiPageVisit;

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
            let visit = UiPageVisit::of(address);
            let page = crate::looks::pages::describe_live_page(&document, &visit)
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
        assert!(
            crate::looks::pages::describe_live_page(&document, &UiPageVisit::of(missing)).is_none()
        );
    }
}
