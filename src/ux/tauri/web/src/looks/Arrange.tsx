// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The arrange look on the glass: the song's grid, scrolling inside the glass while the corner and the tracks' headers
// stay at its top and the Scenes column at its left. The `+` column after each group of tracks adds a track, the `+`
// row under the scenes adds a scene. Each place is a box apart from the next: a clip its play sign, its name, its
// repeats and marks and its pattern's picture, with a box a pass where it plays a set number; an empty cell and the
// places that add dashed, the "+" shown in an empty cell while the cursor is on it; a line in the room before the
// drum tracks, down to the `+` row. The `+` row is drawn whole, an empty cell under every track that only a drag lands
// on, with no box. A track's header is two halves, each a place for the cursor: its light, its name and the music
// symbol, and its instrument's name and its kind's symbol. The upper-left corner is the gear that opens the song's
// settings, the word SONG and the song's tempo, one place for the cursor; the top bar's Play plays the song. A name too
// long for its box is cut with "…" and has the whole name for the mouse-over. While a scene or a clip plays its box
// is lit and a line sweeps across it, a clip's over its picture once a pass. While a drag is under way,
// the box it came from and the box it would be dropped on take every drag's marks, and a move's heavy bar is drawn along
// the edge of the scene's row or the track's column it would land before or after, across the grid.
import {
  type ClipPicture as Picture,
  type UiArrangeCell,
  type UiArrangeDescription,
  type UiDragDescription,
  type UiSceneHeader,
  type UiTargetId,
  type UiTrackGroup,
  type UiTrackHeader,
} from '../generated/descriptions';
import { memo } from 'preact/compat';
import { CURSOR, SCENE_TIME } from '../classNames';
import { ICON_DRAWINGS, Icon } from '../icons';
import { ClipPicture } from '../widgets/ClipPicture';
import { ACROSS, LANDING_BAR, dragMarks, landingBeside } from '../widgets/dragMarks';
import { Light } from '../widgets/Light';
import { BoxPlayHead, ClipPasses } from '../widgets/PlayHead';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { AREA_END } from '../widgets/scrolling';

/** The class of a cell of the `+` row under the scenes, which only a drag lands on: no box, and the line before the
 * drum tracks stops above it. */
const ADD_ROW_CELL = 'clip-cell add-row';

/** The classes that mark the box of a target: inverted where the cursor is on it, and marked where a drag touches it.
 * Given to a box as one text, so that a box whose marks and description are those drawn before is not drawn again. */
function boxMarks(target: UiTargetId, cursor: UiTargetId | null, drag: UiDragDescription | null): string {
  return [target === cursor && CURSOR, ...dragMarks(target, drag)].filter(Boolean).join(' ');
}

/** A name in a cell: cut with "…" where it is too long, the whole name shown under the pointer. */
function Name({ text }: { text: string }) {
  return (
    <span class="name" title={text}>
      {text}
    </span>
  );
}

/** A button that plays, its sign drawn by the state of the box it is in; what it does under the pointer. */
function PlayButton({ target, hint }: { target: UiTargetId; hint: string | null }) {
  return (
    <span class="play-button" data-target={target} title={hint ?? undefined}>
      <span class="play-sign" />
    </span>
  );
}

/** Whether a column, by its place in its group, the add column last, is the drums' first: their first track, or their
 * add column where they have no tracks yet. */
function isDrumsStart(group: UiTrackGroup, at: number): boolean {
  return group.is_drums && at === 0;
}

/** What a column takes beyond its width: the drums' first the room of the line that parts them from the others. */
function columnWidths(widths: string[], group: UiTrackGroup, at: number): string {
  const extra = isDrumsStart(group, at) ? ' + var(--arrange-drums-extra)' : '';
  const [least, most] = widths.map((width) => `calc(${width}${extra})`);
  return most === undefined ? `${least}` : `minmax(${least}, ${most})`;
}

/** The widths of a track's column, the least and the most it takes, sharing the grid's room with the others; and of a
 * column that adds a track. */
