// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's tabs as tiles, each a part of an instrument where the page places it: its title at its left and what it is at
// its right over its pictures; the one chosen dark, a line from it to the panel under the tiles. Several tabs may share a
// tile, each in a cell of its own under the tile's head, by its own name, as a kit's drums do. A part with nothing chosen
// has a "+" in place of pictures. A drag under way marks the tile it came from and the one it would land on.
import { memo } from 'preact/compat';
import { useRef } from 'preact/hooks';
import { CURSOR } from '../classNames';
import {
  type PartDrawing,
  PartDrawingKinds,
  type TabTile,
  type UiDragDescription,
  type UiTabLabel,
  type UiTabRow,
  type UiTargetId,
} from '../generated/descriptions';
import { withUnchangedParts } from '../unchangedParts';
import { dragMarks, dragOf } from './dragMarks';
import { PartDrawn } from './PartDrawing';

/** The class of the tiles, of one of them, of its head, and of the place in it that a tab is chosen on. */
export const PART_TILES = 'part-tiles';
export const PART_TILE = 'part-tile';
export const TILE_HEAD = 'tile-head';
export const TILE_CELL = 'tile-cell';

/** What an instrument's parts show, by the parts' keys. */
export type PicturesByPart = Record<string, PartDrawing>;

/** A tab with the tile it is chosen on. */
type TiledTab = { tab: UiTabLabel; tile: TabTile };

/** The tabs of a page in the tiles they are chosen on, those that share one together. */
function tilesOf(tabs: UiTabLabel[]): TiledTab[][] {
  const tiles: TiledTab[][] = [];
  for (const tab of tabs) {
    const { tile } = tab;
    if (!tile) {
      continue;
    }
    const last = tiles.at(-1);
    const lastPlace = last?.[0]?.tile.place;
    if (last && lastPlace?.row === tile.place.row && lastPlace.column === tile.place.column) {
      last.push({ tab, tile });
    } else {
      tiles.push([{ tab, tile }]);
    }
  }
  return tiles;
}

/** The rows of tiles a page has any tile in, from the top: one that no tile is in takes no room. */
function rowsUsed(tiles: TiledTab[][]): number[] {
  const covered = tiles
    .flat()
    .flatMap(({ tile: { place } }) => Array.from({ length: place.rows }, (_, at) => place.row + at));
  return [...new Set(covered)].sort((one, other) => one - other);
}

/** Whether a page shows its tabs as tiles. */
export const hasTiles = (tabs: UiTabRow) => tabs.labels.some((tab) => tab.tile !== undefined);

/** Whether a tile shows that nothing is chosen for its part, as the Mod Matrix's does while it has no route. */
const isEmpty = (tile: TabTile, drawing: PartDrawing | undefined) =>
  tile.is_empty || (drawing?.kind === PartDrawingKinds.Flows && drawing.drawn.flows.length === 0);

/** A part's name in a tile that others share, and what it is at the end of that line. */
function CellName({ tile, label }: { tile: TabTile; label: string }) {
  return (
    <span class="tile-label">
      <span title={label}>{label}</span>
      {tile.label_detail !== null && <span class="label-detail">{tile.label_detail}</span>}
    </span>
  );
}

/** What a part shows in its tile, or that nothing is chosen for it; drawn anew where the tile turns dark or light. */
function CellPictures({ tiled: { tab, tile }, pictures, isShared, isTurned }: CellShown) {
  const drawing = tile.part === null ? undefined : pictures[tile.part];
  if (isEmpty(tile, drawing)) {
    return <div class="tile-pictures empty" />;
  }
  return (
    <div class="tile-pictures">
      {tile.part !== null && drawing && (
        <PartDrawn
          key={String(isTurned)}
          partKey={tile.part}
          drawing={drawing}
          isPlain={isShared}
          isChosen={tab.is_chosen}
          isUnused={tile.is_unused}
          level={tile.level_percent}
        />
      )}
    </div>
  );
}

