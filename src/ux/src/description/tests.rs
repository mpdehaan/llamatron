// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::icon::Icon;
use llamatron_drawing::clip_picture::{
    ClipPicture, ClipPictureKind, PictureBox, PICTURE_ACROSS, PICTURE_DOWN,
};
use llamatron_drawing::drawn::{
    BarCuts, BarLook, CellSpan, CornerSign, Dot, DotArea, Drawing, LineKind, NameSide,
    PlayHeadSpan, Primitive, Role, RoleRun, RowName, RowsMap, TrackColor, TrackSound, DOTS_ACROSS,
    DOTS_DOWN, PARTS_OF_A_DOT,
};
use llamatron_drawing::part_drawing::{
    FigureShade, OutputPicture, PartDrawing, PartFigure, PartPictures, SpeakersPicture,
};
use llamatron_drawing::part_picture::{
    PartCurve, PartCurveRole, PartCurveShape, PartPicture, PartPictureKind, PartPictureMark,
    PartPictureMoment, PartPicturePoint, PART_PICTURE_SIDE,
};
use llamatron_drawing::pattern_grid::PatternGridWidths;
use llamatron_drawing::ramp_graph::{
    RampPicture, RampPictureLevel, RampPictureSquare, RampPictureText, RAMP_GRAPH_COLUMNS,
    RAMP_GRAPH_LINES,
};
use llamatron_drawing::route_flows::{FlowEnd, RouteFlow, RouteFlows};
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::global::glass_color::GlassColor;
use llamatron_model::pages::artwork::{Artwork, PageArtwork};
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::page::PanelHeight;
use llamatron_model::pages::page_tab::{TabTile, TilePlace};
use llamatron_session::dragging::LandingKind;
use llamatron_session::navigation::open_pages::VisitId;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::status::StatusMessage;
use ts_rs::{Config, TS};

use crate::description::arrange::{
    UiAddSceneDrops, UiArrangeCell, UiArrangeCorner, UiArrangeDescription, UiClipSummary,
    UiSceneHeader, UiSceneRow, UiTrackGroup, UiTrackHeader,
};
use crate::description::boot::{UiBootDescription, UiBootTimes, UiShutdownTimes};
use crate::description::button_bar::{UiBarButton, UiButtonFace};
use crate::description::context_bar::{UiContextBarDescription, UiContextCell};
use crate::description::details::{
    UiBoxButton, UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldTable, UiFieldTableRow,
    UiGaugeTextCells, UiGroupStyle, UiPanelGroup, UiPartPanel, UiPlacedButton, UiTabBoxMeasure,
    UiTabLabel, UiTabRow, UiTileSettings,
};
use crate::description::drag::{UiDragDescription, UiDragLook, UiLanding};
use crate::description::drawing::{UiDrawing, UiDrawingHeight};
use crate::description::legend::{UiLegendDescription, UiLegendKey};
use crate::description::list::{
    UiListDescription, UiListHeading, UiListMark, UiListRow, UiRowButton, UiRowTint,
};
use crate::description::page::{UiPageCursor, UiPageDescription};
use crate::description::pattern_row::{UiAddingButton, UiPatternRow, UiPlacedPattern};
use crate::description::patterns::{UiPatternFacts, UiPatternTile, UiPatternsPart};
use crate::description::sidebar::{UiSidebarCursor, UiSidebarDescription};
use crate::description::subwindow::{
    UiDropdownAnchor, UiDropdownFoot, UiFileLine, UiFilesPart, UiSearchLine, UiShownFolder,
    UiSubwindowDescription, UiSubwindowStyle, UiTextBox,
};
use crate::description::top_bar::{UiCurrentSong, UiTopBarDescription};
use crate::description::window::{UiScroll, UiWindowDescription};
use crate::lights::{
    UiClock, UiLightId, UiLightReading, UiLightReport, UiLightState, UiOutputReading, UiSceneTime,
    UiSoundingParts,
};
use crate::looks::measures::{
    BOX_PADDINGS_CELLS, COLUMN_GAP_CELLS, GAUGE_CELLS, GAUGE_SEGMENTS, HEADER_GAP_CELLS,
    HEADER_INDENT_CELLS, HEADER_LABEL_GAP_CELLS, HEADER_PADDINGS_CELLS, LABEL_GAP_CELLS,
    MARKS_CELLS, PANEL_GAUGE_CELLS, STEPS_TYPE_PERCENT, VALUE_GAP_CELLS,
};
use crate::window::input::{
    UiChosenAction, UiClickCount, UiDragPhase, UiDragStep, UiDroppedFile, UiGlassRoom, UiGridCell,
    UiKeyStroke, UiLegendClick, UiModifiers, UiOutsidePress, UiPointerButton, UiPointerPress,
    UiRegionClick, UiRowsScroll, UiTextEntry, UiTilesRoom, UiTopBarRoom, UiUserInput,
};
use crate::window::targets::UiTargetId;