const TRACK_WIDTHS = ['var(--arrange-track-least-width)', 'var(--arrange-track-most-width)'];
const ADD_WIDTHS = ['var(--arrange-add-width)'];

/** The grid's columns: the Scenes column, then each group's tracks followed by its `+` column. */
function gridColumns(arrange: UiArrangeDescription): string {
  const groups = arrange.track_groups.map((group) =>
    [
      ...group.tracks.map((_, at) => columnWidths(TRACK_WIDTHS, group, at)),
      columnWidths(ADD_WIDTHS, group, group.tracks.length),
    ].join(' '),
  );
  return ['var(--arrange-scene-width)', ...groups].join(' ');
}

/** A row's part under one group of tracks: the group, a cell for each of its tracks, and the cell of its add column. */
type UiGroupCells<Cell> = { group: UiTrackGroup; cells: Cell[]; addTrack: UiTargetId };

/** A row's cells, one for each track in Arrange's order, and its cells of the add columns, by group of tracks. */
function byGroupOf<Cell>(
  { track_groups }: UiArrangeDescription,
  row: { cells: Cell[]; add_tracks: UiTargetId[] },
): UiGroupCells<Cell>[] {
  const first = (at: number) => track_groups.slice(0, at).reduce((sum, group) => sum + group.tracks.length, 0);
  return track_groups.flatMap((group, at) => {
    const addTrack = row.add_tracks[at];
    const cells = row.cells.slice(first(at), first(at) + group.tracks.length);
    return addTrack === undefined ? [] : [{ group, cells, addTrack }];
  });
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

/** The target of a cell only a drag lands on, there to land on only during a drag. */
function dropTarget(drag: UiDragDescription | null, target: UiTargetId): UiTargetId | undefined {
  return drag ? target : undefined;
}

/** The class of a group's add column's header or cell. */
function addColumn(base: string, group: UiTrackGroup): string {
  return trackColumn(`${base} add`, group, group.tracks.length);
}

/** A "+" in the middle of its place. */
function Plus({ text }: { text: string }) {
  return <span class="plus">{text}</span>;
}

/** A clip's cell: its play button, its name and marks, its pattern's picture and what moves on it as it plays; or an
 * empty cell, its "+" shown while the cursor is on it. */
function Cell({
  cell,
  picture,
  base,
  hint,
  addText,
  loopingMark,
  marks,
}: {
  cell: UiArrangeCell;
  picture: Picture | undefined;
  base: string;
  hint: string | null;
  addText: string;
  loopingMark: string;
  marks: string;
}) {
  const { clip } = cell;
  return (
    <div
      class={`${base} ${clip ? 'playable' : 'empty'} ${marks}`}
      data-target={cell.target}
      data-light={clip?.light ?? undefined}
    >
      {clip ? (
        <>
          <PlayButton target={clip.play} hint={hint} />
          <span class="line">
            <Name text={clip.name} />
            {clip.more_patterns && <span class="more-patterns">{clip.more_patterns}</span>}
            <LoopingMark text={loopingMark} />
            <span class="marks">{clip.marks}</span>
          </span>
          {picture && <ClipPicture picture={picture} />}
          {clip.has_pass_boxes && <ClipPasses light={clip.light} passes={clip.passes} />}
          <BoxPlayHead light={clip.light} passes={clip.passes} />
        </>
      ) : (
        <Plus text={addText} />
      )}
    </div>
  );
}

/** The halves of a track's header, top to bottom, each the class of its half and of the symbol on it. */
const HALVES = ['upper', 'lower'] as const;

/** A track's header, two halves with a rule between them, each a place for the cursor, inverted where the cursor is on
 * it: its light, its name and the music symbol over its instrument's name and its kind's symbol. The whole header
 * stands for its upper half, which a drag of the track starts from and lands on, so that the drag's marks are on the
 * whole header. */
function TrackHeader({
  track,
  base,
  cursor,
  marks,
}: {
  track: UiTrackHeader;
  base: string;
  cursor: UiTargetId | null;
  marks: string;
}) {
  const words = {
    upper: (
      <>
        <Light light={track.light} />
        <Name text={track.name} />
      </>
    ),
    lower: (
      <span class="instrument" title={track.instrument}>
        {track.instrument}
      </span>
    ),
  };
  const names = { upper: track.name, lower: track.instrument };
  return (
    <div class={`${base} ${marks}`} data-target={track.upper.target}>
      {HALVES.map((half) => (
        <span
          class={`track-half ${half} ${boxMarks(track[half].target, cursor, null)}`}
          data-target={track[half].target}
          title={names[half]}
        >
          {words[half]}
          <Icon icon={ICON_DRAWINGS[track[half].icon]} />
        </span>
      ))}
    </div>
  );
}

/** The mark of a scene or a clip looping by hand, shown by its box's state alone (LOOP-1.3). */
function LoopingMark({ text }: { text: string }) {
  return <span class="looping-mark">{text}</span>;
}

/** How many times the line crosses a scene's header as the scene plays: once. */
const SCENE_PASSES = 1;

/** A scene's header: its play button, its number, and its name over the time left of it as it plays, else its length,
 * in room for its length, so that the mark after it stays where it is as the time gets shorter. */
function SceneHeader({
  header,
  hint,
  loopingMark,
  marks,
}: {
  header: UiSceneHeader;
  hint: string | null;
  loopingMark: string;
  marks: string;
}) {
  return (
    <div class={`scene-header playable ${marks}`} data-target={header.target} data-light={header.light}>
      <PlayButton target={header.play} hint={hint} />
      <span class="number">{header.number}</span>
      <Name text={header.name} />
      <span class="line">
        <span class={SCENE_TIME} style={{ minWidth: `${header.length_text.length}ch` }}>
          {header.length_text}
        </span>
        <LoopingMark text={loopingMark} />
      </span>
      <BoxPlayHead light={header.light} passes={SCENE_PASSES} />
    </div>
  );
}

/** The boxes that show the song's tracks, scenes and clips, each drawn again only where its description or its marks
 * are other than those drawn before, so that a move of the cursor draws only the boxes it leaves and enters. */
const ShownTrackHeader = memo(TrackHeader);
const ShownSceneHeader = memo(SceneHeader);
const ShownCell = memo(Cell);

/** The marks of each box of the grid, by its target. */
type GridMarks = (target: UiTargetId) => string;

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
      <div class={`corner ${marksOf(corner.target)}`} data-target={corner.target} title={arrange.song_settings?.hint}>
        {arrange.song_settings?.icon && <Icon icon={ICON_DRAWINGS[arrange.song_settings.icon]} />}
        <span class="title">{arrange.title}</span>
        <span class="tempo">{corner.tempo_text}</span>
      </div>
      {arrange.track_groups.map((group) => (
        <>
          {group.tracks.map((track, at) => (
            <ShownTrackHeader
              track={track}
              base={trackColumn('track-header', group, at)}
              cursor={HALVES.some((half) => track[half].target === arrange.cursor) ? arrange.cursor : null}
              marks={boxMarks(track.upper.target, null, drag)}
            />
          ))}
          <div class={`${addColumn('track-header', group)} ${marksOf(group.add_track)}`} data-target={group.add_track}>
            <Plus text={arrange.add_text} />
          </div>
        </>
      ))}
    </>
  );
}