/** A tab's own part of its tile: its name there, where several share the tile, and its pictures. */
function TileCell(shown: CellShown) {
  const { tiled, cursor, drag, isShared } = shown;
  const { tab, tile } = tiled;
  const marks = {
    chosen: tab.is_chosen,
    [CURSOR]: tab.target === cursor,
    unused: tile.is_unused,
    numbered: isShared && tile.label_detail === null,
  };
  const classes = Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []));
  return (
    <div
      class={[TILE_CELL, ...classes, ...dragMarks(tab.target, drag)].join(' ')}
      data-target={tab.target}
      aria-label={tab.title}
    >
      {tile.label === null ? <TileHead tile={tile} /> : <CellName tile={tile} label={tile.label} />}
      <CellPictures {...shown} />
    </div>
  );
}

/** A tile's title, its shorter one in its place where the tiles are narrow, and what its part is. */
function TileHead({ tile }: { tile: TabTile }) {
  return (
    <div class={TILE_HEAD}>
      <span class="tile-title" title={tile.title}>
        {tile.title}
      </span>
      <span class="tile-title short" title={tile.title}>
        {tile.short_title}
      </span>
      <span class={tile.is_count ? 'tile-detail count' : 'tile-detail'} title={tile.detail}>
        {tile.detail}
      </span>
    </div>
  );
}

/** Where the cursor is, the pictures of the page's parts, and the drag under way. */
type Shown = { cursor: UiTargetId | null; pictures: PicturesByPart; drag: UiDragDescription | null };
/** One tab of a tile: whether others share the tile, and whether the tile is dark, one of its tabs chosen. */
type CellShown = Shown & { tiled: TiledTab; isShared: boolean; isTurned: boolean };

/** The tabs of one tile, where it is among the rows that a page has tiles in. */
function Tile({ sharing, rows, ...shown }: { sharing: TiledTab[]; rows: number[] } & Shown) {
  const [first] = sharing;
  if (!first) {
    return null;
  }
  const { place, tabs_across: across, label } = first.tile;
  const row = rows.indexOf(place.row);
  const area = `${row + 1} / ${place.column + 1} / span ${place.rows} / span ${place.columns}`;
  const isShared = label !== null;
  const isTurned = sharing.some(({ tab }) => tab.is_chosen);
  const marks = {
    chosen: isTurned,
    empty: isEmpty(first.tile, first.tile.part === null ? undefined : shown.pictures[first.tile.part]),
    'at-left': place.column === 0,
  };
  const classes = Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []));
  const measures = { '--cells-across': across, '--rows': place.rows, '--rows-below': rows.length - row - place.rows };
  return (
    <div class={[PART_TILE, ...classes].join(' ')} style={{ gridArea: area, ...measures }}>
      {isShared && <TileHead tile={first.tile} />}
      <div class={isShared ? 'tile-cells shared' : 'tile-cells'}>
        {sharing.map((tiled) => (
          <TileCell tiled={tiled} isShared={isShared} isTurned={isTurned} {...shown} />
        ))}
      </div>
    </div>
  );
}

/** A tile drawn again only where its tabs, its pictures or the rows are others than those drawn, or the cursor or a drag
 * enters it, moves in it or leaves it. */
const ShownTile = memo(Tile);

/** The tiles of a page with the rows they are in, the very ones drawn before wherever they are the same. */
function useTiles(tabs: UiTabRow): { tiles: TiledTab[][]; rows: number[] } {
  const drawn = useRef<{ tiles: TiledTab[][]; rows: number[] } | null>(null);
  const tiles = tilesOf(tabs.labels);
  drawn.current = withUnchangedParts(drawn.current, { tiles, rows: rowsUsed(tiles) });
  return drawn.current;
}

export function PartTiles({ tabs, cursor, pictures, drag }: { tabs: UiTabRow } & Shown) {
  const { tiles, rows } = useTiles(tabs);
  return (
    <nav class={PART_TILES} style={{ '--tile-rows': rows.length }}>
      {tiles.map((sharing) => {
        const targets = sharing.map(({ tab }) => tab.target);
        return (
          <ShownTile
            sharing={sharing}
            rows={rows}
            cursor={cursor !== null && targets.includes(cursor) ? cursor : null}
            pictures={pictures}
            drag={dragOf(targets, drag)}
          />
        );
      })}
    </nav>
  );
}
