// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Written by `cargo test -p llamatron-ux -- --ignored write_page_types` from the description types of src/ux/src/; never edited by hand.

export type WindowDescription = { 
/**
 * A number in the page's JSON, which `ts-rs` would otherwise type as a `bigint`.
 */
revision: number, top_bar: TopBarDescription | null, sidebar: SidebarDescription | null, page: PageDescription | null, subwindow: SubwindowDescription | null, info_bar: InfoBarDescription | null, legend: KeyLegend | null, system_items_taken: Array<ActionId>, };
export type TopBarDescription = { home: ButtonDescription, is_over_arrange: boolean, set_name: string, is_set_unsaved: boolean, set_buttons: Array<BarButton>, song: SongButton, buttons: Array<BarButton>, clock_text: string, cursor: ActionId | null, };
export type SongButton = { name: string, is_unsaved: boolean, settings: BarButton | null, songs: BarButton | null, };
export type BarButton = { action: ActionId, title: string, hint: string, standing: ActionStanding, starts_group: boolean, };
export type ActionId = "About" | "Quit" | "Open" | "Save" | "ExportLiveSet" | "ExportStems" | "ExportMultitrack" | "ExportClips" | "ExportGeneralMidi" | "ExportWav" | "KeysList" | "ChooseInDialog" | "Cancel" | "Back" | "FocusArea" | "Jump" | "Undo" | "Redo" | "Cut" | "Copy" | "Paste" | "Delete" | "PreviewPattern" | "Play" | "Listen" | "Stop" | "Silence" | "InsertScene" | "InsertTrack" | "BlankPattern" | "Fracture" | "SceneView" | "SongSettings" | "KeyswitchMap" | "ResetPart" | "StepsOrPianoRoll" | "InsertStep" | "RemoveStep" | "Size" | "Munge" | "Reconfigure" | "LoadOver" | "Chord" | "Keyswitch" | "Grab" | "Split" | "SharpOrFlat" | "EntrySize" | "Adjust" | "SongWizard" | "SetSettings" | "Export" | "Songs" | "SaveSong" | "SaveSongAs" | "DeleteSong" | "Yes" | "No" | "Add" | "Group" | "Ungroup" | "Sort" | "OpenOrCloseSection" | "ChooseIcon" | "ChooseMode" | "PreviousMode" | "NextMode";
export type ActionStanding = "Applies" | "Lit" | "Greyed" | "Absent";
export type SidebarDescription = { keys_in: KeyRegion | null, modes: Array<SidebarMode>, mode_cursor: number, filter: TargetId, list: ListDescription, group: ButtonDescription | null, buttons: Array<BarButton>, };
export type SidebarMode = { target: TargetId, id: ModeId, title: string, hint: string, is_chosen: boolean, color: PageColor, };
export type ModeId = "Scales" | "Patterns" | "Grooves" | "Mixers" | "Generators" | "Draws";
export type ButtonDescription = { target: TargetId, title: string, hint: string, };
export type InfoBarDescription = { text: string, is_refusal: boolean, };
export type KeyLegend = { keys: Array<LegendAction>, lines: number, };
export type LegendAction = { keys: string, title: string, };
export type PageDescription = { "look": "Details" } & DetailsDescription | { "look": "List" } & ListDescription | { "look": "Arrange" } & ArrangeDescription;
export type SubwindowDescription = { "state": "Closed" } | { "state": "Open", title: string, close: BarButton | null, tabs: Array<TabLabel>, look: PageDescription, unseen_tabs: Array<PageDescription>, text_box: TextBox | null, buttons: Array<BarButton>, button_cursor: ActionId | null, } | { "state": "Dropdown", anchor: DropdownAnchor, list: ListDescription, leaving_closes: ActionId | null, };
export type DropdownAnchor = { "Target": TargetId } | { "TopBarButton": ActionId };
export type TextBox = { target: TargetId, text: string, };
export type DetailsDescription = { stripe: PageStripe, list: ListDescription | null, grid: CharacterGrid | null, sections: Array<PageSection>, sides: Array<TabLabel>, tabs: Array<TabLabel>, tab_box: TabBoxMeasure, groups: Array<ColumnGroupDescription>, cursor: TargetId | null, view_switch: ViewSwitch | null, buttons: Array<BarButton>, };
export type PageStripe = { color: PageColor, caption: string, };
export type CharacterGrid = { lines: Array<string>, };
export type ViewSwitch = { view: string, button: BarButton, };
export type PageSection = { target: TargetId, title: string, is_open: boolean, grid: CharacterGrid, };
export type PageColor = "Home" | "Arrange" | "Songs" | "Patterns" | "Generators" | "Scales" | "Grooves" | "Mixers" | "Instruments" | "Draws" | "SetFile" | "Wizard";
export type TabLabel = { target: TargetId, id: TabId, title: string, is_chosen: boolean, is_group_start: boolean, is_on: boolean | null, };
export type TabId = "TrackSide" | "InstrumentSide" | "TrackSettings" | "MidiCcs" | "Chords" | "Arp" | "Accompaniment" | "Musician" | "Timing" | "Phrasing" | "Hocket" | "Drift" | "Shapes" | "MoreGenerators" | "Patterns" | "Settings" | "Velocity" | "TempoRamps" | "ResetDraws" | "InstrumentSettings" | "Oscillators" | "Envelopes" | "Filter" | "Amp" | "Fx" | "Modulators" | "ModMatrix" | "Voice" | "Song" | "File" | "Mixer" | "KeyboardNavigation" | "About";
export type TabBoxMeasure = { rows: number, };
export type ColumnGroupDescription = { columns: Array<ColumnDescription>, };
export type ColumnDescription = { heading: string | null, measure: ColumnMeasure, fields: Array<FieldDescription>, fields_above_heading: number, blank_lines_above: number, envelope: EnvelopeDrawing | null, };
export type ColumnMeasure = { label_cells: number, value_cells: number, };
export type EnvelopeDrawing = { stages: Array<DrawnStage>, };
export type DrawnStage = { part: NotePart, points: Array<DrawnPoint>, };
export type DrawnPoint = { x: number, y: number, };
export type NotePart = "Held" | "Sustained" | "Released";
export type FieldDescription = { target: TargetId, label: string, value_text: string, control: FieldWidget, source_text: string | null, is_locked: boolean, };
export type FieldWidget = { "kind": "Gauge", fraction: number, is_centered: boolean, } | { "kind": "Stepped" } | { "kind": "Choice", choices: FieldChoices | null, } | { "kind": "Toggle", is_on: boolean, } | { "kind": "Typed" } | { "kind": "Prompted" } | { "kind": "OwnEditor" } | { "kind": "MultiPicker" } | { "kind": "Fixed" };
export type FieldChoices = { choices: Array<FieldChoice>, current: number, };
export type FieldChoice = { name: string, description: string | null, };
export type ListDescription = { headings: Array<ListHeading>, rows: Array<GlassRow>, shown_rows: number | null, cursor: TargetId | null, chosen: TargetId | null, };
export type ListHeading = { title: string, cells: number, };
export type GlassRow = { target: TargetId, cells: Array<ListCell>, light: LightId | null, is_new_item: boolean, };
export type ListCell = { text: string, };
export type ArrangeDescription = { title: string | null, play_hint: string | null, corner: ArrangeCorner, track_groups: Array<TrackGroup>, scenes: Array<SceneRow>, add_scene: TargetId, cursor: TargetId | null, song_settings: BarButton | null, };
export type ArrangeCorner = { target: TargetId, };
export type TrackGroup = { tracks: Array<TrackHeader>, is_drums: boolean, add_track: TargetId, };
export type TrackHeader = { target: TargetId, name: string, light: LightId, };
export type SceneRow = { header: SceneHeader, cells: Array<ArrangeCell>, };
export type SceneHeader = { target: TargetId, play: TargetId, number: number, name: string, length_text: string, light: LightId, };
export type ArrangeCell = { target: TargetId, clip: ClipSummary | null, };
export type ClipSummary = { name: string, marks: string, play: TargetId, light: LightId, };
export type LightId = number;
export type LightState = "Playing" | "QueuedToStart" | "QueuedToStop" | "Stopped" | "Muted" | "Soloed";
export type LightReport = { clock_text: string, lights: Array<LightReading>, };
export type LightReading = { light: LightId, state: LightState, };
export type TargetId = number;
export type UserInput = { "kind": "Key" } & KeyStroke | { "kind": "Pointer" } & PointerPress | { "kind": "Region" } & RegionClick | { "kind": "Drag" } & DragStep | { "kind": "Text" } & TextEntry | { "kind": "Action" } & ChosenAction | { "kind": "Dropped" } & DroppedFile | { "kind": "Chosen" } & ChosenPath | { "kind": "Closing" };
export type KeyStroke = { key: string, code: string, modifiers: Modifiers, };
export type Modifiers = { shift: boolean, control: boolean, alt: boolean, command: boolean, };
export type PointerPress = { target: TargetId, button: PointerButton, clicks: ClickCount, modifiers: Modifiers, };
export type RegionClick = { region: KeyRegion, };
export type KeyRegion = "Modes" | "Group" | "Filter" | "List" | "Page" | "TopBar";
export type PointerButton = "Main" | "Secondary";
export type ClickCount = "Single" | "Double";
export type DragStep = { target: TargetId, phase: DragPhase, fraction: number, rows: number, over: TargetId | null, modifiers: Modifiers, };
export type DragPhase = "Start" | "Move" | "End" | "Cancel";
export type TextEntry = { target: TargetId, text: string, };
export type ChosenAction = { action: ActionId, };
export type DroppedFile = { path: string, };
export type ChosenPath = { path: string | null, };
