// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The arrange look on the glass: the song's grid, scrolling inside the glass while the corner and the tracks' headers
// stay at its top and the Scenes column at its left. The `+` column after each group of tracks adds a track, the `+`
// row under the scenes adds a scene. Each place is a box with room round it: the headers a lighter shade than the
// glass, each with a heavier rule on the side facing the clips; a clip outlined; an empty cell dashed with a dim "+"; a line
// in the room before the drum tracks parts them from the others, down to the `+` row. The places that add are dashed:
// a `+` column's header and the `+` row's `+` heavier than a `+` column's cells. The `+` row is drawn whole, an empty
// cell under every track that only a drag lands on, with no box. The "+" comes in the description. A scene's or a clip's play button stands at
// its cell's left edge, showing its state with no light beside it, and its words inset beside it; a track's light
// stands there before its name, so that the names line up. A track's header is two lines tall, its light and its name
// across both lines and at its right the music symbol over its kind's own, with no line between its halves; the cursor
// on either half inverts that half across the header's whole width. A name too long for its cell is cut with "…" and carries
// the whole name for the mouse-over. The upper-left corner holds the gear that opens the song's settings and the word
// SONG after it, one place for the cursor, inverted whole; the top bar's Play plays the song. While a scene or a clip
// plays, a steady glowing rectangle lights its box and its play head sweeps across it, as on the Roll. While a drag is
// under way, the box it came from and the box it would be dropped on take every drag's marks, and a move's heavy bar
// stands along the edge of the scene's row or the track's column it would land before or after, across the grid.
import {
  type UiArrangeCell,
  type UiArrangeDescription,
  type UiDragDescription,
  type UiLightId,
  type UiSceneHeader,
  type UiTargetId,
  type UiTrackGroup,
  type UiTrackHeader,
} from '../generated/descriptions';
import { memo } from 'preact/compat';
import { CURSOR } from '../classNames';
import { ICON_DRAWINGS, ICONS, Icon } from '../icons';
import { ACROSS, LANDING_BAR, dragMarks, landingBeside } from '../widgets/dragMarks';
import { Light } from '../widgets/Light';
import { BoxPlayHead } from '../widgets/PlayHead';
import { ScrollMark } from '../widgets/ScrollBox';
import { AREA_END, SCROLL_AREA, SCROLL_FRAME, useCursorInView, useOverflowMark } from '../widgets/scrolling';

/** The class of a cell of the `+` row under the scenes, which only a drag lands on: no box, and the line before the
 * drum tracks stops above it. */
const ADD_ROW_CELL = 'clip-cell add-row';

/** The class of the rectangle that lights a box while it plays, which the style sheet shows by its play button's
 * state. */
const LIT_FRAME = 'lit-frame';

/** What a box that plays, a scene's header or a clip, shows while it plays: its lit rectangle and its play head; and
 * its mark of looping by hand, shown by its light's state alone (LOOP-1.3). */
function PlayingLights({ light, loopingMark }: { light: UiLightId; loopingMark: string }) {
  return (
    <>
      <span class={LIT_FRAME} />
      <BoxPlayHead light={light} />
      <span class="looping-mark" data-light={light}>
        {loopingMark}
      </span>
    </>
  );
}

/** What marks one box of the grid: whether the cursor is on it, and the drag under way. Given to a box as its own
 * values, so that a box whose marks and description are the very ones drawn before is not drawn again. */
type BoxMarks = { isCursor: boolean; drag: UiDragDescription | null };

/** The marks of the box of a target, where the cursor stands on the cursor's target. */
function boxMarks(target: UiTargetId, cursor: UiTargetId | null, drag: UiDragDescription | null): BoxMarks {
  return { isCursor: target === cursor, drag };
}

/** The class a thing on the grid takes: inverted where the cursor is on it, and marked where a drag touches it. */
function marked(base: string, target: UiTargetId, { isCursor, drag }: BoxMarks): string {
  return [base, isCursor && CURSOR, ...dragMarks(target, drag)].filter(Boolean).join(' ');
}

/** A name in a cell: cut with "…" where it is too long, the whole name shown under the pointer. */
function Name({ text }: { text: string }) {
  return (
    <span class="name" title={text}>
      {text}
    </span>
  );
}

