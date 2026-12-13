// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Specs for the settings of a scene.

use llamatron_model::objects::scene;
use llamatron_session::document::addresses::SceneRef;

use crate::fields::setting_spec::SettingSpec;

pub(crate) static SETTINGS: &[SettingSpec<SceneRef>] = &[SettingSpec {
    prompt_initial: Some(|app, scene| scene.name_in(app.session.document.song())),
    ..SettingSpec::hints(scene::NAME.id())
}];
