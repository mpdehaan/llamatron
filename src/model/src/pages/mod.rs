// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages of the set's objects, each declared once as data for every front end.

pub mod matrix_table;
pub mod page;
pub mod page_tab;
pub mod sound_tabs;

use crate::objects::scene::{generators_tab, Scene};
use crate::pages::page::{Page, PageHead, TabSource};

/// A scene's page: its name above its own tabs, then the generators it lists.
pub static SCENE_PAGE: Page =
    Page::new(PageHead::Name, &[TabSource::Own(Scene::placed), TabSource::One(generators_tab)]);
