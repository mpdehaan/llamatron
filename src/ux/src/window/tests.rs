// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::lights::{LightId, LightState};
use crate::window::input::{KeyStroke, Modifiers};

/// A key as the web engine names it.
fn key(web: &str) -> UserInput {
    UserInput::Key(KeyStroke {
        key: web.to_string(),
        code: String::new(),
        modifiers: Modifiers::default(),
    })
}

#[test]
fn the_first_description_holds_every_region_and_an_unchanged_one_is_left_out_of_the_next() {
    let mut window = UxWindow::default();
    let first = window.description();
    assert!(first.top_bar.is_some() && first.sidebar.is_some() && first.page.is_some());
    assert!(first.subwindow.is_some() && first.info_bar.is_some());
    let again = window.description();
    assert!(again.top_bar.is_none() && again.sidebar.is_none() && again.page.is_none());
    assert!(again.subwindow.is_none() && again.info_bar.is_none());
}

#[test]
fn a_key_on_the_page_describes_the_page_again_and_never_the_sidebar() {
    let mut window = UxWindow::default();
    window.description();
    window.perform(key("ArrowDown"));
    let after = window.description();
    assert!(after.page.is_some());
    assert!(after.sidebar.is_none() && after.top_bar.is_none());
}

#[test]
fn each_description_has_a_higher_revision_than_the_last() {
    let mut window = UxWindow::default();
    let first = window.description().revision;
    window.perform(key("ArrowDown"));
    let second = window.description().revision;
    assert!(second > first);
}

#[test]
fn escape_on_arrange_does_nothing_and_asks_the_engine_for_nothing() {
    let mut window = UxWindow::default();
    window.description();
    let asked = window.perform(key("Escape"));
    assert!(asked.is_empty());
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
    assert!(window.description().page.is_none());
}

#[test]
fn enter_on_a_tracks_header_puts_its_page_on_the_trail_and_escape_takes_it_off() {
    let mut window = UxWindow::default();
    let track = "chords";
    window.trail.top_mut().cursor = Some(CursorPlace::TrackHeader(track.to_string()));
    window.perform(key("Enter"));
    assert_eq!(window.trail.top().address, PageAddress::Track { track: track.to_string() });
    window.perform(key("Escape"));
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
}

#[test]
fn a_click_on_the_programs_name_closes_every_page_over_arrange() {
    let mut window = UxWindow::default();
    let track = "chords";
    let scene = "intro";
    window.open_page(PageAddress::Track { track: track.to_string() });
    window.open_page(PageAddress::Clip { track: track.to_string(), scene: scene.to_string() });
    let home = window.samples.top_bar().home.target;
    window.perform(UserInput::Pointer(PointerPress {
        target: home,
        button: PointerButton::Main,
        clicks: ClickCount::Single,
        modifiers: Modifiers::default(),
    }));
    assert_eq!(window.trail.top().address, PageAddress::Arrange);
}

#[test]
fn the_lights_report_gives_each_light_named_on_arrange_its_state() {
    let mut window = UxWindow::default();
    let Some(PageDescription::Arrange(arrange)) = window.description().page else {
        panic!("the window starts on Arrange");
    };
    let named: Vec<LightId> = arrange.scenes.iter().map(|scene| scene.header.light).collect();
    let report = window.lights();
    assert!(!report.lights.is_empty());
    let first_scene = report.lights.iter().find(|reading| reading.light == named[0]);
    assert_eq!(first_scene.map(|reading| reading.state), Some(LightState::Playing));
}

/// A click with the main button on a target.
fn click(target: TargetId) -> UserInput {
    UserInput::Pointer(PointerPress {
        target,
        button: PointerButton::Main,
        clicks: ClickCount::Single,
        modifiers: Modifiers::default(),
    })
}

/// The top bar the window describes now.
fn top_bar(window: &mut UxWindow) -> TopBarDescription {
    window.described.top_bar = None;
    window.description().top_bar.expect("a top bar forgotten is described again")
}

#[test]
fn play_lights_the_top_bars_play_and_stop_puts_it_out() {
    let mut window = UxWindow::default();
    let bar = top_bar(&mut window);
    assert!(!bar.is_playing);
    window.perform(click(bar.play.target));
    assert!(top_bar(&mut window).is_playing);
    window.perform(click(bar.stop.target));
    assert!(!top_bar(&mut window).is_playing);
}

#[test]
fn the_breadcrumbs_name_each_page_over_arrange_and_play_listens_on_a_clips_page() {
    let mut window = UxWindow::default();
    let (track, scene) = ("chords", "intro");
    let on_arrange = top_bar(&mut window);
    assert!(on_arrange.breadcrumbs.is_empty());
    window.open_page(PageAddress::Track { track: track.to_string() });
    assert_eq!(top_bar(&mut window).breadcrumbs, ["track: chords"]);
    window.open_page(PageAddress::Clip { track: track.to_string(), scene: scene.to_string() });
    let on_clip = top_bar(&mut window);
    assert_eq!(on_clip.breadcrumbs, ["track: chords", "clip: (intro, chords)"]);
    assert_eq!(on_clip.play.title, "Listen (L)");
    assert_ne!(on_arrange.play.title, on_clip.play.title);
}
