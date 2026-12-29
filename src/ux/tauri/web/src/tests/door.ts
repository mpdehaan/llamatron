// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The test door's half in the page: runs each step it is sent, the steps' names and what each carries declared once.
import { onDoorStep } from '../bridge';
import type { UiDragLook } from '../generated/descriptions';
import { bootReport, letBootEnd, stopBootAt } from '../shell/Boot';
import { boxesChanged, boxesShown, holdPlace } from './arrangeInUse';
import { keyWork } from './keyWork';
import {
  SCROLLED_PLACES,
  type UiScrolledPlace,
  back,
  button,
  click,
  clickBlank,
  clickPlace,
  clickRowCell,
  clickShade,
  clickTabCorner,
  clickToggle,
  doubleClick,
  drag,
  dragDrawing,
  dragOver,
  dragPlaces,
  dropFile,
  filterBox,
  letGo,
  open,
  pointOver,
  pointerLeaves,
  pressAll,
  pressInSidebar,
  pressUntilStopped,
  scrollGrid,
  scrollMark,
  systemItem,
  typeBox,
  typeFilter,
} from './inputs';
import { fieldBoxes } from './layoutRules';
import {
  cursor,
  field,
  focused,
  gaps,
  glassType,
  names,
  parts,
  contextBar,
  status,
  pluses,
  sectionHeadings,
  settled,
  sidebar,
  stop,
  subwindow,
  topBarShown,
} from './reading';
import { dragBar, patternDescribedAgain, patternShown, turnWheel } from './patternInUse';
import { clickDrawing, drawing, places } from './places';
import { useSettings } from './settingsInUse';
import { press } from './timing';
import { arrows, columns, dropdowns, reach, tabEnds } from './walks';

/** Every step's name, as the test sends it. */
const STEP = {
  Ready: 'Ready',
  Stop: 'Stop',
  Press: 'Press',
  Keys: 'Keys',
  KeyUntilStopped: 'KeyUntilStopped',
  Click: 'Click',
  ClickRow: 'ClickRow',
  ClickPlace: 'ClickPlace',
  Drag: 'Drag',
  DragOver: 'DragOver',
  DragRowOver: 'DragRowOver',
  DragPlaces: 'DragPlaces',
  LetGo: 'LetGo',
  DragDrawing: 'DragDrawing',
  ClickDrawing: 'ClickDrawing',
  Drawing: 'Drawing',
  Places: 'Places',
  ClickRowCell: 'ClickRowCell',
  Boxes: 'Boxes',
  Cursor: 'Cursor',
  ScrollGrid: 'ScrollGrid',
  ScrollMark: 'ScrollMark',
  Names: 'Names',
  Pluses: 'Pluses',
  Gaps: 'Gaps',
  Sections: 'Sections',
  TopBar: 'TopBar',
  Button: 'Button',
  PressInSidebar: 'PressInSidebar',
  TypeFilter: 'TypeFilter',
  Subwindow: 'Subwindow',
  ClickShade: 'ClickShade',
  PointerLeaves: 'PointerLeaves',
  Dropdowns: 'Dropdowns',
  UseSettings: 'UseSettings',
  Arrows: 'Arrows',
  TabEnds: 'TabEnds',
  FilterBox: 'FilterBox',
  SystemItem: 'SystemItem',
  Back: 'Back',
  Columns: 'Columns',
  Open: 'Open',
  Sidebar: 'Sidebar',
  ClickBlank: 'ClickBlank',
  Reach: 'Reach',
  Boot: 'Boot',
  BootAt: 'BootAt',
  BootEnd: 'BootEnd',
  TypeBox: 'TypeBox',
  Field: 'Field',
  DoubleClick: 'DoubleClick',
  ClickToggle: 'ClickToggle',
  GlassType: 'GlassType',
  Parts: 'Parts',
  Status: 'Status',
  ContextBar: 'ContextBar',
  DropFile: 'DropFile',
  PointOver: 'PointOver',
  BoxesShown: 'BoxesShown',
  BoxesChanged: 'BoxesChanged',
  HoldPlace: 'HoldPlace',
  ClickTabCorner: 'ClickTabCorner',
  PatternShown: 'PatternShown',
  DescribedAgain: 'DescribedAgain',
  TurnWheel: 'TurnWheel',
  DragBar: 'DragBar',
  KeyWork: 'KeyWork',
} as const;