/** A button that plays, which shows its light's state: stop instead while it plays; what it does under the pointer. */
function PlayButton({ target, light, hint }: { target: UiTargetId; light: UiLightId; hint: string | null }) {
  return (
    <span class="play-button" data-target={target} data-light={light} title={hint ?? undefined}>
      <span class="play-icon">
        <Icon icon={ICONS.play} />
      </span>
      <span class="stop-icon">
        <Icon icon={ICONS.stop} />
      </span>
    </span>
  );
}

/** Whether a column, by its place in its group, the add column last, is the drums' first: their first track, or their
 * add column where they have no tracks yet. */
function isDrumsStart(group: UiTrackGroup, at: number): boolean {
  return group.is_drums && at === 0;
}

/** A column's width: the drums' first column wider by the room of the line that parts them from the others. */
function columnWidth(width: string, group: UiTrackGroup, at: number): string {
  return isDrumsStart(group, at) ? `calc(${width} + var(--arrange-drums-extra))` : width;
}

/** The grid's columns: the Scenes column, then each group's tracks followed by its `+` column. */
function gridColumns(arrange: UiArrangeDescription): string {
  const groups = arrange.track_groups.map((group) =>
    [
      ...group.tracks.map((_, at) => columnWidth('var(--arrange-track-width)', group, at)),
      columnWidth('var(--arrange-add-width)', group, group.tracks.length),
    ].join(' '),
  );
  return ['var(--arrange-scene-width)', ...groups].join(' ');
}

/** A row's cells, one for each track in Arrange's order, as a list for each group of tracks. */
function byGroupOf<Cell>(arrange: UiArrangeDescription, cells: Cell[]): Cell[][] {
  const groups = arrange.track_groups;
  const first = (at: number) => groups.slice(0, at).reduce((sum, group) => sum + group.tracks.length, 0);
  return groups.map((group, at) => cells.slice(first(at), first(at) + group.tracks.length));
}

/** Whether a column, by its place in its group, the add column last, is the last before the drums: the others' add
 * column. */
function isBeforeDrums(group: UiTrackGroup, at: number): boolean {
  return !group.is_drums && at === group.tracks.length;
}

/** The class of a column's header or cell by its place in its group, the add column last: the drums' first column
 * has the line that parts them from the others, and it and the column before it each take half the room between. */
function trackColumn(base: string, group: UiTrackGroup, at: number): string {
  if (isDrumsStart(group, at)) {
    return `${base} drums-start`;
  }
  return isBeforeDrums(group, at) ? `${base} before-drums` : base;
}

/** The target of a cell only a drag lands on, there to land on only while a drag carries something. */
function dropTarget(drag: UiDragDescription | null, target: UiTargetId): UiTargetId | undefined {
  return drag ? target : undefined;
}

/** The class of a group's add column's header or cell. */
function addColumn(base: string, group: UiTrackGroup): string {
  return trackColumn(`${base} add`, group, group.tracks.length);
}

/** A clip's cell: its play button at its left edge, showing its state, its name and marks inset beside it, and its play
 * head; an empty cell's "+" where a clip's name would stand. */
function Cell({
  cell,
  base,
  hint,
  addText,
  loopingMark,
  ...marks
}: {
  cell: UiArrangeCell;
  base: string;
  hint: string | null;
  addText: string;
  loopingMark: string;
} & BoxMarks) {
  const { clip } = cell;
  return (
    <div class={marked(clip ? `${base} playable` : `${base} empty`, cell.target, marks)} data-target={cell.target}>
      {clip ? (
        <>
          <PlayButton target={clip.play} light={clip.light} hint={hint} />
          <span class="line">
            <Name text={clip.name} />
            <span class="marks">{clip.marks}</span>
          </span>
          <PlayingLights light={clip.light} loopingMark={loopingMark} />
        </>
      ) : (
        addText
      )}
    </div>
  );
}

/** The class of each half of a track's header, top to bottom, and of the symbol standing on it. */
const HALF_CLASSES = ['upper', 'lower'];

/** A track's header, two lines tall, with no line between its halves: each half a place for the cursor across the
 * header's whole width, inverted where the cursor is on it; over them, taking no pointer, the header's face, its
 * light and its name on the upper line and each half's symbol at the right, the upper's above the lower's in one
 * column, drawn in the cursor's color over the half chosen. The whole header stands for its upper half, which a drag
 * of the track starts from and lands on and a press on its name reaches, so that the drag's marks are on the whole
 * header. */
