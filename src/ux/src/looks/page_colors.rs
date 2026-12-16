// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The color the window draws each group of pages in, so that a page's stripe and a sidebar mode's icon take their color
//! from the group the model declares them of.

use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::pages::page::{PageGroup, PageStripe};
use llamatron_model::pages::page_object::PageObject;

use crate::description::details::{UiPageColor, UiPageStripe};

/// Each group of pages, with its color.
const GROUP_COLORS: [(PageGroup, UiPageColor); 9] = [
    (PageGroup::Arrange, UiPageColor::Arrange),
    (PageGroup::Patterns, UiPageColor::Patterns),
    (PageGroup::Generators, UiPageColor::Generators),
    (PageGroup::Scales, UiPageColor::Scales),
    (PageGroup::Grooves, UiPageColor::Grooves),
    (PageGroup::Mixers, UiPageColor::Mixers),
    (PageGroup::Instruments, UiPageColor::Instruments),
    (PageGroup::Draws, UiPageColor::Draws),
    (PageGroup::Set, UiPageColor::SetFile),
];

/// The color of a group of pages.
pub fn page_color(group: PageGroup) -> UiPageColor {
    GROUP_COLORS
        .iter()
        .find(|(known, _)| *known == group)
        .map_or(UiPageColor::Home, |(_, color)| *color)
}

/// The stripe over an object's page as the model declares it: its group's color and its caption; None for an object of
/// another page.
pub fn stripe_of(
    stripe: &PageStripe,
    object: &PageObject,
    scope: ReadScope<'_>,
) -> Option<UiPageStripe> {
    Some(UiPageStripe { color: page_color(stripe.group), caption: stripe.caption(object, scope)? })
}