type DoorStep =
  | { step: typeof STEP.Ready }
  | { step: typeof STEP.Stop }
  | { step: typeof STEP.Press; keys: string[]; count: number }
  | { step: typeof STEP.Keys; keys: string[] }
  | { step: typeof STEP.KeyUntilStopped; key: string }
  | { step: typeof STEP.Click; text: string }
  | { step: typeof STEP.ClickRow; text: string }
  | { step: typeof STEP.ClickPlace; target: number; count: number }
  | { step: typeof STEP.Drag; label: string; to: number; moves: number }
  | { step: typeof STEP.DragOver; from: string; onto: string }
  | { step: typeof STEP.DragRowOver; from: string; onto: string }
  | { step: typeof STEP.DragPlaces; from: number; onto: number; landing: number; look: UiDragLook }
  | { step: typeof STEP.LetGo }
  | { step: typeof STEP.DragDrawing; from: [number, number]; to: [number, number] }
  | { step: typeof STEP.ClickDrawing; at: [number, number]; is_second: boolean }
  | { step: typeof STEP.Drawing }
  | { step: typeof STEP.Places }
  | { step: typeof STEP.PointOver; at: [number, number] }
  | { step: typeof STEP.ClickRowCell; label: string }
  | { step: typeof STEP.Boxes }
  | { step: typeof STEP.Cursor }
  | { step: typeof STEP.ScrollGrid }
  | { step: typeof STEP.ScrollMark; place: UiScrolledPlace; across: boolean }
  | { step: typeof STEP.Names }
  | { step: typeof STEP.Pluses }
  | { step: typeof STEP.Gaps }
  | { step: typeof STEP.Sections }
  | { step: typeof STEP.TopBar }
  | { step: typeof STEP.Button; hint: string }
  | { step: typeof STEP.PressInSidebar; text: string }
  | { step: typeof STEP.TypeFilter; text: string }
  | { step: typeof STEP.Subwindow }
  | { step: typeof STEP.ClickShade }
  | { step: typeof STEP.PointerLeaves }
  | { step: typeof STEP.Dropdowns }
  | { step: typeof STEP.UseSettings }
  | { step: typeof STEP.Arrows }
  | { step: typeof STEP.TabEnds; chevrons: number }
  | { step: typeof STEP.FilterBox }
  | { step: typeof STEP.SystemItem; event: string; in_box: boolean }
  | { step: typeof STEP.Back }
  | { step: typeof STEP.Columns; chevrons: number }
  | { step: typeof STEP.Open; text: string }
  | { step: typeof STEP.Sidebar }
  | { step: typeof STEP.ClickBlank; in_sidebar: boolean }
  | { step: typeof STEP.Reach }
  | { step: typeof STEP.Boot }
  | { step: typeof STEP.BootAt; time: number }
  | { step: typeof STEP.BootEnd }
  | { step: typeof STEP.TypeBox; text: string }
  | { step: typeof STEP.Field; label: string }
  | { step: typeof STEP.DoubleClick; text: string }
  | { step: typeof STEP.ClickToggle; label: string }
  | { step: typeof STEP.GlassType }
  | { step: typeof STEP.Parts }
  | { step: typeof STEP.Status }
  | { step: typeof STEP.ContextBar }
  | { step: typeof STEP.DropFile; path: string }
  | { step: typeof STEP.BoxesShown }
  | { step: typeof STEP.BoxesChanged; keys: string[]; frames: number }
  | { step: typeof STEP.HoldPlace; target: number }
  | { step: typeof STEP.ClickTabCorner; text: string }
  | { step: typeof STEP.PatternShown }
  | { step: typeof STEP.DescribedAgain }
  | { step: typeof STEP.TurnWheel; lines: number; turns: number }
  | { step: typeof STEP.DragBar; from: number; to: number }
  | { step: typeof STEP.KeyWork; key: string };

/** The steps that read the boot as it plays, never waiting for it, as the slides are waited for. */
const BOOT_STEPS: string[] = [STEP.Boot, STEP.BootAt, STEP.BootEnd, STEP.Press, STEP.Keys];

/** The steps a key or a click takes, whose answer also says what holds the web engine's focus after them, as the tour
 * checks after each. */
const FOCUS_STEPS: string[] = [STEP.Keys, STEP.Click, STEP.ClickRow, STEP.ClickPlace, STEP.PressInSidebar];

/** A step of the door run once the page has settled (but for a boot's steps), its answer written as the door's text,
 * a key's or a click's with what then holds the web engine's focus. */
async function run(text: string): Promise<string> {
  const step = JSON.parse(text) as DoorStep;
  if (!BOOT_STEPS.includes(step.step)) {
    await settled();
  }
  if (step.step === STEP.Ready) {
    return 'ready';
  }
  const answered = await answer(step);
  return JSON.stringify(FOCUS_STEPS.includes(step.step) ? { ...(answered as object), focused: focused() } : answered);
}

/** The steps that act with the pointer, as a person's mouse does. */
const POINTER_STEPS = [
  STEP.Click,
  STEP.ClickRow,
  STEP.ClickPlace,
  STEP.PressInSidebar,
  STEP.Drag,
  STEP.DragOver,
  STEP.DragRowOver,
  STEP.DragPlaces,
  STEP.LetGo,
  STEP.DragDrawing,
  STEP.ClickDrawing,
  STEP.Places,
  STEP.ClickRowCell,
  STEP.DoubleClick,
  STEP.ClickToggle,
  STEP.ClickShade,
  STEP.PointerLeaves,
  STEP.ClickBlank,
  STEP.PointOver,
  STEP.HoldPlace,
  STEP.ClickTabCorner,
  STEP.TurnWheel,
  STEP.DragBar,
] as const;