function Scenes({
  arrange,
  pictures,
  marksOf,
  drag,
}: {
  arrange: UiArrangeDescription;
  pictures: Record<string, Picture>;
  marksOf: GridMarks;
  drag: UiDragDescription | null;
}) {
  return (
    <>
      {arrange.scenes.map((row) => (
        <>
          <ShownSceneHeader
            header={row.header}
            hint={arrange.play_hint}
            loopingMark={arrange.looping_mark}
            marks={marksOf(row.header.target)}
          />
          {byGroupOf(arrange, row).map(({ group, cells, addTrack }) => (
            <>
              {cells.map((cell, at) => (
                <ShownCell
                  cell={cell}
                  picture={cell.clip ? pictures[cell.clip.picture] : undefined}
                  base={trackColumn('clip-cell', group, at)}
                  hint={arrange.play_hint}
                  addText={arrange.add_text}
                  loopingMark={arrange.looping_mark}
                  marks={marksOf(cell.target)}
                />
              ))}
              <div class={`${addColumn('clip-cell', group)} ${marksOf(addTrack)}`} data-target={addTrack} />
            </>
          ))}
        </>
      ))}
      <div class={`scene-header add ${marksOf(arrange.add_scene)}`} data-target={arrange.add_scene}>
        <Plus text={arrange.add_text} />
      </div>
      {byGroupOf(arrange, arrange.add_scene_drops).map(({ group, cells, addTrack }) => (
        <>
          {cells.map((target, at) => (
            <div
              class={`${trackColumn(ADD_ROW_CELL, group, at)} ${marksOf(target)}`}
              data-target={dropTarget(drag, target)}
            />
          ))}
          <div
            class={`${addColumn(ADD_ROW_CELL, group)} ${marksOf(addTrack)}`}
            data-target={dropTarget(drag, addTrack)}
          />
        </>
      ))}
    </>
  );
}

