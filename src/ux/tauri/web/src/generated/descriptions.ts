// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Written by `make -f Makefile.dev build-page-types` from the description types of src/ux/src/; never edited by hand.

export type UiWindowDescription = { 
/**
 * A number in the page's JSON, which `ts-rs` would otherwise type as a `bigint`.
 */
revision: number, top_bar: UiTopBarDescription | null, sidebar: UiSidebarDescription | null, 
/**
 * The sidebar's cursors and its foot's buttons where only they changed, the sidebar left out.
 */
sidebar_cursor: UiSidebarCursor | null, context_bar: UiContextBarDescription | null, page: UiPageDescription | null, 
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
export type UiScroll = "Up" | "Down";
export const UiScrollValues = { Up: "Up", Down: "Down", } as const;
export type UiDragDescription = { look: UiDragLook, icon: Icon | null, name: string, from: UiTargetId | null, landing: UiLanding | null, };
export type UiDragLook = "AsItsBox" | "AsAClip" | "Named" | "NamedBox" | "NameAtCorner";
export const UiDragLookValues = { AsItsBox: "AsItsBox", AsAClip: "AsAClip", Named: "Named", NamedBox: "NamedBox", NameAtCorner: "NameAtCorner", } as const;
export type UiLanding = { target: UiTargetId, kind: LandingKind, };
export type LandingKind = "Before" | "After" | "Onto";
export const LandingKindValues = { Before: "Before", After: "After", Onto: "Onto", } as const;
export type UiBootDescription = { times: UiBootTimes, shutdown: UiShutdownTimes, is_played: boolean, };
export type UiBootTimes = { dark: number, power: number, self_test: number, phosphor: number, settle: number, blink: number, digits: number, };
export type UiShutdownTimes = { flicker: number, light_out: number, };
export type UiTopBarDescription = { is_off: boolean, set_buttons: Array<UiBarButton>, set_name: string, save_button: UiBarButton | null, global_button: UiBarButton | null, file_buttons: Array<UiBarButton>, song: UiCurrentSong, list_buttons: Array<UiBarButton>, program_buttons: Array<UiBarButton>, play_buttons: Array<UiBarButton>, cursor: Command | null, glass_color: GlassColor, 
/**
 * The size of the glass's type, as a percentage of the size its tokens declare.
 */
type_size_percent: number, };
export type UiCurrentSong = { page_button: UiBarButton | null, name: string, songs_button: UiBarButton | null, tempo_text: string, tempo_button: UiBarButton | null, };
export type GlassColor = "Green" | "Blue";
export const GlassColorValues = { Green: "Green", Blue: "Blue", } as const;
export type UiBarButton = { action: Command, icon: Icon | null, face: UiButtonFace | null, title: string, hint: string, availability: Availability, starts_group: boolean, };
export type UiButtonFace = { icon: Icon, text: string, 
/**
 * The cells of the widest text the face can show, whose room its text takes whatever it shows, so that its button
 * keeps its width.
 */
widest_cells: number, };
export type Command = "About" | "Power" | "Quit" | "Open" | "ImportMidi" | "Save" | "ExportStems" | "ExportMultitrack" | "ExportGeneralMidi" | "ExportWav" | "KeysList" | "ChooseInDialog" | "Cancel" | "CloseNotice" | "NextPart" | "StepNote" | "StepOctave" | "ChooseNote" | "RenameSlot" | "Back" | "Jump" | "Home" | "Undo" | "Redo" | "Cut" | "Copy" | "Paste" | "Delete" | "PreviewWords" | "Play" | "Listen" | "Loop" | "Stop" | "Silence" | "InsertScene" | "InsertTrack" | "Fracture" | "SceneView" | "SongSettings" | "KeyswitchMap" | "MidiCcs" | "ClipSettings" | "Fades" | "ResetDraws" | "Chords" | "Arp" | "Style" | "Timing" | "OpenPlugin" | "MeasureLatency" | "NewDevice" | "SaveDevice" | "DeleteDevice" | "ResetPart" | "SwitchTab" | "Scroll" | "Octave" | "Section" | "InsertStep" | "RemoveStep" | "CellLength" | "ReadyMade" | "Manipulate" | "LoadOver" | "Chord" | "Split" | "Sharp" | "Flat" | "Glide" | "Accent" | "Ratchet" | "Adjust" | "Clear" | "EditCell" | "Rename" | "MoveRow" | "CarryRow" | "DropRow" | "GlobalSettings" | "Export" | "Songs" | "Tempo" | "NewSet" | "Yes" | "No" | "NewFolder" | "Add" | "AddGroup" | "OpenOrCloseSection" | "PatternsMode" | "OpenPattern" | "ScalesMode" | "MixersMode" | "DrawsMode" | "GroovesMode" | "PreviousMode" | "NextMode" | "RenameRow" | "RenameGroup" | "DeleteGroup" | "Toggle" | "AddClip" | "AddTrack" | "AddScene" | "Mute" | "Solo" | "RenameTrack" | "RenameScene" | "RenameClip" | "RenameSong" | "BackToArrange" | "GlassColor" | "LargerType" | "SmallerType" | "Legend" | "HearVoice" | "MidiRecording" | "AuditionNotes";
export const CommandValues = { About: "About", Power: "Power", Quit: "Quit", Open: "Open", ImportMidi: "ImportMidi", Save: "Save", ExportStems: "ExportStems", ExportMultitrack: "ExportMultitrack", ExportGeneralMidi: "ExportGeneralMidi", ExportWav: "ExportWav", KeysList: "KeysList", ChooseInDialog: "ChooseInDialog", Cancel: "Cancel", CloseNotice: "CloseNotice", NextPart: "NextPart", StepNote: "StepNote", StepOctave: "StepOctave", ChooseNote: "ChooseNote", RenameSlot: "RenameSlot", Back: "Back", Jump: "Jump", Home: "Home", Undo: "Undo", Redo: "Redo", Cut: "Cut", Copy: "Copy", Paste: "Paste", Delete: "Delete", PreviewWords: "PreviewWords", Play: "Play", Listen: "Listen", Loop: "Loop", Stop: "Stop", Silence: "Silence", InsertScene: "InsertScene", InsertTrack: "InsertTrack", Fracture: "Fracture", SceneView: "SceneView", SongSettings: "SongSettings", KeyswitchMap: "KeyswitchMap", MidiCcs: "MidiCcs", ClipSettings: "ClipSettings", Fades: "Fades", ResetDraws: "ResetDraws", Chords: "Chords", Arp: "Arp", Style: "Style", Timing: "Timing", OpenPlugin: "OpenPlugin", MeasureLatency: "MeasureLatency", NewDevice: "NewDevice", SaveDevice: "SaveDevice", DeleteDevice: "DeleteDevice", ResetPart: "ResetPart", SwitchTab: "SwitchTab", Scroll: "Scroll", Octave: "Octave", Section: "Section", InsertStep: "InsertStep", RemoveStep: "RemoveStep", CellLength: "CellLength", ReadyMade: "ReadyMade", Manipulate: "Manipulate", LoadOver: "LoadOver", Chord: "Chord", Split: "Split", Sharp: "Sharp", Flat: "Flat", Glide: "Glide", Accent: "Accent", Ratchet: "Ratchet", Adjust: "Adjust", Clear: "Clear", EditCell: "EditCell", Rename: "Rename", MoveRow: "MoveRow", CarryRow: "CarryRow", DropRow: "DropRow", GlobalSettings: "GlobalSettings", Export: "Export", Songs: "Songs", Tempo: "Tempo", NewSet: "NewSet", Yes: "Yes", No: "No", NewFolder: "NewFolder", Add: "Add", AddGroup: "AddGroup", OpenOrCloseSection: "OpenOrCloseSection", PatternsMode: "PatternsMode", OpenPattern: "OpenPattern", ScalesMode: "ScalesMode", MixersMode: "MixersMode", DrawsMode: "DrawsMode", GroovesMode: "GroovesMode", PreviousMode: "PreviousMode", NextMode: "NextMode", RenameRow: "RenameRow", RenameGroup: "RenameGroup", DeleteGroup: "DeleteGroup", Toggle: "Toggle", AddClip: "AddClip", AddTrack: "AddTrack", AddScene: "AddScene", Mute: "Mute", Solo: "Solo", RenameTrack: "RenameTrack", RenameScene: "RenameScene", RenameClip: "RenameClip", RenameSong: "RenameSong", BackToArrange: "BackToArrange", GlassColor: "GlassColor", LargerType: "LargerType", SmallerType: "SmallerType", Legend: "Legend", HearVoice: "HearVoice", MidiRecording: "MidiRecording", AuditionNotes: "AuditionNotes", } as const;
export type Icon = "ArrowLeft" | "ArrowUp" | "Burst" | "ChartLine" | "Clock" | "Cross" | "Diamond" | "Dice" | "Divide" | "Drum" | "Expand" | "Eye" | "FileExport" | "FileImport" | "Floppy" | "Folder" | "FolderOpen" | "FolderPlus" | "Gauge" | "Gear" | "Guitar" | "Hand" | "Headphones" | "HeadphonesSlashed" | "Key" | "Keyboard" | "Layers" | "Llama" | "MidiPort" | "Mountain" | "Music" | "PaintRoller" | "Paperclip" | "Paragraph" | "Play" | "PlayCircle" | "Plus" | "Power" | "Question" | "RotateLeft" | "Ruler" | "Shuffle" | "Sliders" | "SquareMinus" | "SquarePlus" | "Stairs" | "Steelpan" | "Stop" | "Table" | "TrendUp" | "Volume" | "Wrench";
export const IconValues = { ArrowLeft: "ArrowLeft", ArrowUp: "ArrowUp", Burst: "Burst", ChartLine: "ChartLine", Clock: "Clock", Cross: "Cross", Diamond: "Diamond", Dice: "Dice", Divide: "Divide", Drum: "Drum", Expand: "Expand", Eye: "Eye", FileExport: "FileExport", FileImport: "FileImport", Floppy: "Floppy", Folder: "Folder", FolderOpen: "FolderOpen", FolderPlus: "FolderPlus", Gauge: "Gauge", Gear: "Gear", Guitar: "Guitar", Hand: "Hand", Headphones: "Headphones", HeadphonesSlashed: "HeadphonesSlashed", Key: "Key", Keyboard: "Keyboard", Layers: "Layers", Llama: "Llama", MidiPort: "MidiPort", Mountain: "Mountain", Music: "Music", PaintRoller: "PaintRoller", Paperclip: "Paperclip", Paragraph: "Paragraph", Play: "Play", PlayCircle: "PlayCircle", Plus: "Plus", Power: "Power", Question: "Question", RotateLeft: "RotateLeft", Ruler: "Ruler", Shuffle: "Shuffle", Sliders: "Sliders", SquareMinus: "SquareMinus", SquarePlus: "SquarePlus", Stairs: "Stairs", Steelpan: "Steelpan", Stop: "Stop", Table: "Table", TrendUp: "TrendUp", Volume: "Volume", Wrench: "Wrench", } as const;
export type Availability = "Enabled" | "Active" | "Idle" | "Loading" | "Disabled" | "Hidden";
export const AvailabilityValues = { Enabled: "Enabled", Active: "Active", Idle: "Idle", Loading: "Loading", Disabled: "Disabled", Hidden: "Hidden", } as const;
export type UiSidebarDescription = { keys_in: KeyRegion | null, is_open: boolean, title: string, close_button: UiBarButton, artwork: Artwork, filter: UiTargetId, filter_placeholder: string, filter_longest: number, list: UiListDescription, buttons: Array<UiBarButton>, foot_cursor: Command | null, };
export type UiSidebarCursor = { keys_in: KeyRegion | null, cursor: UiTargetId | null, chosen: UiTargetId | null, buttons: Array<UiBarButton>, foot_cursor: Command | null, };
export type ListGroupKind = "Ungrouped" | { "Named": string };
export type StatusMessage = { text: string, is_refusal: boolean, };
export type UiPageDescription = { "look": "Details" } & UiDetailsDescription | { "look": "List" } & UiListDescription | { "look": "Arrange" } & UiArrangeDescription;
export const UiPageDescriptionLooks = { Details: "Details", List: "List", Arrange: "Arrange", } as const;
export type UiPageCursor = { target: UiTargetId | null, };
export type ClipPicture = { kind: ClipPictureKind, steps: number, rows: number, beat: number, boxes: Array<PictureBox>, };
export type PictureBox = [left: number, top: number, width: number, height: number];
export type ClipPictureKind = "Notes" | "Strikes";
export const ClipPictureKindValues = { Notes: "Notes", Strikes: "Strikes", } as const;
export type PartDrawing = { "kind": "Pictures", "drawn": PartPictures } | { "kind": "Figure", "drawn": PartFigure } | { "kind": "Flows", "drawn": RouteFlows } | { "kind": "Output", "drawn": OutputPicture };
export const PartDrawingKinds = { Pictures: "Pictures", Figure: "Figure", Flows: "Flows", Output: "Output", } as const;
export type PartPictures = { has_panel_picture: boolean, made: Array<PartPicture>, };
export type PartFigure = { portrait: Artwork, blocks: Array<Array<FigureShade>>, };
export type FigureShade = "Clear" | "Light" | "Middle" | "Dark";
export const FigureShadeValues = { Clear: "Clear", Light: "Light", Middle: "Middle", Dark: "Dark", } as const;
export type RouteFlows = { sources: Array<FlowEnd>, destinations: Array<FlowEnd>, flows: Array<RouteFlow>, is_named: boolean, };
export type FlowEnd = { name: string, middle: number, };
export type RouteFlow = { slot: number, via: string | null, from: number, to: number, thickness: number, };
export type OutputPicture = { marks: Array<PartPictureMark>, between_speakers?: SpeakersPicture, };
export type SpeakersPicture = { pan: number, left: string, right: string, };
export type PartPicture = { heading: string, kind: PartPictureKind, is_on_tile: boolean, is_in_panel: boolean, base: number | null, levels: Array<number>, marks: Array<PartPictureMark>, curves: Array<PartCurve>, points: Array<PartPicturePoint>, caption: string | null, time_share: number, };
export type PartPictureKind = "Curves" | "Surface" | "Bands" | "Echoes" | "Outline";
export const PartPictureKindValues = { Curves: "Curves", Surface: "Surface", Bands: "Bands", Echoes: "Echoes", Outline: "Outline", } as const;
export type PartPicturePoint = { across: number, down: number, text: string, };
export type PartPictureMark = { across: number, text: string, };
export type RampPicture = { levels: Array<RampPictureLevel>, bars: Array<PartPictureMark>, beats: Array<number>, line: Array<[number, number]>, squares: Array<RampPictureSquare>, texts: Array<RampPictureText>, };
export type RampPictureLevel = { down: number, text: string, is_full: boolean, };
export type RampPictureSquare = { across: number, down: number, };
export type RampPictureText = { across: number, down: number, text: string, is_leftward: boolean, };
export type PartCurve = { role: PartCurveRole, shape: PartCurveShape, points: Array<[number, number]>, };
export type PartCurveRole = "Own" | "Compared" | "Passed";
export const PartCurveRoleValues = { Own: "Own", Compared: "Compared", Passed: "Passed", } as const;
export type PartCurveShape = "Line" | "FilledToFoot" | "FilledToBase" | "Bars" | "Marks";
export const PartCurveShapeValues = { Line: "Line", FilledToFoot: "FilledToFoot", FilledToBase: "FilledToBase", Bars: "Bars", Marks: "Marks", } as const;
export type UiSubwindowDescription = { "state": "Closed" } | { "state": "Open", title: string, style: UiSubwindowStyle, is_alone: boolean, close: Command | null, close_button: UiBarButton | null, tabs: UiTabRow, look: UiPageDescription, unseen_tabs: Array<UiPageDescription>, text_box: UiTextBox | null, buttons: Array<UiBarButton>, button_cursor: Command | null, search: UiSearchLine | null, dropdown?: UiSubwindowDescription, files?: UiFilesPart, patterns?: UiPatternsPart, question?: UiSubwindowDescription, } | { "state": "Dropdown", anchor: UiDropdownAnchor, list: UiListDescription, search: UiSearchLine | null, title?: string, foot?: UiDropdownFoot, };
export const UiSubwindowDescriptionStates = { Closed: "Closed", Open: "Open", Dropdown: "Dropdown", } as const;
export type UiSubwindowStyle = "Plain" | "Wide" | "Settings" | "Folder" | "Question";
export const UiSubwindowStyleValues = { Plain: "Plain", Wide: "Wide", Settings: "Settings", Folder: "Folder", Question: "Question", } as const;
export type UiFilesPart = { icon: Icon | null, folder: UiShownFolder | null, line: UiFileLine | null, };
export type UiShownFolder = { path: string, empty: string | null, foot: string, name_label: string, has_name_keys: boolean, };
export type UiFileLine = { before: string, name: string, after: string, };
export type UiPatternsPart = { 
/**
 * The buttons that choose what sorts the rows of the list.
 */
views: Array<UiBoxButton>, add_group: UiTitledButton | null, search_placeholder: string, has_search_keys: boolean, 
/**
 * How many patterns the row chosen shows, beside the search box.
 */
count: string, 
/**
 * The tile that chooses no pattern, before the others.
 */
no_pattern: UiTitledButton | null, tiles: Array<UiPatternTile>, new_pattern: UiTitledButton | null, play_hint: string, 
/**
 * Where the pattern under the cursor is used; empty with the cursor on any other place.
 */
uses: string, 
/**
 * What the cursor is on, but for a row of the list and the search box.
 */
cursor: UiTargetId | null, };
export type UiPatternTile = { target: UiTargetId, play: UiTargetId, rename: UiTargetId, name: string, icon: Icon, 
/**
 * Its light while the pattern is listened to; none while it is not.
 */
light: UiLightId | null, };
export type UiDropdownAnchor = { "kind": "Target", target: UiTargetId, } | { "kind": "DrawingCursor", target: UiTargetId, };
export const UiDropdownAnchorKinds = { Target: "Target", DrawingCursor: "DrawingCursor", } as const;
export type UiDropdownFoot = { text: string, widest_cells: number, };
export type UiTextBox = { target: UiTargetId, text: string, area: TextArea | null, longest: number, is_on_last_line: boolean, };
export type UiSearchLine = { text: string, placeholder: string, hidden_rows: number, };
export type UiDetailsDescription = { opening: UiDrawing | null, grid: UiDrawing | null, box_buttons: Array<UiBoxButton>, 
/**
 * A line of fields at the top of the page, a column each.
 */
header: Array<UiColumnDescription>, above_tabs: Array<UiColumnDescription>, tabs: UiTabRow, tab_row_buttons: Array<UiPlacedButton>, pattern_row?: UiPatternRow, panel: UiPartPanel | null, tab_box: UiTabBoxMeasure, groups: Array<UiColumnGroupDescription>, 
/**
 * The buttons at the foot of the chosen tab's settings, where it has any.
 */
tab_buttons: Array<UiPlacedButton>, cursor: UiTargetId | null, buttons: Array<UiBarButton>, button_cursor: Command | null, remarks: Array<string>, table: UiFieldTable | null, artwork: PageArtwork | null, };
export type PageArtwork = { picture: Artwork, label: string, };
export type Artwork = "SquareOfRectangles" | "Record" | "Cabinet" | "Spade" | "Fishbowl" | "SlipperyRoad" | "Rectangles" | "Paperclip" | "SpeakerWaves" | "Mountains" | "School" | "RecordPlayer" | "Cards" | "TalkingComputer" | "RobotWithAntenna" | "WindUpRobot";
export const ArtworkValues = { SquareOfRectangles: "SquareOfRectangles", Record: "Record", Cabinet: "Cabinet", Spade: "Spade", Fishbowl: "Fishbowl", SlipperyRoad: "SlipperyRoad", Rectangles: "Rectangles", Paperclip: "Paperclip", SpeakerWaves: "SpeakerWaves", Mountains: "Mountains", School: "School", RecordPlayer: "RecordPlayer", Cards: "Cards", TalkingComputer: "TalkingComputer", RobotWithAntenna: "RobotWithAntenna", WindUpRobot: "WindUpRobot", } as const;
export type UiContextBarDescription = { visit: VisitId, llama: UiBarButton | null, llama_word: string, is_on_arrange: boolean, places: Array<UiContextCell>, midi_buttons: Array<UiBarButton>, squares: Array<UiBarButton>, cursor: number | null, };
export type UiContextCell = { target: UiTargetId, icon: Icon, kind: string, name: string, is_shown: boolean, };
export type VisitId = number;
export type UiDrawing = { target: UiTargetId | null, caption?: string, height: UiDrawingHeight, drawing: Drawing, };
export type Drawing = { lines: Array<string>, line_kind: LineKind, runs: Array<RoleRun>, centered: Array<CellSpan>, primitives: Array<Primitive>, play_head: PlayHeadSpan | null, overview_play_head: PlayHeadSpan | null, rows_map: RowsMap | null, };
export type LineKind = "Text" | "NoteRow" | "EditedRow";
export const LineKindValues = { Text: "Text", NoteRow: "NoteRow", EditedRow: "EditedRow", } as const;
export type UiDrawingHeight = "Room" | "OwnLines";
export const UiDrawingHeightValues = { Room: "Room", OwnLines: "OwnLines", } as const;
export type RoleRun = { line: number, column: number, width: number, role: Role, };
export type CellSpan = { line: number, column: number, width: number, };
export type Role = "Plain" | "Label" | "Chosen" | "Value" | "Heading" | "Remark" | "Key" | "Edge" | "DimEdge" | "ChosenEdge" | "ValueError" | "Cursor" | "CursorGap" | "CursorLabel" | "PianoKey" | "ChosenPianoKey" | "RootName" | "Sounding" | "Stock" | "GridFrame" | "GridLine" | "Blocked" | "Note" | "ChordNote" | "HollowNote" | "OnNote" | "DragHandle" | "StepLine" | "BeatLine" | "GroupLine" | "BarLine" | "OctaveBoundary" | "PitchLine" | "OutsideRow" | "ChordCell" | "ChordName" | "BeatNumber" | "OverSteps" | "NoteBehind" | "PartOnScreen" | "OffScreen" | "MapLine" | "Gauge" | "Glide" | "CornerMark" | "TrackNote" | "TrackName" | "ManyTracks" | "BlackKeyRow";
export const RoleValues = { Plain: "Plain", Label: "Label", Chosen: "Chosen", Value: "Value", Heading: "Heading", Remark: "Remark", Key: "Key", Edge: "Edge", DimEdge: "DimEdge", ChosenEdge: "ChosenEdge", ValueError: "ValueError", Cursor: "Cursor", CursorGap: "CursorGap", CursorLabel: "CursorLabel", PianoKey: "PianoKey", ChosenPianoKey: "ChosenPianoKey", RootName: "RootName", Sounding: "Sounding", Stock: "Stock", GridFrame: "GridFrame", GridLine: "GridLine", Blocked: "Blocked", Note: "Note", ChordNote: "ChordNote", HollowNote: "HollowNote", OnNote: "OnNote", DragHandle: "DragHandle", StepLine: "StepLine", BeatLine: "BeatLine", GroupLine: "GroupLine", BarLine: "BarLine", OctaveBoundary: "OctaveBoundary", PitchLine: "PitchLine", OutsideRow: "OutsideRow", ChordCell: "ChordCell", ChordName: "ChordName", BeatNumber: "BeatNumber", OverSteps: "OverSteps", NoteBehind: "NoteBehind", PartOnScreen: "PartOnScreen", OffScreen: "OffScreen", MapLine: "MapLine", Gauge: "Gauge", Glide: "Glide", CornerMark: "CornerMark", TrackNote: "TrackNote", TrackName: "TrackName", ManyTracks: "ManyTracks", BlackKeyRow: "BlackKeyRow", } as const;
export type Primitive = { "kind": "Line", from: Dot, to: Dot, role: Role, } | { "kind": "Box", area: DotArea, role: Role, } | { "kind": "Path", points: Array<Dot>, role: Role, } | { "kind": "Handle", area: DotArea, } | { "kind": "Notes", area: DotArea, boxes: Array<PictureBox>, role: Role, } | { "kind": "Bar", area: DotArea, look: BarLook, role: Role, } | { "kind": "Curve", from: Dot, controls: [Dot, Dot], to: Dot, role: Role, } | { "kind": "Corner", area: DotArea, sign: CornerSign, } | { "kind": "TrackNotes", area: DotArea, boxes: Array<PictureBox>, color: TrackColor, } | { "kind": "ManyTracks", area: DotArea, boxes: Array<PictureBox>, } | { "kind": "Name", at: Dot, side: NameSide, text: string, role: Role, color: TrackColor | null, };
export const PrimitiveKinds = { Line: "Line", Box: "Box", Path: "Path", Handle: "Handle", Notes: "Notes", Bar: "Bar", Curve: "Curve", Corner: "Corner", TrackNotes: "TrackNotes", ManyTracks: "ManyTracks", Name: "Name", } as const;
export type BarLook = { darkness: number, is_dotted: boolean, cuts: BarCuts, };
export type BarCuts = { count: number, width: number, is_dashed: boolean, };
export type TrackColor = { sound: TrackSound, number: number, };
export type TrackSound = "Melodic" | "Drum";
export const TrackSoundValues = { Melodic: "Melodic", Drum: "Drum", } as const;
export type NameSide = "Left" | "Right";
export const NameSideValues = { Left: "Left", Right: "Right", } as const;
export type CornerSign = "Accent" | "Keyswitch" | "Draw";
export const CornerSignValues = { Accent: "Accent", Keyswitch: "Keyswitch", Draw: "Draw", } as const;
export type Dot = { x: number, y: number, };
export type DotArea = { left: number, top: number, width: number, height: number, };
export type PlayHeadSpan = { first_step: number, last_step: number, left: number, width: number, top: number, bottom: number, };
export type RowsMap = { first: number, shown: number, count: number, top: number, bottom: number, left: number, width: number, shapes: Array<Primitive>, names: Array<RowName>, };
export type RowName = { row: number, name: string, };
export type UiLegendKey = { command: Command, keys: string, title: string, };
export type UiLegendDescription = { is_shown: boolean, keys: Array<UiLegendKey>, rooms: Array<Array<UiLegendKey>>, };
export type UiBoxButton = { target: UiTargetId, icon: Icon | null, label: string, is_open: boolean, has_settings: boolean, };
export type UiTabRow = { labels: Array<UiTabLabel>, };
export type UiTabLabel = { target: UiTargetId, icon: Icon | null, title: string, is_chosen: boolean, tile?: TabTile, type_field?: UiFieldDescription, settings?: UiTileSettings, };
export type UiTileSettings = { columns: Array<UiColumnDescription>, buttons: Array<UiPlacedButton>, };
export type UiPlacedButton = { target: UiTargetId, button: UiBarButton, };
export type UiPatternRow = { label: string, patterns: Array<UiPlacedPattern>, adding: UiTitledButton, };
export type UiPlacedPattern = { target: UiTargetId, name: string, is_chosen: boolean, count: UiFieldDescription, };
export type UiTitledButton = { target: UiTargetId, title: string, };
export type TabTile = { place: TilePlace, title: string, detail: string, panel_detail: string | null, tabs_across: number, label: string | null, label_detail: string | null, part: string | null, name: string | null, level_percent: number, is_unused: boolean, is_empty: boolean, is_count: boolean, short_title: string, has_settings: boolean, };
export type TilePlace = { row: number, column: number, rows: number, columns: number, };
export type UiTabBoxMeasure = { rows: number, has_remarks: boolean, };
export type UiColumnGroupDescription = { columns: Array<UiColumnDescription>, style: UiGroupStyle, };
export type UiGroupStyle = "Columns" | "Halves" | "Whole" | "Header";
export const UiGroupStyleValues = { Columns: "Columns", Halves: "Halves", Whole: "Whole", Header: "Header", } as const;
export type UiColumnDescription = { heading: string | null, switch?: UiFieldDescription, measure: UiColumnMeasure, fields: Array<UiFieldDescription>, blank_lines: number, graph?: RampPicture, frame: UiColumnFrame, };
export type UiColumnFrame = "Unboxed" | "Boxed";
export const UiColumnFrameValues = { Unboxed: "Unboxed", Boxed: "Boxed", } as const;
export type UiPartPanel = { title: string, detail: string, tabs?: UiTabRow, groups: Array<UiPanelGroup>, height: PanelHeight, };
export type UiPanelGroup = { name: string, target: UiTargetId, first: UiTargetId, };
export type PanelHeight = "Room" | "Settings";
export const PanelHeightValues = { Room: "Room", Settings: "Settings", } as const;
export type UiColumnMeasure = { label_cells: number, value_cells: number, 
/**
 * The least room for its values where another box is beside it: none for where a value comes from, which is then
 * cut, nor for marks that none of its values can have.
 */
least_value_cells: number, 
/**
 * The room that the texts beside its gauges take.
 */
gauge_text: UiGaugeTextCells, };
export type UiGaugeTextCells = { number: number, unit: number, };
export type UiFieldDescription = { target: UiTargetId, label: string, value_text: string, control: UiFieldControl, source_text: string | null, is_locked: boolean, 
/**
 * Whether the settings beside the field leave it without effect. It is then gray, and no cursor goes to it.
 */
has_no_effect: boolean, 
/**
 * The heading over the field, with a blank line above it, where the field is the first of a group of its column's.
 */
heading_above?: string, };
export type UiFieldTable = { columns: Array<UiListHeading>, label_cells: number, gauge_text: UiGaugeTextCells, rows: Array<UiFieldTableRow>, };
export type UiFieldTableRow = { label: string, cells: Array<UiFieldDescription | null>, remark: string | null, is_idle: boolean, };
export type UiFieldControl = { "kind": "Gauge", lit_from: number, lit_to: number, zero_at: number | null, number: string, unit: string, } | { "kind": "Stepped" } | { "kind": "Choice", } | { "kind": "Toggle", is_on: boolean, } | { "kind": "Typed" } | { "kind": "Prompted" } | { "kind": "OwnEditor" } | { "kind": "Steps", steps: UiDrawing, } | { "kind": "MultiPicker" } | { "kind": "Fixed" } | { "kind": "Level", input: number, } | { "kind": "Button", button: UiBarButton, } | { "kind": "TextArea" } & TextArea | { "kind": "PromptButton", icon: Icon | null, availability: Availability, };
export const UiFieldControlKinds = { Gauge: "Gauge", Stepped: "Stepped", Choice: "Choice", Toggle: "Toggle", Typed: "Typed", Prompted: "Prompted", OwnEditor: "OwnEditor", Steps: "Steps", MultiPicker: "MultiPicker", Fixed: "Fixed", Level: "Level", Button: "Button", TextArea: "TextArea", PromptButton: "PromptButton", } as const;
export type TextArea = { rows: number, columns: number, };
export type UiListDescription = { headings: Array<UiListHeading>, rows: Array<UiListRow>, cursor: UiTargetId | null, chosen: UiTargetId | null, };
export type UiListHeading = { title: string, cells: number, is_ruled: boolean, is_number: boolean, };
export type UiListRow = { target: UiTargetId, cells: Array<string>, light: UiLightId | null, item_name: string | null, icon: Icon | null, group: ListGroupKind | null, mark: UiListMark | null, heading: string | null, tint?: UiRowTint, button?: UiRowButton, };
export type UiRowTint = "Unavailable";
export type UiRowButton = { target: UiTargetId, title: string, hint: string, is_enabled: boolean, };
export type UiListMark = { target: UiTargetId, text: string, };
export type UiArrangeDescription = { song_name: string, add_text: string, play_hint: string | null, 
/**
 * The mark a box shows while it loops by hand (LOOP-1.3).
 */
looping_mark: string, corner: UiArrangeCorner, track_groups: Array<UiTrackGroup>, scenes: Array<UiSceneRow>, add_scene: UiTargetId, add_scene_drops: UiAddSceneDrops, cursor: UiTargetId | null, song_settings: UiBarButton | null, };
export type UiArrangeCorner = { target: UiTargetId, play: UiTargetId, tempo_text: string, light: UiLightId, };
export type UiTrackGroup = { tracks: Array<UiTrackHeader>, is_drums: boolean, add_track: UiTargetId, };
export type UiTrackHeader = { target: UiTargetId, name: string, instrument: string, icon: Icon, light: UiLightId, };
export type UiSceneRow = { header: UiSceneHeader, cells: Array<UiArrangeCell>, add_tracks: Array<UiTargetId>, };
export type UiAddSceneDrops = { cells: Array<UiTargetId>, add_tracks: Array<UiTargetId>, };
export type UiSceneHeader = { target: UiTargetId, play: UiTargetId, number: number, name: string, length_text: string, light: UiLightId, };
export type UiArrangeCell = { target: UiTargetId, clip: UiClipSummary | null, };
export type UiClipSummary = { name: string, more_patterns: string, marks: string, picture: string, passes: number, has_pass_boxes: boolean, play: UiTargetId, light: UiLightId, };
export type UiLightId = number;
export type UiLightState = "Playing" | "Looping" | "QueuedToStart" | "QueuedToStop" | "Stopped" | "Muted" | "Soloed" | "Loading";
export const UiLightStateValues = { Playing: "Playing", Looping: "Looping", QueuedToStart: "QueuedToStart", QueuedToStop: "QueuedToStop", Stopped: "Stopped", Muted: "Muted", Soloed: "Soloed", Loading: "Loading", } as const;
export type UiLightReport = { clock: UiClock, lights: Array<UiLightReading>, scene_times: Array<UiSceneTime>, is_moving: boolean, play_head: number | null, overview_play_head: number | null, is_page_changed: boolean, output: UiOutputReading | null, input_levels: Array<number>, sounding: UiSoundingParts | null, };
export type UiClock = { time_text: string, what_text: string, hint: string, };
export type UiLightReading = { light: UiLightId, state: UiLightState, play_head: number | null, };
export type UiSceneTime = { light: UiLightId, time_text: string, };
export type UiOutputReading = { levels: Array<number>, peaks: Array<number>, is_sounding: boolean, };
export type UiSoundingParts = { parts: { [key in string]: Array<PartPictureMoment> }, routes: Array<number>, };
export type PartPictureMoment = { picture: number, point: [number, number] | null, text: string | null, curve: Array<[number, number]>, row: number | null, };
export type UiTargetId = number;
export type UiUserInput = { "kind": "Key" } & UiKeyStroke | { "kind": "Pointer" } & UiPointerPress | { "kind": "Outside" } & UiOutsidePress | { "kind": "Region" } & UiRegionClick | { "kind": "ButtonRegion" } & UiRegionClick | { "kind": "Drag" } & UiDragStep | { "kind": "Text" } & UiTextEntry | { "kind": "Action" } & UiChosenAction | { "kind": "SecondClick" } & UiChosenAction | { "kind": "Legend" } & UiLegendClick | { "kind": "Dropped" } & UiDroppedFile | { "kind": "Room" } & UiGlassRoom | { "kind": "TopBarRoom" } & UiTopBarRoom | { "kind": "TilesRoom" } & UiTilesRoom | { "kind": "Rows" } & UiRowsScroll | { "kind": "Closing" };
export const UiUserInputKinds = { Key: "Key", Pointer: "Pointer", Outside: "Outside", Region: "Region", ButtonRegion: "ButtonRegion", Drag: "Drag", Text: "Text", Action: "Action", SecondClick: "SecondClick", Legend: "Legend", Dropped: "Dropped", Room: "Room", TopBarRoom: "TopBarRoom", TilesRoom: "TilesRoom", Rows: "Rows", Closing: "Closing", } as const;
export type UiKeyStroke = { key: string, modifiers: UiModifiers, is_held: boolean, };
export type UiModifiers = { shift: boolean, control: boolean, command: boolean, };
export type UiPointerPress = { target: UiTargetId, button: UiPointerButton, clicks: UiClickCount, cell: UiGridCell | null, };
export type UiGridCell = { line: number, column: number, dot: number, };
export type UiLegendClick = { action: Command, clicks: UiClickCount, };
export type UiOutsidePress = { button_action: Command | null, };
export type UiRegionClick = { region: KeyRegion, };
export type KeyRegion = "Filter" | "List" | "Page" | "TopBar" | "ContextBar" | "Foot" | "PageButtons";
export const KeyRegionValues = { Filter: "Filter", List: "List", Page: "Page", TopBar: "TopBar", ContextBar: "ContextBar", Foot: "Foot", PageButtons: "PageButtons", } as const;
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
export type UiGlassRoom = { note_rows: number, text_lines: number, columns: number, field_columns: number, };
export type UiTopBarRoom = { has_program_buttons: boolean, };
export type UiTilesRoom = { columns: number, };
export type UiRowsScroll = { first: number, };
