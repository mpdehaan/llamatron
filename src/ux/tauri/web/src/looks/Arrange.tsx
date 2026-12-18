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
// stands there before its name, so that the names line up. A name too long for its cell is cut with "…" and carries
// the whole name for the mouse-over. The upper-left corner holds the gear that opens the song's settings and the word
// SONG after it, one place for the cursor, inverted whole; the top bar's Play plays the song. While a scene or a clip
// plays, a steady glowing rectangle lights its box and its play head sweeps across it, as on the Roll. While a drag
// carries something over the grid, the cursor stands where it would land, its words green, as the tracker draws a
// move.
import type {
  UiArrangeCell,
  UiArrangeDescription,
  UiLightId,
  UiTargetId,
  UiTrackGroup,
} from '../generated/descriptions';
import { ICON_DRAWINGS, ICONS, Icon } from '../icons';
import { Light } from '../widgets/Light';
import { BoxPlayHead } from '../widgets/PlayHead';
import { SCROLL_AREA, useCursorInView } from '../widgets/scrolling';

/** The class of a cell of the `+` row under the scenes, which only a drag lands on: no box, and the line before the
 * drum tracks stops above it. */
const ADD_ROW_CELL = 'clip-cell add-row';

/** The class of the rectangle that lights a box while it plays, which the style sheet shows by its play button's
 * state. */
const LIT_FRAME = 'lit-frame';

/** What a box that plays, a scene's header or a clip, shows while it plays: its lit rectangle and its play head. */
function PlayingLights({ light }: { light: UiLightId }) {
  return (
    <>
      <span class={LIT_FRAME} />
      <BoxPlayHead light={light} />
    </>
  );
}

/** The class a thing on the grid takes where the cursor is on it. */
function marked(base: string, target: UiTargetId, cursor: UiTargetId | null): string {
  return target === cursor ? `${base} cursor` : base;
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
function columns(arrange: UiArrangeDescription): string {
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
function dropTarget(arrange: UiArrangeDescription, target: UiTargetId): UiTargetId | undefined {
  return arrange.is_carrying ? target : undefined;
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
  cursor,
  hint,
  addText,
}: {
  cell: UiArrangeCell;
  base: string;
  cursor: UiTargetId | null;
  hint: string | null;
  addText: string;
}) {
  const { clip } = cell;
  return (
    <div class={marked(clip ? `${base} playable` : `${base} empty`, cell.target, cursor)} data-target={cell.target}>
      {clip ? (
        <>
          <PlayButton target={clip.play} light={clip.light} hint={hint} />
          <span class="line">
            <Name text={clip.name} />
            <span class="marks">{clip.marks}</span>
          </span>
          <PlayingLights light={clip.light} />
        </>
      ) : (
        addText
      )}
    </div>
  );
}

function Headers({ arrange }: { arrange: UiArrangeDescription }) {
  const { corner, cursor } = arrange;
  return (
    <>
      <div class="corner">
        <span
          class={marked('gear', corner.target, cursor)}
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
            <div
              class={marked(trackColumn('track-header', group, at), track.target, cursor)}
              data-target={track.target}
            >
              <Light light={track.light} />
              <Name text={track.name} />
              <Icon icon={ICON_DRAWINGS[track.icon]} />
            </div>
          ))}
          <div class={marked(addColumn('track-header', group), group.add_track, cursor)} data-target={group.add_track}>
            {arrange.add_text}
          </div>
        </>
      ))}
    </>
  );
}

function Scenes({ arrange }: { arrange: UiArrangeDescription }) {
  const { cursor } = arrange;
  return (
    <>
      {arrange.scenes.map(({ header, cells, add_tracks }) => (
        <>
          <div class={marked('scene-header playable', header.target, cursor)} data-target={header.target}>
            <PlayButton target={header.play} light={header.light} hint={arrange.play_hint} />
            <span class="line">
              <span class="number">{header.number}</span>
              <Name text={header.name} />
              <span class="length">{header.length_text}</span>
            </span>
            <PlayingLights light={header.light} />
          </div>
          {byGroupOf(arrange, cells).map((groupCells, group) => (
            <>
              {groupCells.map((cell, at) => (
                <Cell
                  cell={cell}
                  base={trackColumn('clip-cell', arrange.track_groups[group], at)}
                  cursor={cursor}
                  hint={arrange.play_hint}
                  addText={arrange.add_text}
                />
              ))}
              <div
                class={marked(addColumn('clip-cell', arrange.track_groups[group]), add_tracks[group], cursor)}
                data-target={add_tracks[group]}
              />
            </>
          ))}
        </>
      ))}
      <div class={marked('scene-header add', arrange.add_scene, cursor)} data-target={arrange.add_scene}>
        {arrange.add_text}
      </div>
      {byGroupOf(arrange, arrange.add_scene_drops.cells).map((groupCells, group) => (
        <>
          {groupCells.map((target, at) => (
            <div
              class={marked(trackColumn(ADD_ROW_CELL, arrange.track_groups[group], at), target, cursor)}
              data-target={dropTarget(arrange, target)}
            />
          ))}
          <div
            class={marked(
              addColumn(ADD_ROW_CELL, arrange.track_groups[group]),
              arrange.add_scene_drops.add_tracks[group],
              cursor,
            )}
            data-target={dropTarget(arrange, arrange.add_scene_drops.add_tracks[group])}
          />
        </>
      ))}
    </>
  );
}

export function Arrange({ arrange }: { arrange: UiArrangeDescription }) {
  const area = useCursorInView(arrange.cursor);
  return (
    <div
      class={`${SCROLL_AREA} arrange-grid${arrange.is_carrying ? ' carrying' : ''}`}
      ref={area}
      style={{ '--arrange-columns': columns(arrange) }}
    >
      <Headers arrange={arrange} />
      <Scenes arrange={arrange} />
    </div>
  );
}