/** Where a move's bar is on the grid: the grid's lines round the row or the column it is drawn along the edge of,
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

/** Where a move's bar is: across a scene's row whose header is the target, from the Scenes column to the last; or
 * down a track's column whose header is the target, from the headers' row to the `+` row; none for another target. */
function barPlace(arrange: UiArrangeDescription, target: UiTargetId): UiBarPlace | null {
  const scene = arrange.scenes.findIndex((row) => row.header.target === target);
  if (scene >= 0) {
    return { lines: { gridRow: oneTrackLines(scene + FIRST_SCENE_LINE), gridColumn: EVERY_LINE }, way: ACROSS };
  }
  const headers = arrange.track_groups.flatMap((group) => [
    ...group.tracks.map((track) => track.upper.target),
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

/** The line in the room before the drum tracks, from the headers to the last scene; none where the song has no other
 * tracks before them. */
function DrumsLine({ arrange }: { arrange: UiArrangeDescription }) {
  const drums = arrange.track_groups.findIndex((group) => group.is_drums);
  if (drums < 0) {
    return null;
  }
  const before = arrange.track_groups.slice(0, drums).reduce((sum, group) => sum + group.tracks.length + 1, 0);
  const lines = {
    gridRow: `${HEADERS_LINE} / ${FIRST_SCENE_LINE + arrange.scenes.length}`,
    gridColumn: oneTrackLines(FIRST_TRACK_LINE + before),
  };
  return <div class="drums-line" style={lines} />;
}

/** Arrange, the pictures of the patterns its clips show, by the patterns' names, and the drag under way. */
type UiArrangeShown = {
  arrange: UiArrangeDescription;
  pictures: Record<string, Picture>;
  drag: UiDragDescription | null;
};

export function Arrange({ arrange, pictures, drag }: UiArrangeShown) {
  const marksOf = (target: UiTargetId) => boxMarks(target, arrange.cursor, drag);
  return (
    <ScrollFrame
      frame={{ class: 'arrange-frame' }}
      area={{ class: 'arrange-grid', style: { '--arrange-columns': gridColumns(arrange) } }}
      cursor={arrange.cursor}
      end={AREA_END.Anywhere}
      canScrollAcross
    >
      <Headers arrange={arrange} marksOf={marksOf} drag={drag} />
      <Scenes arrange={arrange} pictures={pictures} marksOf={marksOf} drag={drag} />
      <DrumsLine arrange={arrange} />
      <LandingBar arrange={arrange} drag={drag} />
    </ScrollFrame>
  );
}