/// The page's types, written by `ts-rs` from the Rust types and committed, never typed by hand.
const COMMITTED_TYPES: &str = include_str!("../../tauri/web/src/generated/descriptions.ts");
const GENERATED_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tauri/web/src/generated/descriptions.ts");
const HEADER: &str = "// llamatron: a music program\n// Copyright (C) 2026  Michael DeHaan\n\
// SPDX-License-Identifier: GPL-3.0-or-later\n// Written by `make -f Makefile.dev build-page-types` \
from the description types of src/ux/src/; never edited by hand.\n\n";

/// Every type the page reads or sends, as `ts-rs` declares it.
const DECLARATIONS: [fn(&Config) -> String; 155] = [
    UiWindowDescription::decl,
    UiScroll::decl,
    UiDragDescription::decl,
    UiDragLook::decl,
    UiLanding::decl,
    LandingKind::decl,
    UiBootDescription::decl,
    UiBootTimes::decl,
    UiShutdownTimes::decl,
    UiTopBarDescription::decl,
    UiCurrentSong::decl,
    GlassColor::decl,
    UiBarButton::decl,
    UiButtonFace::decl,
    Command::decl,
    Icon::decl,
    Availability::decl,
    UiSidebarDescription::decl,
    UiSidebarCursor::decl,
    ListGroupKind::decl,
    StatusMessage::decl,
    UiPageDescription::decl,
    UiPageCursor::decl,
    ClipPicture::decl,
    PictureBox::decl,
    ClipPictureKind::decl,
    PartDrawing::decl,
    PartPictures::decl,
    PartFigure::decl,
    FigureShade::decl,
    RouteFlows::decl,
    FlowEnd::decl,
    RouteFlow::decl,
    OutputPicture::decl,
    SpeakersPicture::decl,
    PartPicture::decl,
    PartPictureKind::decl,
    PartPicturePoint::decl,
    PartPictureMark::decl,
    RampPicture::decl,
    RampPictureLevel::decl,
    RampPictureSquare::decl,
    RampPictureText::decl,
    PartCurve::decl,
    PartCurveRole::decl,
    PartCurveShape::decl,
    UiSubwindowDescription::decl,
    UiSubwindowStyle::decl,
    UiFilesPart::decl,
    UiShownFolder::decl,
    UiFileLine::decl,
    UiPatternsPart::decl,
    UiPatternTile::decl,
    UiPatternFacts::decl,
    UiDropdownAnchor::decl,
    UiDropdownFoot::decl,
    UiTextBox::decl,
    UiSearchLine::decl,
    UiDetailsDescription::decl,
    PageArtwork::decl,
    Artwork::decl,
    UiContextBarDescription::decl,
    UiContextCell::decl,
    VisitId::decl,
    UiDrawing::decl,
    Drawing::decl,
    LineKind::decl,
    UiDrawingHeight::decl,
    RoleRun::decl,
    CellSpan::decl,
    Role::decl,
    Primitive::decl,
    BarLook::decl,
    BarCuts::decl,
    TrackColor::decl,
    TrackSound::decl,
    NameSide::decl,
    CornerSign::decl,
    Dot::decl,
    DotArea::decl,
    PlayHeadSpan::decl,
    RowsMap::decl,
    RowName::decl,
    UiLegendKey::decl,
    UiLegendDescription::decl,
    UiBoxButton::decl,
    UiTabRow::decl,
    UiTabLabel::decl,
    UiTileSettings::decl,
    UiPlacedButton::decl,
    UiPatternRow::decl,
    UiPlacedPattern::decl,
    UiAddingButton::decl,
    TabTile::decl,
    TilePlace::decl,
    UiTabBoxMeasure::decl,
    UiColumnGroupDescription::decl,
    UiGroupStyle::decl,
    UiColumnDescription::decl,
    UiColumnFrame::decl,
    UiPartPanel::decl,
    UiPanelGroup::decl,
    PanelHeight::decl,
    UiColumnMeasure::decl,
    UiGaugeTextCells::decl,
    UiFieldDescription::decl,
    UiFieldTable::decl,
    UiFieldTableRow::decl,
    UiFieldControl::decl,
    TextArea::decl,
    UiListDescription::decl,
    UiListHeading::decl,
    UiListRow::decl,
    UiRowTint::decl,
    UiRowButton::decl,
    UiListMark::decl,
    UiArrangeDescription::decl,
    UiArrangeCorner::decl,
    UiTrackGroup::decl,
    UiTrackHeader::decl,
    UiSceneRow::decl,
    UiAddSceneDrops::decl,
    UiSceneHeader::decl,
    UiArrangeCell::decl,
    UiClipSummary::decl,
    UiLightId::decl,
    UiLightState::decl,
    UiLightReport::decl,
    UiClock::decl,
    UiLightReading::decl,
    UiSceneTime::decl,
    UiOutputReading::decl,
    UiSoundingParts::decl,
    PartPictureMoment::decl,
    UiTargetId::decl,
    UiUserInput::decl,
    UiKeyStroke::decl,
    UiModifiers::decl,
    UiPointerPress::decl,
    UiGridCell::decl,
    UiLegendClick::decl,
    UiOutsidePress::decl,
    UiRegionClick::decl,
    KeyRegion::decl,
    UiPointerButton::decl,
    UiClickCount::decl,
    UiDragStep::decl,
    UiDragPhase::decl,
    UiTextEntry::decl,
    UiChosenAction::decl,
    UiDroppedFile::decl,
    UiGlassRoom::decl,
    UiTopBarRoom::decl,
    UiTilesRoom::decl,
    UiRowsScroll::decl,
];

