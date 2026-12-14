// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use ts_rs::{Config, TS};

use crate::actions::{UiActionId, UiActionStanding};
use crate::description::arrange::{
    UiArrangeCell, UiArrangeCorner, UiArrangeDescription, UiClipSummary, UiSceneHeader, UiSceneRow,
    UiTrackGroup, UiTrackHeader,
};
use crate::description::boot::{UiBootDescription, UiBootTimes, UiShutdownTimes, UiSplashFrames};
use crate::description::button_bar::UiBarButton;
use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailsDescription, UiFieldChoice, UiFieldChoices, UiFieldControl, UiFieldDescription,
    UiFieldTable, UiFieldTableRow, UiLegendKey, UiPageColor, UiPageSection, UiPageStripe,
    UiTabBoxMeasure, UiTabId, UiTabLabel, UiTextArea,
};
use crate::description::envelope::{UiDrawnPoint, UiDrawnStage, UiEnvelopeDrawing, UiNotePart};
use crate::description::grid::{UiCharacterGrid, UiGridMark, UiGridSpan};
use crate::description::list::{UiListCell, UiListDescription, UiListHeading, UiListRow};
use crate::description::page::UiPageDescription;
use crate::description::sidebar::{
    UiButtonDescription, UiModeId, UiSidebarDescription, UiSidebarMode,
};
use crate::description::status::UiStatus;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription, UiTextBox};
use crate::description::top_bar::{UiSongButton, UiTopBarDescription};
use crate::description::window::UiWindowDescription;
use crate::lights::{UiLightId, UiLightReading, UiLightReport, UiLightState};
use crate::window::glass::UiGlassColor;
use crate::window::input::{
    UiChosenAction, UiChosenPath, UiClickCount, UiDragPhase, UiDragStep, UiDroppedFile,
    UiGlassRoom, UiGridCell, UiKeyRegion, UiKeyStroke, UiModifiers, UiPointerButton,
    UiPointerPress, UiRegionClick, UiTextEntry, UiUserInput,
};
use crate::window::targets::UiTargetId;

/// The page's types, written by `ts-rs` from the Rust types and committed, never typed by hand.
const COMMITTED_TYPES: &str = include_str!("../../tauri/web/src/generated/descriptions.ts");
const GENERATED_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tauri/web/src/generated/descriptions.ts");
const HEADER: &str = "// llamatron: a music program\n// Copyright (C) 2026  Michael DeHaan\n\
// SPDX-License-Identifier: GPL-3.0-or-later\n// Written by `cargo test -p llamatron-ux -- --ignored write_page_types` \
from the description types of src/ux/src/; never edited by hand.\n\n";

/// Every type the page reads or sends, as `ts-rs` declares it.
const DECLARATIONS: [fn(&Config) -> String; 79] = [
    UiWindowDescription::decl,
    UiBootDescription::decl,
    UiBootTimes::decl,
    UiShutdownTimes::decl,
    UiSplashFrames::decl,
    UiTopBarDescription::decl,
    UiSongButton::decl,
    UiGlassColor::decl,
    UiBarButton::decl,
    UiActionId::decl,
    UiActionStanding::decl,
    UiSidebarDescription::decl,
    UiSidebarMode::decl,
    UiModeId::decl,
    UiButtonDescription::decl,
    UiStatus::decl,
    UiPageDescription::decl,
    UiSubwindowDescription::decl,
    UiDropdownAnchor::decl,
    UiTextBox::decl,
    UiDetailsDescription::decl,
    UiPageStripe::decl,
    UiCharacterGrid::decl,
    UiGridSpan::decl,
    UiGridMark::decl,
    UiLegendKey::decl,
    UiPageSection::decl,
    UiPageColor::decl,
    UiTabLabel::decl,
    UiTabId::decl,
    UiTabBoxMeasure::decl,
    UiColumnGroupDescription::decl,
    UiColumnDescription::decl,
    UiColumnFrame::decl,
    UiColumnMeasure::decl,
    UiEnvelopeDrawing::decl,
    UiDrawnStage::decl,
    UiDrawnPoint::decl,
    UiNotePart::decl,
    UiFieldDescription::decl,
    UiFieldTable::decl,
    UiFieldTableRow::decl,
    UiFieldControl::decl,
    UiFieldChoices::decl,
    UiFieldChoice::decl,
    UiTextArea::decl,
    UiListDescription::decl,
    UiListHeading::decl,
    UiListRow::decl,
    UiListCell::decl,
    UiArrangeDescription::decl,
    UiArrangeCorner::decl,
    UiTrackGroup::decl,
    UiTrackHeader::decl,
    UiSceneRow::decl,
    UiSceneHeader::decl,
    UiArrangeCell::decl,
    UiClipSummary::decl,
    UiLightId::decl,
    UiLightState::decl,
    UiLightReport::decl,
    UiLightReading::decl,
    UiTargetId::decl,
    UiUserInput::decl,
    UiKeyStroke::decl,
    UiModifiers::decl,
    UiPointerPress::decl,
    UiGridCell::decl,
    UiRegionClick::decl,
    UiKeyRegion::decl,
    UiPointerButton::decl,
    UiClickCount::decl,
    UiDragStep::decl,
    UiDragPhase::decl,
    UiTextEntry::decl,
    UiChosenAction::decl,
    UiDroppedFile::decl,
    UiChosenPath::decl,
    UiGlassRoom::decl,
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
    assert!(serde_json::from_str::<UiListCell>(declared).is_ok());
    assert!(serde_json::from_str::<UiListCell>(undeclared).is_err());
}

#[test]
fn an_input_refuses_a_field_it_does_not_declare() {
    let declared = r#"{"kind":"Key","key":"a","code":"KeyA","is_held":false,"modifiers":{"shift":false,"control":false,"alt":false,"command":false}}"#;
    let undeclared = r#"{"kind":"Key","key":"a","code":"KeyA","is_held":false,"repeat":true,"modifiers":{"shift":false,"control":false,"alt":false,"command":false}}"#;
    assert!(serde_json::from_str::<UiUserInput>(declared).is_ok());
    assert!(serde_json::from_str::<UiUserInput>(undeclared).is_err());
}
