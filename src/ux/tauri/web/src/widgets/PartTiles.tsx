// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's tabs as tiles, each a part of an instrument where the page places it: its title at its left and what it is at
// its right over its pictures; the one chosen dark. Several tabs may share a tile, each in a cell of its own under the
// tile's head, by its own name, as a kit's drums do. A drag under way marks the tile it came from and the one it would
// land on.
import { CURSOR } from '../classNames';
import type {
  PartDrawing,
  TabTile,
  UiDragDescription,
  UiTabLabel,
  UiTabRow,
  UiTargetId,
} from '../generated/descriptions';
import { dragMarks } from './dragMarks';
import { TileDrawing } from './PartDrawing';

/** The class of the tiles, of one of them, and of the place in it that a tab is chosen on. */
export const PART_TILES = 'part-tiles';
export const PART_TILE = 'part-tile';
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

/** A tab's own part of its tile: its name there, where several share the tile, and its pictures. */
function TileCell({ tiled, cursor, pictures, drag }: { tiled: TiledTab } & Shown) {
  const { tab, tile } = tiled;
  const marks = { chosen: tab.is_chosen, [CURSOR]: tab.target === cursor, unused: tile.is_unused };
  const classes = Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []));
  const own = tile.part === null ? undefined : pictures[tile.part];
  return (
    <div
      class={[TILE_CELL, ...classes, ...dragMarks(tab.target, drag)].join(' ')}
      data-target={tab.target}
      aria-label={tab.title}
    >
      {tile.label === null ? (
        <TileHead tile={tile} />
      ) : (
        <span class="tile-label" title={tile.label}>
          {tile.label}
        </span>
      )}
      <div class="tile-pictures">{own && <TileDrawing drawing={own} level={tile.level_percent} />}</div>
    </div>
  );
}

/** A tile's title, its shorter one in its place where the tiles are narrow, and what its part is. */
function TileHead({ tile }: { tile: TabTile }) {
  return (
    <div class="tile-head">
      <span class="tile-title" title={tile.title}>
        {tile.title}
      </span>
      <span class="tile-title short" title={tile.title}>
        {tile.short_title}
      </span>
      <span class="tile-detail" title={tile.detail}>
        {tile.detail}
      </span>
    </div>
  );
}

/** Where the cursor is, the pictures of the page's parts, and the drag under way. */
type Shown = { cursor: UiTargetId | null; pictures: PicturesByPart; drag: UiDragDescription | null };

export function PartTiles({ tabs, ...shown }: { tabs: UiTabRow } & Shown) {
  const tiles = tilesOf(tabs.labels);
  const rows = rowsUsed(tiles);
  return (
    <nav class={PART_TILES} style={{ '--tile-rows': rows.length }}>
      {tiles.map((sharing) => {
        const [first] = sharing;
        if (!first) {
          return null;
        }
        const { place, tabs_across: across, label } = first.tile;
        const area = `${rows.indexOf(place.row) + 1} / ${place.column + 1} / span ${place.rows} / span ${place.columns}`;
        return (
          <div class={PART_TILE} style={{ gridArea: area, '--cells-across': across }}>
            {label !== null && <TileHead tile={first.tile} />}
            <div class="tile-cells">
              {sharing.map((tiled) => (
                <TileCell tiled={tiled} {...shown} />
              ))}
            </div>
          </div>
        );
      })}
    </nav>
  );
}
