// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Written by `cargo test -p llamatron-ux -- --ignored write_page_types` from the description types of src/ux/src/; never edited by hand.

export type UiWindowDescription = { 
/**
 * A number in the page's JSON, which `ts-rs` would otherwise type as a `bigint`.
 */
revision: number, top_bar: UiTopBarDescription | null, sidebar: UiSidebarDescription | null, 
/**
 * The sidebar's cursors and its foot's buttons where only they changed, the sidebar left out.
 */
sidebar_cursor: UiSidebarCursor | null, path: UiPathDescription | null, page: UiPageDescription | null, 
/**
 * The pictures Arrange's clips name that the page has not been given, by their patterns' names.
 */
clip_pictures: { [key in string]: ClipPicture }, 
/**
 * What the tiles of the parts of the instrument shown show that the page has not been given, by the parts' keys.
 */
part_pictures: { [key in string]: PartDrawing }, 
/**
 * The page's cursor where it alone moved, the page left out.
 */
page_cursor: UiPageCursor | null, legend: UiLegendDescription | null, subwindow: UiSubwindowDescription | null, status: StatusMessage | null, system_items_taken: Array<Command>, 
/**
 * The keys, by the web engine's names, that the window takes with Control or Command held wherever a text box
 * has the caret; the menu bar takes every other Command chord.
 */
chord_keys: Array<string>, boot: UiBootDescription | null, 
/**
 * The way the page scrolls what stands in front, given once after the key; left out in every other description.
 */
scroll?: UiScroll, 
/**
 * The drag under way, given whole every time; left out while nothing is dragged.
 */
drag?: UiDragDescription, };
export type UiScroll = "Up" | "Down" | "ToSection";
export const UiScrollValues = { Up: "Up", Down: "Down", ToSection: "ToSection", } as const;
export type UiDragDescription = { look: UiDragLook, icon: Icon | null, name: string, from: UiTargetId | null, landing: UiLanding | null, };
export type UiDragLook = { "kind": "AsItsBox" } | { "kind": "AsAClip", picture: string | null, } | { "kind": "Named" } | { "kind": "NamedBox" } | { "kind": "NameAtCorner" };
export const UiDragLookKinds = { AsItsBox: "AsItsBox", AsAClip: "AsAClip", Named: "Named", NamedBox: "NamedBox", NameAtCorner: "NameAtCorner", } as const;
export type UiLanding = { target: UiTargetId, kind: LandingKind, };
export type LandingKind = "Before" | "After" | "Onto";
export const LandingKindValues = { Before: "Before", After: "After", Onto: "Onto", } as const;
export type UiBootDescription = { times: UiBootTimes, shutdown: UiShutdownTimes, is_played: boolean, };
export type UiBootTimes = { dark: number, power: number, self_test: number, phosphor: number, settle: number, blink: number, digits: number, };
export type UiShutdownTimes = { flicker: number, light_out: number, glow: number, };
export type UiTopBarDescription = { is_off: boolean, leaving_order: Array<Array<TopBarPart>>, arrange_buttons: Array<UiBarButton>, set_name: string, set_buttons: Array<UiBarButton>, song: UiSongButton, wizard_buttons: Array<UiBarButton>, buttons: Array<UiBarButton>, clock_text: string, cursor: Command | null, glass_color: UiGlassColor, 
/**
 * The size of the glass's type, as a percentage of the size its tokens declare.
 */
type_size_percent: number, };
export type TopBarPart = { "kind": "Stripe" } | { "kind": "Button", command: Command, };
export const TopBarPartKinds = { Stripe: "Stripe", Button: "Button", } as const;
export type UiSongButton = { name: string, settings: UiBarButton | null, songs: UiBarButton | null, };
export type UiGlassColor = "Green" | "Blue";
export const UiGlassColorValues = { Green: "Green", Blue: "Blue", } as const;
export type UiBarButton = { action: Command, icon: Icon | null, face: UiButtonFace | null, title: string, hint: string, availability: Availability, starts_group: boolean, };
export type UiButtonFace = { icon: Icon, text: string, 
/**
 * The cells of the widest text the face can show, whose room its text takes whatever it shows, so that its button
 * keeps its width.
 */
widest_cells: number, };
export type Command = "About" | "Power" | "Quit" | "Open" | "ImportMidi" | "Save" | "ExportLiveSet" | "ExportStems" | "ExportMultitrack" | "ExportClips" | "ExportGeneralMidi" | "ExportWav" | "KeysList" | "ChooseInDialog" | "Cancel" | "CloseNotice" | "Back" | "Jump" | "Home" | "Undo" | "Redo" | "Cut" | "Copy" | "Paste" | "Delete" | "PreviewPattern" | "PreviewWords" | "Play" | "Listen" | "Loop" | "Stop" | "Silence" | "InsertScene" | "InsertTrack" | "Fracture" | "SceneView" | "SongSettings" | "KeyswitchMap" | "OpenPlugin" | "MeasureLatency" | "NewDevice" | "SaveDevice" | "DeleteDevice" | "ResetPart" | "SwitchTab" | "Scroll" | "Octave" | "Section" | "InsertStep" | "RemoveStep" | "CellLength" | "ReadyMade" | "PickProgression" | "Size" | "Munge" | "LoadOver" | "Chord" | "Keyswitch" | "Grab" | "Split" | "SharpOrFlat" | "EntrySize" | "Adjust" | "Clear" | "EditCell" | "Rename" | "MoveRow" | "CarryRow" | "DropRow" | "SongWizard" | "Apply" | "SetSettings" | "Export" | "Songs" | "SaveAs" | "NewSet" | "Yes" | "No" | "Add" | "AddGroup" | "OpenOrCloseSection" | "ChooseIcon" | "PatternsMode" | "ScalesMode" | "MixersMode" | "DrawsMode" | "GeneratorsMode" | "GroovesMode" | "PreviousMode" | "NextMode" | "RenameRow" | "RenameGroup" | "DeleteGroup" | "Toggle" | "AddClip" | "AddTrack" | "AddScene" | "Mute" | "Solo" | "RenameTrack" | "RenameScene" | "BackToArrange" | "GlassColor" | "LargerType" | "SmallerType" | "HearVoice" | "OpenInstrument" | "MidiRecording" | "AuditionNotes";
export const CommandValues = { About: "About", Power: "Power", Quit: "Quit", Open: "Open", ImportMidi: "ImportMidi", Save: "Save", ExportLiveSet: "ExportLiveSet", ExportStems: "ExportStems", ExportMultitrack: "ExportMultitrack", ExportClips: "ExportClips", ExportGeneralMidi: "ExportGeneralMidi", ExportWav: "ExportWav", KeysList: "KeysList", ChooseInDialog: "ChooseInDialog", Cancel: "Cancel", CloseNotice: "CloseNotice", Back: "Back", Jump: "Jump", Home: "Home", Undo: "Undo", Redo: "Redo", Cut: "Cut", Copy: "Copy", Paste: "Paste", Delete: "Delete", PreviewPattern: "PreviewPattern", PreviewWords: "PreviewWords", Play: "Play", Listen: "Listen", Loop: "Loop", Stop: "Stop", Silence: "Silence", InsertScene: "InsertScene", InsertTrack: "InsertTrack", Fracture: "Fracture", SceneView: "SceneView", SongSettings: "SongSettings", KeyswitchMap: "KeyswitchMap", OpenPlugin: "OpenPlugin", MeasureLatency: "MeasureLatency", NewDevice: "NewDevice", SaveDevice: "SaveDevice", DeleteDevice: "DeleteDevice", ResetPart: "ResetPart", SwitchTab: "SwitchTab", Scroll: "Scroll", Octave: "Octave", Section: "Section", InsertStep: "InsertStep", RemoveStep: "RemoveStep", CellLength: "CellLength", ReadyMade: "ReadyMade", PickProgression: "PickProgression", Size: "Size", Munge: "Munge", LoadOver: "LoadOver", Chord: "Chord", Keyswitch: "Keyswitch", Grab: "Grab", Split: "Split", SharpOrFlat: "SharpOrFlat", EntrySize: "EntrySize", Adjust: "Adjust", Clear: "Clear", EditCell: "EditCell", Rename: "Rename", MoveRow: "MoveRow", CarryRow: "CarryRow", DropRow: "DropRow", SongWizard: "SongWizard", Apply: "Apply", SetSettings: "SetSettings", Export: "Export", Songs: "Songs", SaveAs: "SaveAs", NewSet: "NewSet", Yes: "Yes", No: "No", Add: "Add", AddGroup: "AddGroup", OpenOrCloseSection: "OpenOrCloseSection", ChooseIcon: "ChooseIcon", PatternsMode: "PatternsMode", ScalesMode: "ScalesMode", MixersMode: "MixersMode", DrawsMode: "DrawsMode", GeneratorsMode: "GeneratorsMode", GroovesMode: "GroovesMode", PreviousMode: "PreviousMode", NextMode: "NextMode", RenameRow: "RenameRow", RenameGroup: "RenameGroup", DeleteGroup: "DeleteGroup", Toggle: "Toggle", AddClip: "AddClip", AddTrack: "AddTrack", AddScene: "AddScene", Mute: "Mute", Solo: "Solo", RenameTrack: "RenameTrack", RenameScene: "RenameScene", BackToArrange: "BackToArrange", GlassColor: "GlassColor", LargerType: "LargerType", SmallerType: "SmallerType", HearVoice: "HearVoice", OpenInstrument: "OpenInstrument", MidiRecording: "MidiRecording", AuditionNotes: "AuditionNotes", } as const;
export type Icon = "Arrange" | "ArrowLeft" | "Burst" | "ChartLine" | "Clock" | "Computer" | "Cross" | "Curve" | "Dice" | "Divide" | "Drum" | "Ellipsis" | "Expand" | "Eye" | "FileExport" | "FileImport" | "Floppy" | "FolderOpen" | "FolderPlus" | "Gauge" | "Gear" | "Globe" | "Grid" | "Guitar" | "Hand" | "Headphones" | "HeadphonesSlashed" | "Key" | "Keyboard" | "Layers" | "Llama" | "MidiPort" | "Music" | "PaintRoller" | "Paragraph" | "PeopleArrows" | "Person" | "Play" | "PlayCircle" | "Power" | "Question" | "RotateLeft" | "Ruler" | "Shuffle" | "SimpleGauge" | "Sliders" | "SquareMinus" | "SquarePlus" | "Stairs" | "Steelpan" | "Stop" | "Table" | "TrendUp" | "Volume" | "Wand" | "Wrench";
export const IconValues = { Arrange: "Arrange", ArrowLeft: "ArrowLeft", Burst: "Burst", ChartLine: "ChartLine", Clock: "Clock", Computer: "Computer", Cross: "Cross", Curve: "Curve", Dice: "Dice", Divide: "Divide", Drum: "Drum", Ellipsis: "Ellipsis", Expand: "Expand", Eye: "Eye", FileExport: "FileExport", FileImport: "FileImport", Floppy: "Floppy", FolderOpen: "FolderOpen", FolderPlus: "FolderPlus", Gauge: "Gauge", Gear: "Gear", Globe: "Globe", Grid: "Grid", Guitar: "Guitar", Hand: "Hand", Headphones: "Headphones", HeadphonesSlashed: "HeadphonesSlashed", Key: "Key", Keyboard: "Keyboard", Layers: "Layers", Llama: "Llama", MidiPort: "MidiPort", Music: "Music", PaintRoller: "PaintRoller", Paragraph: "Paragraph", PeopleArrows: "PeopleArrows", Person: "Person", Play: "Play", PlayCircle: "PlayCircle", Power: "Power", Question: "Question", RotateLeft: "RotateLeft", Ruler: "Ruler", Shuffle: "Shuffle", SimpleGauge: "SimpleGauge", Sliders: "Sliders", SquareMinus: "SquareMinus", SquarePlus: "SquarePlus", Stairs: "Stairs", Steelpan: "Steelpan", Stop: "Stop", Table: "Table", TrendUp: "TrendUp", Volume: "Volume", Wand: "Wand", Wrench: "Wrench", } as const;
export type Availability = "Enabled" | "Active" | "Idle" | "Disabled" | "Hidden";
export const AvailabilityValues = { Enabled: "Enabled", Active: "Active", Idle: "Idle", Disabled: "Disabled", Hidden: "Hidden", } as const;
export type UiSidebarDescription = { keys_in: KeyRegion | null, modes: Array<UiSidebarMode>, mode_cursor: number, filter: UiTargetId, filter_placeholder: string, filter_longest: number, list: UiListDescription, buttons: Array<UiBarButton>, foot_cursor: Command | null, };
export type UiSidebarMode = { target: UiTargetId, id: SidebarMode, icon: Icon, title: string, hint: string, is_chosen: boolean, color: PageGroup, artwork: Artwork, };
export type UiSidebarCursor = { keys_in: KeyRegion | null, mode_cursor: number, cursor: UiTargetId | null, chosen: UiTargetId | null, buttons: Array<UiBarButton>, foot_cursor: Command | null, };
export type SidebarMode = "Patterns" | "Scales" | "Mixers" | "Draws" | "Generators" | "Grooves";
export const SidebarModeValues = { Patterns: "Patterns", Scales: "Scales", Mixers: "Mixers", Draws: "Draws", Generators: "Generators", Grooves: "Grooves", } as const;
export type ListGroupKind = "Ungrouped" | { "Named": string };
export type StatusMessage = { text: string, is_refusal: boolean, };
export type UiPageDescription = { "look": "Details" } & UiDetailsDescription | { "look": "List" } & UiListDescription | { "look": "Arrange" } & UiArrangeDescription;
export const UiPageDescriptionLooks = { Details: "Details", List: "List", Arrange: "Arrange", } as const;
export type UiPageCursor = { target: UiTargetId | null, };
export type ClipPicture = { kind: ClipPictureKind, steps: number, rows: number, beat: number, boxes: Array<PictureBox>, };
export type PictureBox = [left: number, top: number, width: number, height: number];
export type ClipPictureKind = "Notes" | "Strikes";
export const ClipPictureKindValues = { Notes: "Notes", Strikes: "Strikes", } as const;
export type PartDrawing = { "kind": "Pictures", "drawn": Array<PartPicture> } | { "kind": "Figure", "drawn": PartFigure } | { "kind": "Flows", "drawn": RouteFlows } | { "kind": "Output", "drawn": OutputPicture };
export const PartDrawingKinds = { Pictures: "Pictures", Figure: "Figure", Flows: "Flows", Output: "Output", } as const;
export type PartFigure = { portrait: Artwork, blocks: Array<Array<FigureShade>>, };
export type FigureShade = "Clear" | "Light" | "Middle" | "Dark";
export const FigureShadeValues = { Clear: "Clear", Light: "Light", Middle: "Middle", Dark: "Dark", } as const;
export type RouteFlows = { sources: Array<FlowEnd>, destinations: Array<FlowEnd>, flows: Array<RouteFlow>, is_named_on_tile: boolean, };
export type FlowEnd = { name: string, short_name: string, middle: number, };
export type RouteFlow = { slot: number, via: string | null, from: number, to: number, thickness: number, };
export type OutputPicture = { marks: Array<PartPictureMark>, pan: number, left: string, right: string, };
export type PartPicture = { heading: string, kind: PartPictureKind, is_on_tile: boolean, is_in_panel: boolean, base: number | null, levels: Array<number>, marks: Array<PartPictureMark>, curves: Array<PartCurve>, points: Array<PartPicturePoint>, caption: string | null, time_share: number, };
export type PartPictureKind = "Curves" | "Surface" | "Bands" | "Echoes" | "Outline" | "Path";
export const PartPictureKindValues = { Curves: "Curves", Surface: "Surface", Bands: "Bands", Echoes: "Echoes", Outline: "Outline", Path: "Path", } as const;
export type PartPicturePoint = { across: number, down: number, text: string, };
export type PartPictureMark = { across: number, text: string, };
export type PartCurve = { role: PartCurveRole, shape: PartCurveShape, points: Array<[number, number]>, };
export type PartCurveRole = "Own" | "Compared" | "Passed";
export const PartCurveRoleValues = { Own: "Own", Compared: "Compared", Passed: "Passed", } as const;
export type PartCurveShape = "Line" | "FilledToFoot" | "FilledToBase" | "Bars" | "Marks";
export const PartCurveShapeValues = { Line: "Line", FilledToFoot: "FilledToFoot", FilledToBase: "FilledToBase", Bars: "Bars", Marks: "Marks", } as const;
export type UiSubwindowDescription = { "state": "Closed" } | { "state": "Open", title: string, style: UiSubwindowStyle, close: Command | null, close_button: UiBarButton | null, tabs: UiTabRow, look: UiPageDescription, unseen_tabs: Array<UiPageDescription>, text_box: UiTextBox | null, buttons: Array<UiBarButton>, button_cursor: Command | null, search: UiSearchLine | null, dropdown?: UiSubwindowDescription, } | { "state": "Dropdown", anchor: UiDropdownAnchor, list: UiListDescription, search: UiSearchLine | null, leaving_closes: Command | null, title?: string, foot?: UiDropdownFoot, };
export const UiSubwindowDescriptionStates = { Closed: "Closed", Open: "Open", Dropdown: "Dropdown", } as const;
export type UiSubwindowStyle = "Plain" | "Wide";
export const UiSubwindowStyleValues = { Plain: "Plain", Wide: "Wide", } as const;
export type UiDropdownAnchor = { "kind": "Target", target: UiTargetId, } | { "kind": "DrawingCursor", target: UiTargetId, } | { "kind": "SongButton" };
export const UiDropdownAnchorKinds = { Target: "Target", DrawingCursor: "DrawingCursor", SongButton: "SongButton", } as const;
export type UiDropdownFoot = { text: string, widest_cells: number, };
export type UiTextBox = { target: UiTargetId, text: string, area: TextArea | null, longest: number, is_on_last_line: boolean, };
export type UiSearchLine = { text: string, placeholder: string, hidden_rows: number, };
export type UiDetailsDescription = { color: PageGroup, opening: UiDrawing | null, grid: UiDrawing | null, sections: Array<UiPageSection>, closing: UiDrawing | null, above_tabs: Array<UiColumnDescription>, tabs: UiTabRow, panel: UiPartPanel | null, tab_box: UiTabBoxMeasure, groups: Array<UiColumnGroupDescription>, 
/**
 * The buttons at the foot of the chosen tab's settings, where it has any.
 */
tab_buttons: Array<UiPlacedButton>, cursor: UiTargetId | null, buttons: Array<UiBarButton>, button_cursor: Command | null, remarks: Array<string>, table: UiFieldTable | null, marks: Array<UiBarButton>, artwork: PageArtwork | null, };
export type PageArtwork = { picture: Artwork, label: string, };
export type Artwork = "SquareOfRectangles" | "Record" | "Cabinet" | "Spade" | "Sierpinski" | "Fishbowl" | "Chip" | "SlipperyRoad" | "Rectangles" | "Paperclip" | "SpeakerWaves" | "Mountains" | "Staff" | "School" | "RecordPlayer" | "Cards" | "Tree" | "TalkingComputer" | "RobotWithAntenna" | "WindUpRobot";
export const ArtworkValues = { SquareOfRectangles: "SquareOfRectangles", Record: "Record", Cabinet: "Cabinet", Spade: "Spade", Sierpinski: "Sierpinski", Fishbowl: "Fishbowl", Chip: "Chip", SlipperyRoad: "SlipperyRoad", Rectangles: "Rectangles", Paperclip: "Paperclip", SpeakerWaves: "SpeakerWaves", Mountains: "Mountains", Staff: "Staff", School: "School", RecordPlayer: "RecordPlayer", Cards: "Cards", Tree: "Tree", TalkingComputer: "TalkingComputer", RobotWithAntenna: "RobotWithAntenna", WindUpRobot: "WindUpRobot", } as const;
export type UiPathDescription = { parts: Array<UiPathPart>, separator: string, text: string, status_separator: string, };
export type UiPathPart = { caption: Caption, target: UiTargetId, };
export type Caption = { label: string, name: string, after: string, icon: Icon | null, };
export type UiDrawing = { target: UiTargetId | null, height: UiDrawingHeight, drawing: Drawing, };
export type Drawing = { lines: Array<string>, line_kind: LineKind, runs: Array<RoleRun>, centered: Array<CellSpan>, primitives: Array<Primitive>, play_head: PlayHeadSpan | null, overview_play_head: PlayHeadSpan | null, scrolled_rows: ScrolledRows | null, };
export type LineKind = "Text" | "NoteRow" | "EditedRow";
export const LineKindValues = { Text: "Text", NoteRow: "NoteRow", EditedRow: "EditedRow", } as const;
export type UiDrawingHeight = "Room" | "OwnLines";
export const UiDrawingHeightValues = { Room: "Room", OwnLines: "OwnLines", } as const;
export type RoleRun = { line: number, column: number, width: number, role: Role, };
export type CellSpan = { line: number, column: number, width: number, };
export type Role = "Plain" | "Label" | "Chosen" | "Value" | "Heading" | "Remark" | "Key" | "Edge" | "DimEdge" | "ChosenEdge" | "ValueError" | "Cursor" | "CursorGap" | "CursorLine" | "CursorLabel" | "ChordKey" | "ScaleKey" | "OutsideKey" | "Sounding" | "Stock" | "GridFrame" | "GridLine" | "Inherited" | "Blocked" | "Note" | "ChordNote" | "HollowNote" | "OnNote" | "DragHandle" | "StepLine" | "BeatLine" | "GroupLine" | "BarLine" | "OctaveBoundary" | "PitchLine" | "OutsideRow" | "ChordCell" | "ChordName" | "BeatNumber" | "OverSteps" | "NoteBehind" | "PartOnScreen" | "Gauge" | "SoftHit" | "MediumHit" | "HardHit";
export const RoleValues = { Plain: "Plain", Label: "Label", Chosen: "Chosen", Value: "Value", Heading: "Heading", Remark: "Remark", Key: "Key", Edge: "Edge", DimEdge: "DimEdge", ChosenEdge: "ChosenEdge", ValueError: "ValueError", Cursor: "Cursor", CursorGap: "CursorGap", CursorLine: "CursorLine", CursorLabel: "CursorLabel", ChordKey: "ChordKey", ScaleKey: "ScaleKey", OutsideKey: "OutsideKey", Sounding: "Sounding", Stock: "Stock", GridFrame: "GridFrame", GridLine: "GridLine", Inherited: "Inherited", Blocked: "Blocked", Note: "Note", ChordNote: "ChordNote", HollowNote: "HollowNote", OnNote: "OnNote", DragHandle: "DragHandle", StepLine: "StepLine", BeatLine: "BeatLine", GroupLine: "GroupLine", BarLine: "BarLine", OctaveBoundary: "OctaveBoundary", PitchLine: "PitchLine", OutsideRow: "OutsideRow", ChordCell: "ChordCell", ChordName: "ChordName", BeatNumber: "BeatNumber", OverSteps: "OverSteps", NoteBehind: "NoteBehind", PartOnScreen: "PartOnScreen", Gauge: "Gauge", SoftHit: "SoftHit", MediumHit: "MediumHit", HardHit: "HardHit", } as const;
export type Primitive = { "kind": "Line", from: Dot, to: Dot, role: Role, } | { "kind": "Box", area: DotArea, role: Role, } | { "kind": "Path", points: Array<Dot>, role: Role, } | { "kind": "Handle", area: DotArea, } | { "kind": "Notes", area: DotArea, boxes: Array<PictureBox>, role: Role, };
export const PrimitiveKinds = { Line: "Line", Box: "Box", Path: "Path", Handle: "Handle", Notes: "Notes", } as const;
export type Dot = { x: number, y: number, };
export type DotArea = { left: number, top: number, width: number, height: number, };
export type PlayHeadSpan = { first_step: number, last_step: number, left: number, width: number, top: number, bottom: number, };
export type ScrolledRows = { first: number, shown: number, count: number, top: number, bottom: number, right: number, };
export type UiLegendKey = { command: Command, keys: string, title: string, };
export type UiLegendDescription = { keys: Array<UiLegendKey>, rooms: Array<Array<UiLegendKey>>, };
export type UiPageSection = { target: UiTargetId, title: string, mark: string, line: string, is_open: boolean, grid: UiDrawing, };
export type PageGroup = "Arrange" | "Patterns" | "Generators" | "Scales" | "Grooves" | "Mixers" | "Instruments" | "Draws" | "Set";
export const PageGroupValues = { Arrange: "Arrange", Patterns: "Patterns", Generators: "Generators", Scales: "Scales", Grooves: "Grooves", Mixers: "Mixers", Instruments: "Instruments", Draws: "Draws", Set: "Set", } as const;
export type UiTabRow = { labels: Array<UiTabLabel>, };
export type UiTabLabel = { target: UiTargetId, icon: Icon | null, title: string, is_chosen: boolean, is_group_start: boolean, is_on: boolean | null, tile?: TabTile, settings?: UiTileSettings, };
export type UiTileSettings = { columns: Array<UiColumnDescription>, buttons: Array<UiPlacedButton>, };
export type UiPlacedButton = { target: UiTargetId, button: UiBarButton, };
export type TabTile = { place: TilePlace, title: string, detail: string, panel_detail: string | null, tabs_across: number, label: string | null, label_detail: string | null, part: string | null, level_percent: number, is_unused: boolean, is_empty: boolean, is_count: boolean, short_title: string, has_settings: boolean, };
export type TilePlace = { row: number, column: number, rows: number, columns: number, };
export type UiTabBoxMeasure = { rows: number, has_remarks: boolean, };
export type UiColumnGroupDescription = { list: UiListDescription | null, columns: Array<UiColumnDescription>, style: UiGroupStyle, };
export type UiGroupStyle = "Columns" | "Header";
export const UiGroupStyleValues = { Columns: "Columns", Header: "Header", } as const;
export type UiColumnDescription = { heading: string | null, 
/**
 * The headings beside its own, where it lists a tab's items with a gauge and a text each.
 */
detail_headings?: UiDetailHeadings, measure: UiColumnMeasure, fields: Array<UiFieldDescription>, info?: UiInfoText, heading_target?: UiTargetId, blank_lines_above: number, frame: UiColumnFrame, };
export type UiInfoText = { text: string, spanned_boxes: number, };
export type UiDetailHeadings = { gauge: string, text: string, };
export type UiColumnFrame = "Unboxed" | "Items" | "Boxed" | "Joined";
export const UiColumnFrameValues = { Unboxed: "Unboxed", Items: "Items", Boxed: "Boxed", Joined: "Joined", } as const;
export type UiPartPanel = { title: string, detail: string, groups: Array<UiPanelGroup>, };
export type UiPanelGroup = { name: string, target: UiTargetId, first: UiTargetId, };
export type UiColumnMeasure = { label_cells: number, value_cells: number, 
/**
 * The widest text that any of its gauges can show beside it, none where it has no gauge.
 */
gauge_text_cells: number, 
/**
 * The widths of its lines of two fields, where it has such lines.
 */
pair?: UiPairMeasure, };
export type UiPairMeasure = { first_cells: number, second_cells: number, };
export type UiFieldDescription = { target: UiTargetId, label: string, value_text: string, control: UiFieldControl, source_text: string | null, is_locked: boolean, 
/**
 * The heading over the field, with a blank line above it, where the field is the first of a group of its column's.
 */
heading_above?: string, 
/**
 * Whether a blank line alone is over the field, where it is the first of a group with no heading; left out of the
 * description where none is.
 */
is_blank_above?: boolean, 
/**
 * The line directly under the field, where its setting declares one.
 */
remark?: string, 
/**
 * The second place of a line of two fields; its source is the line's, the first field's.
 */
second?: UiSecondPlace, 
/**
 * Whether its value is loading, the turning mark drawn after it, as a plugin picked is until it has loaded; left
 * out of the description while it is not.
 */
is_loading?: boolean, };
export type UiSecondPlace = { field: UiFieldDescription | null, };
export type UiFieldTable = { columns: Array<UiListHeading>, label_cells: number, rows: Array<UiFieldTableRow>, };
export type UiFieldTableRow = { label: string, cells: Array<UiFieldDescription | null>, remark: string | null, is_idle: boolean, };
export type UiFieldControl = { "kind": "Gauge", lit_from: number, lit_to: number, zero_at: number | null, } | { "kind": "Stepped" } | { "kind": "Choice", } | { "kind": "Toggle", is_on: boolean, } | { "kind": "Typed" } | { "kind": "Prompted" } | { "kind": "OwnEditor" } | { "kind": "MultiPicker" } | { "kind": "Fixed" } | { "kind": "Level", input: number, } | { "kind": "Button", button: UiBarButton, } | { "kind": "TextArea" } & TextArea;
export const UiFieldControlKinds = { Gauge: "Gauge", Stepped: "Stepped", Choice: "Choice", Toggle: "Toggle", Typed: "Typed", Prompted: "Prompted", OwnEditor: "OwnEditor", MultiPicker: "MultiPicker", Fixed: "Fixed", Level: "Level", Button: "Button", TextArea: "TextArea", } as const;
export type TextArea = { rows: number, columns: number, };
export type UiListDescription = { headings: Array<UiListHeading>, rows: Array<UiListRow>, shown_rows: number | null, cursor: UiTargetId | null, chosen: UiTargetId | null, };
export type UiListHeading = { title: string, cells: number, is_ruled: boolean, };
export type UiListRow = { target: UiTargetId, cells: Array<string>, light: UiLightId | null, is_new_item: boolean, item_name: string | null, icon: Icon | null, group: ListGroupKind | null, mark: UiListMark | null, heading: string | null, tint?: UiRowTint, };
export type UiRowTint = "Unavailable";
export type UiListMark = { target: UiTargetId, text: string, };
export type UiArrangeDescription = { song_name: string, add_text: string, play_hint: string | null, 
/**
 * The mark a box shows while it loops by hand (LOOP-1.3).
 */
looping_mark: string, corner: UiArrangeCorner, track_groups: Array<UiTrackGroup>, scenes: Array<UiSceneRow>, add_scene: UiTargetId, add_scene_drops: UiAddSceneDrops, cursor: UiTargetId | null, song_settings: UiBarButton | null, };
export type UiArrangeCorner = { target: UiTargetId, tempo_text: string, };
export type UiTrackGroup = { tracks: Array<UiTrackHeader>, is_drums: boolean, add_track: UiTargetId, };
export type UiTrackHeader = { name: string, instrument: string, light: UiLightId, upper: UiTrackHalf, lower: UiTrackHalf, };
export type UiTrackHalf = { target: UiTargetId, icon: Icon, };
export type UiSceneRow = { header: UiSceneHeader, cells: Array<UiArrangeCell>, add_tracks: Array<UiTargetId>, };
export type UiAddSceneDrops = { cells: Array<UiTargetId>, add_tracks: Array<UiTargetId>, };
export type UiSceneHeader = { target: UiTargetId, play: UiTargetId, number: number, name: string, length_text: string, light: UiLightId, };
export type UiArrangeCell = { target: UiTargetId, clip: UiClipSummary | null, };
export type UiClipSummary = { name: string, more_patterns: string, marks: string, picture: string, passes: number, has_pass_boxes: boolean, play: UiTargetId, light: UiLightId, };
export type UiLightId = number;
export type UiLightState = "Playing" | "Looping" | "QueuedToStart" | "QueuedToStop" | "Stopped" | "Muted" | "Soloed" | "Loading";
export const UiLightStateValues = { Playing: "Playing", Looping: "Looping", QueuedToStart: "QueuedToStart", QueuedToStop: "QueuedToStop", Stopped: "Stopped", Muted: "Muted", Soloed: "Soloed", Loading: "Loading", } as const;
export type UiLightReport = { clock_text: string, lights: Array<UiLightReading>, scene_times: Array<UiSceneTime>, is_moving: boolean, play_head: number | null, overview_play_head: number | null, is_page_changed: boolean, output: UiOutputReading | null, input_levels: Array<number>, sounding: UiSoundingParts | null, };
export type UiLightReading = { light: UiLightId, state: UiLightState, play_head: number | null, };
export type UiSceneTime = { light: UiLightId, time_text: string, };
export type UiOutputReading = { levels: Array<number>, peaks: Array<number>, is_sounding: boolean, };
export type UiSoundingParts = { parts: { [key in string]: Array<PartPictureMoment> }, routes: Array<number>, };
export type PartPictureMoment = { picture: number, point: [number, number] | null, text: string | null, curve: Array<[number, number]>, row: number | null, };
export type UiTargetId = number;
export type UiUserInput = { "kind": "Key" } & UiKeyStroke | { "kind": "Pointer" } & UiPointerPress | { "kind": "Region" } & UiRegionClick | { "kind": "ButtonRegion" } & UiRegionClick | { "kind": "Drag" } & UiDragStep | { "kind": "Text" } & UiTextEntry | { "kind": "Action" } & UiChosenAction | { "kind": "SecondClick" } & UiChosenAction | { "kind": "Dropped" } & UiDroppedFile | { "kind": "Chosen" } & UiChosenPath | { "kind": "Room" } & UiGlassRoom | { "kind": "Rows" } & UiRowsScroll | { "kind": "HiddenButtons" } & UiHiddenButtons | { "kind": "Closing" };
export const UiUserInputKinds = { Key: "Key", Pointer: "Pointer", Region: "Region", ButtonRegion: "ButtonRegion", Drag: "Drag", Text: "Text", Action: "Action", SecondClick: "SecondClick", Dropped: "Dropped", Chosen: "Chosen", Room: "Room", Rows: "Rows", HiddenButtons: "HiddenButtons", Closing: "Closing", } as const;
export type UiKeyStroke = { key: string, modifiers: UiModifiers, is_held: boolean, };
export type UiModifiers = { shift: boolean, control: boolean, command: boolean, };
export type UiPointerPress = { target: UiTargetId, button: UiPointerButton, clicks: UiClickCount, cell: UiGridCell | null, };
export type UiGridCell = { line: number, column: number, dot: number, };
export type UiRegionClick = { region: KeyRegion, };
export type KeyRegion = "Modes" | "Filter" | "List" | "Page" | "TopBar" | "Foot" | "PageButtons";
export const KeyRegionValues = { Modes: "Modes", Filter: "Filter", List: "List", Page: "Page", TopBar: "TopBar", Foot: "Foot", PageButtons: "PageButtons", } as const;
export type UiPointerButton = "Main" | "Secondary";
export const UiPointerButtonValues = { Main: "Main", Secondary: "Secondary", } as const;
export type UiClickCount = "Single" | "Double";
export const UiClickCountValues = { Single: "Single", Double: "Double", } as const;
export type UiDragStep = { target: UiTargetId, phase: UiDragPhase, fraction: number, over: UiTargetId | null, modifiers: UiModifiers, cell: UiGridCell | null, };
export type UiDragPhase = "Start" | "Move" | "End" | "Cancel";
export const UiDragPhaseValues = { Start: "Start", Move: "Move", End: "End", Cancel: "Cancel", } as const;
export type UiTextEntry = { target: UiTargetId, text: string, };
export type UiChosenAction = { action: Command, };
export type UiDroppedFile = { path: string, };
export type UiChosenPath = { path: string | null, };
export type UiGlassRoom = { lines: number, columns: number, };
export type UiRowsScroll = { first: number, };
export type UiHiddenButtons = { actions: Array<Command>, };
