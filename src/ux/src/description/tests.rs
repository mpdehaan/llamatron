// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use ts_rs::{Config, TS};

use crate::actions::{ActionId, ActionStanding};
use crate::description::arrange::{
    ArrangeCell, ArrangeCorner, ArrangeDescription, ClipSummary, SceneHeader, SceneRow, TrackGroup,
    TrackHeader,
};
use crate::description::button_bar::BarButton;
use crate::description::details::{
    ColumnDescription, ColumnGroupDescription, ColumnMeasure, DetailsDescription, FieldChoice,
    FieldChoices, FieldDescription, FieldWidget, PageColor, PageSection, PageStripe, TabBoxMeasure,
    TabId, TabLabel, ViewSwitch,
};
use crate::description::envelope::{DrawnPoint, DrawnStage, EnvelopeDrawing, NotePart};
use crate::description::grid::CharacterGrid;
use crate::description::info_bar::InfoBarDescription;
use crate::description::legend::{KeyLegend, LegendAction};
use crate::description::list::{GlassRow, ListCell, ListDescription, ListHeading};
use crate::description::page::PageDescription;
use crate::description::sidebar::{ButtonDescription, ModeId, SidebarDescription, SidebarMode};
use crate::description::subwindow::{DropdownAnchor, SubwindowDescription, TextBox};
use crate::description::top_bar::{SongButton, TopBarDescription};
use crate::description::window::WindowDescription;
use crate::lights::{LightId, LightReading, LightReport, LightState};
use crate::window::input::{
    ChosenAction, ChosenPath, ClickCount, DragPhase, DragStep, DroppedFile, KeyRegion, KeyStroke,
    Modifiers, PointerButton, PointerPress, RegionClick, TextEntry, UserInput,
};
use crate::window::targets::TargetId;

/// The page's types, written by `ts-rs` from the Rust types and committed, never typed by hand.
const COMMITTED_TYPES: &str = include_str!("../../tauri/web/src/generated/descriptions.ts");
const GENERATED_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tauri/web/src/generated/descriptions.ts");
const HEADER: &str = "// llamatron: a music program\n// Copyright (C) 2026  Michael DeHaan\n\
// SPDX-License-Identifier: GPL-3.0-or-later\n// Written by `cargo test -p llamatron-ux -- --ignored write_page_types` \
from the description types of src/ux/src/; never edited by hand.\n\n";

/// Every type the page reads or sends, as `ts-rs` declares it.
const DECLARATIONS: [fn(&Config) -> String; 68] = [
    WindowDescription::decl,
    TopBarDescription::decl,
    SongButton::decl,
    BarButton::decl,
    ActionId::decl,
    ActionStanding::decl,
    SidebarDescription::decl,
    SidebarMode::decl,
    ModeId::decl,
    ButtonDescription::decl,
    InfoBarDescription::decl,
    KeyLegend::decl,
    LegendAction::decl,
    PageDescription::decl,
    SubwindowDescription::decl,
    DropdownAnchor::decl,
    TextBox::decl,
    DetailsDescription::decl,
    PageStripe::decl,
    CharacterGrid::decl,
    ViewSwitch::decl,
    PageSection::decl,
    PageColor::decl,
    TabLabel::decl,
    TabId::decl,
    TabBoxMeasure::decl,
    ColumnGroupDescription::decl,
    ColumnDescription::decl,
    ColumnMeasure::decl,
    EnvelopeDrawing::decl,
    DrawnStage::decl,
    DrawnPoint::decl,
    NotePart::decl,
    FieldDescription::decl,
    FieldWidget::decl,
    FieldChoices::decl,
    FieldChoice::decl,
    ListDescription::decl,
    ListHeading::decl,
    GlassRow::decl,
    ListCell::decl,
    ArrangeDescription::decl,
    ArrangeCorner::decl,
    TrackGroup::decl,
    TrackHeader::decl,
    SceneRow::decl,
    SceneHeader::decl,
    ArrangeCell::decl,
    ClipSummary::decl,
    LightId::decl,
    LightState::decl,
    LightReport::decl,
    LightReading::decl,
    TargetId::decl,
    UserInput::decl,
    KeyStroke::decl,
    Modifiers::decl,
    PointerPress::decl,
    RegionClick::decl,
    KeyRegion::decl,
    PointerButton::decl,
    ClickCount::decl,
    DragStep::decl,
    DragPhase::decl,
    TextEntry::decl,
    ChosenAction::decl,
    DroppedFile::decl,
    ChosenPath::decl,
];

/// Every type the page reads or sends, after the file's header.
fn page_types() -> String {
    let config = Config::default();
    let exported: String = DECLARATIONS
        .iter()
        .map(|declaration| format!("export {}\n", declaration(&config)))
        .collect();
    format!("{HEADER}{exported}")
}

#[test]
fn the_page_types_are_the_ones_generated_from_the_descriptions() {
    assert_eq!(
        page_types(),
        COMMITTED_TYPES,
        "run: cargo test -p llamatron-ux -- --ignored write_page_types"
    );
}

#[test]
#[ignore = "writes the page's generated types; run after a description type changes"]
fn write_page_types() {
    std::fs::write(GENERATED_PATH, page_types()).expect("the generated types are written");
}

#[test]
fn a_description_refuses_a_field_it_does_not_declare() {
    let declared = r#"{"text":"stabs"}"#;
    let undeclared = r#"{"text":"stabs","color":"red"}"#;
    assert!(serde_json::from_str::<ListCell>(declared).is_ok());
    assert!(serde_json::from_str::<ListCell>(undeclared).is_err());
}

#[test]
fn an_input_refuses_a_field_it_does_not_declare() {
    let declared = r#"{"kind":"Key","key":"a","code":"KeyA","modifiers":{"shift":false,"control":false,"alt":false,"command":false}}"#;
    let undeclared = r#"{"kind":"Key","key":"a","code":"KeyA","repeat":true,"modifiers":{"shift":false,"control":false,"alt":false,"command":false}}"#;
    assert!(serde_json::from_str::<UserInput>(declared).is_ok());
    assert!(serde_json::from_str::<UserInput>(undeclared).is_err());
}