/// Every type the page reads or sends, after the file's header, each union tagged by a field followed by its tags'
/// constants.
fn page_types() -> String {
    let config = Config::default();
    let exported: String = DECLARATIONS
        .iter()
        .map(|declaration| {
            let declared = declaration(&config);
            format!("export {declared}\n{}", tag_constants(&declared))
        })
        .collect();
    format!("{HEADER}{exported}")
}

/// What opens a variant of a union tagged by a field, as `ts-rs` writes it: `{ "look": "Arrange" }`.
const TAG_OPENING: &str = "{ \"";
const TAG_BETWEEN: &str = "\": \"";
const QUOTE: char = '"';

/// A union tagged by a field, as its declaration `type UiPageDescription = { "look": "Details" } & ...` writes it: its
/// tags as one constant the page's code reads in place of typing a tag again, named after the type and the field
/// (`UiPageDescriptionLooks.Details`); nothing for any other type.
fn tag_constants(declared: &str) -> String {
    let Some((name, union)) = declared.trim_start_matches("type ").split_once(" = ") else {
        return String::new();
    };
    let tagged: Vec<(&str, &str)> = union
        .split(TAG_OPENING)
        .skip(1)
        .filter_map(|variant| {
            let (field, rest) = variant.split_once(TAG_BETWEEN)?;
            Some((field, rest.split_once(QUOTE)?.0))
        })
        .collect();
    let Some((field, _)) = tagged.first() else {
        return value_constants(name, union);
    };
    let tags: String = tagged.iter().map(|(_, tag)| format!("{tag}: \"{tag}\", ")).collect();
    let mut constant = field.to_string();
    constant[..1].make_ascii_uppercase();
    format!("export const {name}{constant}s = {{ {tags}}} as const;\n")
}

/// What stands between two values of a union of names, as `ts-rs` writes it: `"Enabled" | "Active"`.
const VALUES_BETWEEN: &str = " | ";
/// What ends a declaration.
const DECLARATION_END: char = ';';

/// The names of a union of names, as its declaration `type Availability = "Enabled" | "Active" | ...` writes it; none
/// for a union of anything else.
fn value_names(union: &str) -> Option<Vec<&str>> {
    let union = union.trim_end().trim_end_matches(DECLARATION_END);
    let values = union.split(VALUES_BETWEEN);
    values.map(|value| value.strip_prefix(QUOTE)?.strip_suffix(QUOTE)).collect()
}

