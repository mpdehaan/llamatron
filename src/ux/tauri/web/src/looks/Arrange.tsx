// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The arrange look on the glass: the song's grid, scrolling inside the glass while the corner and the tracks' headers
// stay at its top and the Scenes column at its left. The `+` column after each group of tracks adds a track, the `+`
// row under the scenes adds a scene. Lines in darker ink part the headers from the clips and the drum tracks from the
// others. The `+` row is drawn whole, an empty cell under every track. A name too long for its cell is cut with "…" and carries the whole name for the mouse-over; a play button
// turns to stop while its light plays. The corner holds the gear, in its middle, that opens the song's settings; the
// top bar's Play plays the song.
import type { ArrangeCell, ArrangeDescription, LightId, TargetId, TrackGroup } from '../generated/descriptions';
import { ACTION_ICONS, ICONS, Icon } from '../icons';
import { Light } from '../widgets/Light';
import { SCROLL_AREA, useCursorInView } from '../widgets/scrolling';

/** What the column and the row that add a track or a scene show. */
const ADD = '+';

/** The class a thing on the grid takes where the cursor is on it. */
function marked(base: string, target: TargetId, cursor: TargetId | null): string {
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

/** A button that plays, which shows stop instead while its light plays. */
function PlayButton({ target, light }: { target: TargetId; light: LightId }) {
  return (
    <span class="play-button" data-target={target} data-light={light}>
      <span class="play-icon">
        <Icon icon={ICONS.play} />
      </span>
      <span class="stop-icon">
        <Icon icon={ICONS.stop} />
      </span>
    </span>
  );
}

/** The grid's columns: the Scenes column, then each group's tracks followed by its `+` column. */
function columns(arrange: ArrangeDescription): string {
  const groups = arrange.track_groups.map((group) =>
    [...group.tracks.map(() => 'var(--arrange-track-width)'), 'var(--arrange-add-width)'].join(' '),
  );
  return ['var(--arrange-scene-width)', ...groups].join(' ');
}

/** A scene's cells, a list for each group of tracks. */
function byGroup(arrange: ArrangeDescription, cells: ArrangeCell[]): ArrangeCell[][] {
  const groups = arrange.track_groups;
  const first = (at: number) => groups.slice(0, at).reduce((sum, group) => sum + group.tracks.length, 0);
  return groups.map((group, at) => cells.slice(first(at), first(at) + group.tracks.length));
}

/** The class of a track's column's header or cell: the first of the drum tracks has the line that parts them from the
 * others. */
function trackColumn(base: string, group: TrackGroup, at: number): string {
  return group.is_drums && at === 0 ? `${base} drums-start` : base;
}

/** A clip's cell: its name and marks, then its play button and light; nothing in an empty cell. */
function Cell({ cell, base, cursor }: { cell: ArrangeCell; base: string; cursor: TargetId | null }) {
  return (
    <div class={marked(base, cell.target, cursor)} data-target={cell.target}>
      {cell.clip && (
        <>
          <span class="line">
            <Name text={cell.clip.name} />
            <span class="marks">{cell.clip.marks}</span>
          </span>
          <span class="line">
            <PlayButton target={cell.clip.play} light={cell.clip.light} />
            <Light light={cell.clip.light} />
          </span>
        </>
      )}
    </div>
  );
}

function Headers({ arrange }: { arrange: ArrangeDescription }) {
  const { corner, cursor } = arrange;
  return (
    <>
      <div class={marked('corner', corner.target, cursor)} data-target={corner.target} title={arrange.song_settings?.hint}>
        {arrange.song_settings && ACTION_ICONS.SongSettings && <Icon icon={ACTION_ICONS.SongSettings} />}
      </div>
      {arrange.track_groups.map((group) => (
        <>
          {group.tracks.map((track, at) => (
            <div class={marked(trackColumn('track-header', group, at), track.target, cursor)} data-target={track.target}>
              <Name text={track.name} />
              <Light light={track.light} />
            </div>
          ))}
          <div class={marked('track-header add', group.add_track, cursor)} data-target={group.add_track}>
            {ADD}
          </div>
        </>
      ))}
    </>
  );
}

function Scenes({ arrange }: { arrange: ArrangeDescription }) {
  const { cursor } = arrange;
  return (
    <>
      {arrange.scenes.map(({ header, cells }) => (
        <>
          <div class={marked('scene-header', header.target, cursor)} data-target={header.target}>
            <span class="line">
              <span class="number">{header.number}</span>
              <Name text={header.name} />
              <span class="length">{header.length_text}</span>
            </span>
            <span class="line">
              <PlayButton target={header.play} light={header.light} />
              <Light light={header.light} />
            </span>
          </div>
          {byGroup(arrange, cells).map((groupCells, group) => (
            <>
              {groupCells.map((cell, at) => (
                <Cell cell={cell} base={trackColumn('clip-cell', arrange.track_groups[group], at)} cursor={cursor} />
              ))}
              <div class="clip-cell add" />
            </>
          ))}
        </>
      ))}
      <div class={marked('scene-header add', arrange.add_scene, cursor)} data-target={arrange.add_scene}>
        {ADD}
      </div>
      {arrange.track_groups.map((group) => (
        <>
          {group.tracks.map((_, at) => (
            <div class={trackColumn('clip-cell', group, at)} />
          ))}
          <div class="clip-cell add" />
        </>
      ))}
    </>
  );
}

export function Arrange({ arrange }: { arrange: ArrangeDescription }) {
  const area = useCursorInView(arrange.cursor);
  return (
    <div class={`${SCROLL_AREA} arrange-grid`} ref={area} style={{ '--arrange-columns': columns(arrange) }}>
      <Headers arrange={arrange} />
      <Scenes arrange={arrange} />
    </div>
  );
}