function TrackHeader({
  track,
  base,
  cursor,
  drag,
}: {
  track: UiTrackHeader;
  base: string;
  cursor: UiTargetId | null;
  drag: UiDragDescription | null;
}) {
  const chosen = track.halves.findIndex((half) => half.target === cursor);
  const header = chosen >= 0 ? `${base} cursor-${HALF_CLASSES[chosen]}` : base;
  return (
    <div class={marked(header, track.halves[0].target, { isCursor: false, drag })} data-target={track.halves[0].target}>
      {track.halves.map((half, at) => (
        <span
          class={marked(`track-half ${HALF_CLASSES[at]}`, half.target, { isCursor: at === chosen, drag: null })}
          data-target={half.target}
          title={track.name}
        />
      ))}
      <span class="track-face">
        <Light light={track.light} />
        <Name text={track.name} />
        {track.halves.map((half, at) => (
          <span class={`symbol ${HALF_CLASSES[at]}`}>
            <Icon icon={ICON_DRAWINGS[half.icon]} />
          </span>
        ))}
      </span>
    </div>
  );
}

/** A scene's header: its play button at its left edge, its number, name and length inset beside it, and its play
 * head. */
function SceneHeader({
  header,
  hint,
  loopingMark,
  ...marks
}: { header: UiSceneHeader; hint: string | null; loopingMark: string } & BoxMarks) {
  return (
    <div class={marked('scene-header playable', header.target, marks)} data-target={header.target}>
      <PlayButton target={header.play} light={header.light} hint={hint} />
      <span class="line">
        <span class="number">{header.number}</span>
        <Name text={header.name} />
        <span class="length">{header.length_text}</span>
      </span>
      <PlayingLights light={header.light} loopingMark={loopingMark} />
    </div>
  );
}

/** The boxes that show the song's tracks, scenes and clips, each drawn again only where its description or its marks
 * are other than those drawn before, so that a move of the cursor draws only the boxes it leaves and enters. */
const ShownTrackHeader = memo(TrackHeader);
const ShownSceneHeader = memo(SceneHeader);
const ShownCell = memo(Cell);

/** The marks of each box of the grid, by its target. */
type GridMarks = (target: UiTargetId) => BoxMarks;

function Headers({
  arrange,
  marksOf,
  drag,
}: {
  arrange: UiArrangeDescription;
  marksOf: GridMarks;
  drag: UiDragDescription | null;
}) {
  const { corner } = arrange;
  return (
    <>
      <div class="corner">
        <span
          class={marked('gear', corner.target, marksOf(corner.target))}
          data-target={corner.target}
          title={arrange.song_settings?.hint}
        >
          {arrange.song_settings?.icon && <Icon icon={ICON_DRAWINGS[arrange.song_settings.icon]} />}
          <span class="corner-title">{arrange.title}</span>
        </span>
      </div>
      {arrange.track_groups.map((group) => (
        <>
          {group.tracks.map((track, at) => (
            <ShownTrackHeader
              track={track}
              base={trackColumn('track-header', group, at)}
              cursor={track.halves.some((half) => half.target === arrange.cursor) ? arrange.cursor : null}
              drag={drag}
            />
          ))}
          <div
            class={marked(addColumn('track-header', group), group.add_track, marksOf(group.add_track))}
            data-target={group.add_track}
          >
            {arrange.add_text}
          </div>
        </>
      ))}
    </>
  );
}