type PointerStep = Extract<DoorStep, { step: (typeof POINTER_STEPS)[number] }>;

type AnsweredStep = Exclude<DoorStep, { step: typeof STEP.Ready }>;

function isPointerStep(step: AnsweredStep): step is PointerStep {
  return (POINTER_STEPS as readonly string[]).includes(step.step);
}

/** What a step that acts with the pointer answers. */
async function answerPointer(step: PointerStep): Promise<unknown> {
  switch (step.step) {
    case STEP.Click:
      return click(step.text);
    case STEP.ClickRow:
      return click(step.text, 'sidebar');
    case STEP.ClickPlace:
      return clickPlace(step.target, step.count);
    case STEP.PressInSidebar:
      return pressInSidebar(step.text);
    case STEP.Drag:
      return drag(step.label, step.to, step.moves);
    case STEP.DragOver:
      return dragOver(step.from, step.onto);
    case STEP.DragRowOver:
      return dragOver(step.from, step.onto, 'sidebar');
    case STEP.DragPlaces:
      return dragPlaces(step.from, step.onto, step);
    case STEP.LetGo:
      return letGo();
    case STEP.DragDrawing:
      return dragDrawing(step.from, step.to);
    case STEP.ClickDrawing:
      return clickDrawing(step.at, step.is_second);
    case STEP.Places:
      return places();
    case STEP.ClickRowCell:
      return clickRowCell(step.label);
    case STEP.DoubleClick:
      return doubleClick(step.text);
    case STEP.ClickToggle:
      return clickToggle(step.label);
    case STEP.ClickShade:
      return clickShade();
    case STEP.PointerLeaves:
      return pointerLeaves();
    case STEP.ClickBlank:
      return clickBlank(step.in_sidebar);
    case STEP.PointOver:
      return pointOver(step.at);
    case STEP.HoldPlace:
      return holdPlace(step.target);
    case STEP.ClickTabCorner:
      return clickTabCorner(step.text);
    case STEP.TurnWheel:
      return turnWheel(step.lines, step.turns);
    case STEP.DragBar:
      return dragBar(step.from, step.to);
  }
}

/** What a step of the door answers. */
async function answer(step: AnsweredStep): Promise<unknown> {
  if (isPointerStep(step)) {
    return answerPointer(step);
  }
  switch (step.step) {
    case STEP.Stop:
      return stop();
    case STEP.Press:
      return press(step.keys, step.count);
    case STEP.Keys:
      return pressAll(step.keys);
    case STEP.KeyUntilStopped:
      return pressUntilStopped(step.key);
    case STEP.Drawing:
      return drawing();
    case STEP.Boxes:
      return fieldBoxes();
    case STEP.Cursor:
      return cursor();
    case STEP.Field:
      return field(step.label);
    case STEP.GlassType:
      return glassType();
    case STEP.Parts:
      return parts();
    case STEP.Status:
      return status();
    case STEP.ContextBar:
      return contextBar();
    case STEP.ScrollGrid:
      return scrollGrid();
    case STEP.ScrollMark:
      return scrollMark(SCROLLED_PLACES[step.place], step.across);
    case STEP.BoxesShown:
      return boxesShown();
    case STEP.BoxesChanged:
      return boxesChanged(step.keys, step.frames);
    case STEP.DescribedAgain:
      return patternDescribedAgain();
    case STEP.KeyWork:
      return keyWork(step.key);
    case STEP.PatternShown:
      return patternShown();
    case STEP.Names:
      return names();
    case STEP.Pluses:
      return pluses();
    case STEP.Gaps:
      return gaps();
    case STEP.DropFile:
      return dropFile(step.path);
    case STEP.Sections:
      return sectionHeadings();
    case STEP.TopBar:
      return topBarShown();
    case STEP.Button:
      return button(step.hint);
    case STEP.TypeFilter:
      return typeFilter(step.text);
    case STEP.Subwindow:
      return subwindow();
    case STEP.Dropdowns:
      return dropdowns();
    case STEP.UseSettings:
      return useSettings();
    case STEP.Arrows:
      return arrows();
    case STEP.TypeBox:
      return typeBox(step.text);
    case STEP.FilterBox:
      return filterBox();
    case STEP.SystemItem:
      return systemItem(step.event, step.in_box);
    case STEP.TabEnds:
      return tabEnds(step.chevrons);
    case STEP.Back:
      return back();
    case STEP.Columns:
      return columns(step.chevrons);
    case STEP.Open:
      return open(step.text);
    case STEP.Sidebar:
      return sidebar();
    case STEP.Reach:
      return reach();
    case STEP.Boot:
      return bootReport();
    case STEP.BootAt:
      return stopBootAt(step.time);
    case STEP.BootEnd:
      return letBootEnd();
  }
}

export function openDoor(): void {
  void onDoorStep((text) => run(text).catch((error: unknown) => JSON.stringify({ error: String(error) })));
}