/// A union of names as one constant the page's code reads in place of typing a name again, named after the type
/// (`AvailabilityValues.Enabled`); nothing for a union of anything else.
fn value_constants(name: &str, union: &str) -> String {
    let Some(values) = value_names(union).filter(|values| values.len() > 1) else {
        return String::new();
    };
    let tags: String = values.iter().map(|value| format!("{value}: \"{value}\", ")).collect();
    format!("export const {name}Values = {{ {tags}}} as const;\n")
}

/// The style sheet of the measures a column's parts take, written from the Rust that measures columns.
const COMMITTED_MEASURES: &str = include_str!("../../tauri/web/src/generated/measures.css");
const MEASURES_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tauri/web/src/generated/measures.css");
const MEASURES_HEADER: &str =
    "/* llamatron: a music program */\n/* Copyright (C) 2026  Michael DeHaan */\n\
/* SPDX-License-Identifier: GPL-3.0-or-later */\n/* Written by `make -f Makefile.dev \
build-page-types` from src/ux/src/looks/measures.rs; never edited by hand. */\n\n";
/// The unit of the style sheet's measures in character cells, and what stands around the tokens: every token is declared
/// on the page and again on its glass.
mod test_names {
    pub(super) const CELLS_UNIT: &str = "ch";
}
use test_names::CELLS_UNIT;
const TOKENS_OPEN: &str = ":root,\n.glass-stack {\n";
const TOKENS_CLOSE: &str = "}\n";

/// A grid's label's width, which a step's width does not depend on.
const ANY_LABEL: usize = 0;

/// The tokens of the measures, each by its name in the style sheet and its measure in cells, with its unit where it
/// has one.
fn measure_tokens() -> Vec<(&'static str, String)> {
    let cells = |count: u32| format!("{count}{CELLS_UNIT}");
    vec![
        ("--box-paddings", cells(BOX_PADDINGS_CELLS)),
        ("--label-value-gap", cells(LABEL_GAP_CELLS)),
        ("--glass-column-gap", cells(COLUMN_GAP_CELLS)),
        ("--value-gap", cells(VALUE_GAP_CELLS)),
        ("--marks-width", cells(MARKS_CELLS - VALUE_GAP_CELLS)),
        ("--header-indent", cells(HEADER_INDENT_CELLS)),
        ("--header-label-value-gap", cells(HEADER_LABEL_GAP_CELLS)),
        ("--header-paddings", cells(HEADER_PADDINGS_CELLS)),
        ("--header-column-gap", cells(HEADER_GAP_CELLS)),
        ("--gauge-width", cells(GAUGE_CELLS)),
        ("--panel-gauge-width", cells(PANEL_GAUGE_CELLS)),
        ("--steps-type-percent", STEPS_TYPE_PERCENT.to_string()),
        ("--gauge-segments", GAUGE_SEGMENTS.to_string()),
        ("--dots-across", DOTS_ACROSS.to_string()),
        ("--dots-down", DOTS_DOWN.to_string()),
        ("--parts-of-a-dot", PARTS_OF_A_DOT.to_string()),
        ("--part-picture-side", PART_PICTURE_SIDE.to_string()),
        ("--picture-across", PICTURE_ACROSS.to_string()),
        ("--picture-down", PICTURE_DOWN.to_string()),
        ("--ramp-graph-width", cells(RAMP_GRAPH_COLUMNS)),
        ("--ramp-graph-lines", RAMP_GRAPH_LINES.to_string()),
        ("--step-cells", PatternGridWidths::with_label(ANY_LABEL).step_width().to_string()),
    ]
}

/// The style sheet of the measures, after its header.
fn measures_css() -> String {
    let lines: String =
        measure_tokens().iter().map(|(name, value)| format!("  {name}: {value};\n")).collect();
    format!("{MEASURES_HEADER}{TOKENS_OPEN}{lines}{TOKENS_CLOSE}")
}

#[test]
fn the_page_types_and_measures_are_the_ones_generated_from_the_rust() {
    let hint = "run: make -f Makefile.dev build-page-types";
    assert_eq!(page_types(), COMMITTED_TYPES, "{hint}");
    assert_eq!(measures_css(), COMMITTED_MEASURES, "{hint}");
}