function Scenes({
  arrange,
  marksOf,
  drag,
}: {
  arrange: UiArrangeDescription;
  marksOf: GridMarks;
  drag: UiDragDescription | null;
}) {
  return (
    <>
      {arrange.scenes.map(({ header, cells, add_tracks }) => (
        <>
          <ShownSceneHeader
            header={header}
            hint={arrange.play_hint}
            loopingMark={arrange.looping_mark}
            {...marksOf(header.target)}
          />
          {byGroupOf(arrange, cells).map((groupCells, group) => (
            <>
              {groupCells.map((cell, at) => (
                <ShownCell
                  cell={cell}
                  base={trackColumn('clip-cell', arrange.track_groups[group], at)}
                  hint={arrange.play_hint}
                  addText={arrange.add_text}
                  loopingMark={arrange.looping_mark}
                  {...marksOf(cell.target)}
                />
              ))}
              <div
                class={marked(
                  addColumn('clip-cell', arrange.track_groups[group]),
                  add_tracks[group],
                  marksOf(add_tracks[group]),
                )}
                data-target={add_tracks[group]}
              />
            </>
          ))}
        </>
      ))}
      <div
        class={marked('scene-header add', arrange.add_scene, marksOf(arrange.add_scene))}
        data-target={arrange.add_scene}
      >
        {arrange.add_text}
      </div>
      {byGroupOf(arrange, arrange.add_scene_drops.cells).map((groupCells, group) => (
        <>
          {groupCells.map((target, at) => (
            <div
              class={marked(trackColumn(ADD_ROW_CELL, arrange.track_groups[group], at), target, marksOf(target))}
              data-target={dropTarget(drag, target)}
            />
          ))}
          <div
            class={marked(
              addColumn(ADD_ROW_CELL, arrange.track_groups[group]),
              arrange.add_scene_drops.add_tracks[group],
              marksOf(arrange.add_scene_drops.add_tracks[group]),
            )}
            data-target={dropTarget(drag, arrange.add_scene_drops.add_tracks[group])}
          />
        </>
      ))}
    </>
  );
}

/** Where a move's bar stands on the grid: the grid's lines round the row or the column it is drawn along the edge of,
 * and the class of its way, across a row or down a column. */
type UiBarPlace = { lines: { gridRow: string; gridColumn: string }; way: string };

/** The grid's lines of the headers' row and the Scenes column, from 1, and those that bound every row or column. */
const HEADERS_LINE = 1;
const FIRST_SCENE_LINE = 2;
const FIRST_TRACK_LINE = 2;
const EVERY_LINE = '1 / -1';
/** The class of a bar down a track's column. */
const DOWN = 'down';

/** The grid's lines round one row or one column, by its first line: both written, since a box placed on the grid out
 * of its flow takes the grid's edge for a line left out. */
function oneTrackLines(first: number): string {
  return `${first} / ${first + 1}`;
}

/** Where a move's bar stands: across a scene's row whose header is the target, from the Scenes column to the last; or
 * down a track's column whose header is the target, from the headers' row to the `+` row; none for another target. */
function barPlace(arrange: UiArrangeDescription, target: UiTargetId): UiBarPlace | null {
  const scene = arrange.scenes.findIndex((row) => row.header.target === target);
  if (scene >= 0) {
    return { lines: { gridRow: oneTrackLines(scene + FIRST_SCENE_LINE), gridColumn: EVERY_LINE }, way: ACROSS };
  }
  const headers = arrange.track_groups.flatMap((group) => [
    ...group.tracks.map((track) => track.halves[0].target),
    group.add_track,
  ]);
  const column = headers.indexOf(target);
  const lastLine = FIRST_SCENE_LINE + arrange.scenes.length + 1;
  const lines = { gridRow: `${HEADERS_LINE} / ${lastLine}`, gridColumn: oneTrackLines(column + FIRST_TRACK_LINE) };
  return column >= 0 ? { lines, way: DOWN } : null;
}

/** A move's heavy bar, along the edge before or after the scene's row or the track's column it would land by, across
 * the whole grid. */
function LandingBar({ arrange, drag }: { arrange: UiArrangeDescription; drag: UiDragDescription | null }) {
  const target = drag?.landing?.target;
  const kind = target === undefined ? null : landingBeside(target, drag);
  const place = target === undefined || kind === null ? null : barPlace(arrange, target);
  if (kind === null || place === null) {
    return null;
  }
  return <div class={`${LANDING_BAR} ${place.way} ${kind}`} style={place.lines} />;
}

export function Arrange({ arrange, drag }: { arrange: UiArrangeDescription; drag: UiDragDescription | null }) {
  const area = useCursorInView(arrange.cursor);
  const frame = useOverflowMark(AREA_END.Anywhere);
  const marksOf = (target: UiTargetId) => boxMarks(target, arrange.cursor, drag);
  return (
    <div class={`${SCROLL_FRAME} arrange-frame`} ref={frame}>
      <div class={`${SCROLL_AREA} arrange-grid`} ref={area} style={{ '--arrange-columns': gridColumns(arrange) }}>
        <Headers arrange={arrange} marksOf={marksOf} drag={drag} />
        <Scenes arrange={arrange} marksOf={marksOf} drag={drag} />
        <LandingBar arrange={arrange} drag={drag} />
      </div>
      <ScrollMark />
      <ScrollMark isAcross />
    </div>
  );
}