#[test]
#[ignore = "writes the page's generated types and measures; run after a description type or a measure changes"]
fn write_page_types() {
    std::fs::write(GENERATED_PATH, page_types()).expect("the generated types are written");
    std::fs::write(MEASURES_PATH, measures_css()).expect("the generated measures are written");
}

/// The window's style sheets.
const STYLE_SHEETS: [&str; 5] = [
    include_str!("../../tauri/web/styles/tokens.css"),
    include_str!("../../tauri/web/styles/glass.css"),
    include_str!("../../tauri/web/styles/shell.css"),
    include_str!("../../tauri/web/styles/widgets.css"),
    include_str!("../../tauri/web/styles/boot.css"),
];
/// How a rule names a role of a drawing.
const ROLE_CLASS: &str = ".role-";
/// The roles the style sheet gives no look, so that they are drawn as plain text.
const PLAIN_ROLES: [Role; 12] = [
    Role::Plain,
    Role::Label,
    Role::Chosen,
    Role::Value,
    Role::Heading,
    Role::Key,
    Role::Edge,
    Role::DimEdge,
    Role::ChosenEdge,
    Role::ValueError,
    Role::Sounding,
    Role::Stock,
];

/// The names the style sheets' rules write after an opening, such as every color after `[data-glass='`.
fn styled_names(opening: &str) -> BTreeSet<&'static str> {
    let named = STYLE_SHEETS.iter().flat_map(|sheet| sheet.split(opening).skip(1));
    let name = |rule: &'static str| {
        let end = rule.find(|letter: char| !letter.is_ascii_alphanumeric());
        &rule[..end.unwrap_or(rule.len())]
    };
    named.map(name).collect()
}

/// A rule of the style sheets that names a light's state, a color, a role, a kind of line or a landing names
/// one a description can give, so that a name changed in Rust does not leave its rule matching nothing.
#[test]
fn every_name_a_style_rule_writes_is_one_a_description_can_give() {
    let types = Config::default();
    let sets = [
        ("[data-glass='", GlassColor::inline(&types)),
        ("[data-state='", UiLightState::inline(&types)),
        (ROLE_CLASS, Role::inline(&types)),
        (".lines-", LineKind::inline(&types)),
        (".landing-bar.across.", LandingKind::inline(&types)),
        (".landing-bar.down.", LandingKind::inline(&types)),
    ];
    for (opening, union) in &sets {
        let given = value_names(union).expect("the set is names");
        let styled = styled_names(opening);
        assert!(!styled.is_empty(), "no rule names anything after {opening}");
        for name in styled {
            assert!(given.contains(&name), "{opening}{name} is in no description");
        }
    }
}

/// Every role a drawing gives its text and shapes has a rule in the style sheet, or is one of those named as plain,
/// never both, so that a new role is not drawn plain unseen.
#[test]
fn every_role_of_a_drawing_has_a_look_or_is_named_as_plain() {
    let union = Role::inline(&Config::default());
    let roles: BTreeSet<&str> =
        value_names(&union).expect("the roles are names").into_iter().collect();
    let plain: BTreeSet<String> = PLAIN_ROLES.iter().map(|role| format!("{role:?}")).collect();
    let styled = styled_names(ROLE_CLASS);
    for role in &roles {
        assert_ne!(styled.contains(role), plain.contains(*role), "the look of {role}");
    }
}

#[test]
fn a_description_refuses_a_field_it_does_not_declare() {
    let declared = r#"{"command":"Split","keys":"X","title":"Split"}"#;
    let undeclared = r#"{"command":"Split","keys":"X","title":"Split","color":"red"}"#;
    assert!(serde_json::from_str::<UiLegendKey>(declared).is_ok());
    assert!(serde_json::from_str::<UiLegendKey>(undeclared).is_err());
}

#[test]
fn an_input_refuses_a_field_it_does_not_declare() {
    let declared = r#"{"kind":"Key","key":"a","is_held":false,"modifiers":{"shift":false,"control":false,"command":false}}"#;
    let undeclared = r#"{"kind":"Key","key":"a","is_held":false,"repeat":true,"modifiers":{"shift":false,"control":false,"command":false}}"#;
    assert!(serde_json::from_str::<UiUserInput>(declared).is_ok());
    assert!(serde_json::from_str::<UiUserInput>(undeclared).is_err());
}
