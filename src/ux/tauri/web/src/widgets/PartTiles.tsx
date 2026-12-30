// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's tabs as tiles, each a part of an instrument where the page places it: its title at its left and what it is at
// its right over its pictures, a part's type there a field of its own whose list opens under it; the one whose settings
// are in the panel under the tiles is lit. Several tabs may share a tile,
// each in a cell of its own under the tile's head, by its own name, as a kit's drums do. A part with nothing chosen has a
// "+" in place of pictures. A tile that shows its tab's settings shows them in place of pictures, with the buttons at
// their foot: those of the chosen tab to work with, those of another tab to see only, a press there choosing the tile. A
// drag under way marks the tile it came from and the one it would land on.
import { memo } from 'preact/compat';
import { useRef } from 'preact/hooks';
import { CURSOR } from '../classNames';
import {
  type PartDrawing,
  PartDrawingKinds,
  type TabTile,
  type UiDragDescription,
  type UiFieldDescription,
  type UiTabLabel,
  type UiTabRow,
  type UiTargetId,
  type UiTileSettings,
} from '../generated/descriptions';
import { withUnchangedParts } from '../unchangedParts';
import { ButtonBar } from './ButtonBar';
import { dragMarks, dragOf } from './dragMarks';
import { cursorIn, ShownColumn, targetsOf } from './FieldColumn';
import { PickerMark } from './FieldRow';
import { PartDrawn } from './PartDrawing';

/** The class of the tiles, of one of them, of its head, of the place in it that a tab is chosen on, of the tab's name
 * there, of the part's type beside its name, of the one whose settings are in the panel under the tiles, and of the
 * settings a tile shows in place of pictures. */
export const PART_TILES = 'part-tiles';
export const PART_TILE = 'part-tile';
export const TILE_HEAD = 'tile-head';
export const TILE_CELL = 'tile-cell';
export const TILE_LABEL = 'tile-label';
export const TILE_TYPE = 'tile-type';
export const IN_PANEL = 'in-panel';
export const TILE_SETTINGS = 'tile-settings';

/** What an instrument's parts show, by the parts' keys. */
export type PicturesByPart = Record<string, PartDrawing>;

/** A tab with the tile it is chosen on, and whether its name is in the panel under the tiles, as one part's several
 * tabs' are, where the keys' cursor is seen on it. */
type TiledTab = { tab: UiTabLabel; tile: TabTile; isNamedInPanel: boolean };

/** The tabs of a page in the tiles they are chosen on, those that share one together: each in a cell of its own by its
 * name there; and one part's several tabs in one cell, that of the chosen one, else the first's. */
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
      if (tile.label !== null) {
        last.push({ tab, tile, isNamedInPanel: false });
      } else {
        const shown = tab.is_chosen || !last[0] ? { tab, tile } : last[0];
        last[0] = { ...shown, isNamedInPanel: true };
      }
    } else {
      tiles.push([{ tab, tile, isNamedInPanel: false }]);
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

/** A part's type, a place of its own: its name, cut where the tile is narrow, and the mark of its picker, never cut. */
function PartType({ field }: { field: UiFieldDescription }) {
  return (
    <span class={TILE_TYPE} data-target={field.target}>
      <span title={field.value_text}>{field.value_text}</span>
      <PickerMark field={field} />
    </span>
  );
}

/** A part's name in a tile that others share, and at the end of that line its type or what it is. */
function CellName({ tab, tile, label }: { tab: UiTabLabel; tile: TabTile; label: string }) {
  return (
    <span class={TILE_LABEL}>
      <span title={label}>{label}</span>
      {tab.type_field && <PartType field={tab.type_field} />}
      {tile.label_detail !== null && <span class="label-detail">{tile.label_detail}</span>}
    </span>
  );
}

/** The settings a tile shows in place of pictures, and the buttons at their foot, the one the keys' cursor is on ringed;
 * those of a tab not chosen seen only. */
function TileSettings({
  settings,
  cursor,
  isChosen,
}: {
  settings: UiTileSettings;
  cursor: UiTargetId | null;
  isChosen: boolean;
}) {
  const targets = Object.fromEntries(settings.buttons.map(({ target, button }) => [button.action, target]));
  const ringed = settings.buttons.find(({ target }) => target === cursor)?.button.action ?? null;
  return (
    <div class={isChosen ? TILE_SETTINGS : `${TILE_SETTINGS} seen-only`}>
      <div class="tile-columns">
        {settings.columns.map((column) => (
          <ShownColumn column={column} cursor={cursorIn(column, cursor)} isBoxed={false} drag={null} />
        ))}
      </div>
      {settings.buttons.length > 0 && (
        <ButtonBar buttons={settings.buttons.map(({ button }) => button)} cursor={ringed} targets={targets} />
      )}
    </div>
  );
}

/** What a part shows in its tile, its name in place of pictures where it has one, or that nothing is chosen for it. */
function CellPictures({ tiled: { tab, tile }, pictures, isShared, chosen, cursor, slot }: CellShown) {
  const settings = tab.is_chosen ? chosen : tab.settings;
  if (tile.has_settings && settings) {
    return <TileSettings settings={settings} cursor={tab.is_chosen ? cursor : null} isChosen={tab.is_chosen} />;
  }
  if (tile.name !== null) {
    return (
      <div class="tile-pictures named">
        <span class="tile-name" title={tile.name}>
          {tile.name}
        </span>
      </div>
    );
  }
  const drawing = tile.part === null ? undefined : pictures[tile.part];
  if (isEmpty(tile, drawing)) {
    return <div class="tile-pictures empty" />;
  }
  return (
    <div class="tile-pictures">
      {tile.part !== null && drawing && (
        <PartDrawn
          partKey={tile.part}
          drawing={drawing}
          isPlain={isShared}
          isLit={tab.is_chosen || tab.target === cursor}
          isUnused={tile.is_unused}
          level={tile.level_percent}
          slot={slot}
        />
      )}
    </div>
  );
}

/** A tab's own part of its tile: its name there, where several share the tile, and its pictures. */
function TileCell(shown: CellShown) {
  const { tiled, cursor, drag } = shown;
  const { tab, tile, isNamedInPanel } = tiled;
  const marks = {
    chosen: tab.is_chosen,
    [IN_PANEL]: tab.is_chosen && !tile.has_settings,
    [CURSOR]: tab.target === cursor && !isNamedInPanel,
    unused: tile.is_unused,
  };
  const classes = Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []));
  return (
    <div
      class={[TILE_CELL, ...classes, ...dragMarks(tab.target, drag)].join(' ')}
      data-target={tab.target}
      aria-label={tab.title}
    >
      {tile.label === null ? (
        <TileHead tile={tile} type={tab.type_field} />
      ) : (
        <CellName tab={tab} tile={tile} label={tile.label} />
      )}
      <CellPictures {...shown} />
    </div>
  );
}

/** A tile's title, its shorter one in its place where the tiles are narrow, and its part's type or what its part is. */
function TileHead({ tile, type }: { tile: TabTile; type?: UiFieldDescription | undefined }) {
  return (
    <div class={TILE_HEAD}>
      <span class="tile-title" title={tile.title}>
        {tile.title}
      </span>
      <span class="tile-title short" title={tile.title}>
        {tile.short_title}
      </span>
      {type ? (
        <PartType field={type} />
      ) : (
        <span class={tile.is_count ? 'tile-detail count' : 'tile-detail'} title={tile.detail}>
          {tile.detail}
        </span>
      )}
    </div>
  );
}

/** Where the cursor is, the pictures of the page's parts, and the drag under way. */
type Shown = { cursor: UiTargetId | null; pictures: PicturesByPart; drag: UiDragDescription | null } & ChosenShown;
/** The chosen tab's settings, which its tile shows where it shows its settings, and the slot of the Mod Matrix that the
 * cursor is on, which its tile shows in the cursor's color; none for a tile of no tab chosen. */
type ChosenShown = { chosen: UiTileSettings | null; slot: number | null };
/** One tab of a tile, and whether others share the tile. */
type CellShown = Shown & { tiled: TiledTab; isShared: boolean };

/** The tabs of one tile, where it is among the rows that a page has tiles in. */
function Tile({ sharing, rows, ...shown }: { sharing: TiledTab[]; rows: number[] } & Shown) {
  const [first] = sharing;
  if (!first) {
    return null;
  }
  const { place, tabs_across: across, label } = first.tile;
  const area = `${rows.indexOf(place.row) + 1} / ${place.column + 1} / span ${place.rows} / span ${place.columns}`;
  const isShared = label !== null;
  const isOff = isEmpty(first.tile, first.tile.part === null ? undefined : shown.pictures[first.tile.part]);
  return (
    <div class={isOff ? `${PART_TILE} empty` : PART_TILE} style={{ gridArea: area, '--cells-across': across }}>
      {isShared && <TileHead tile={first.tile} />}
      <div class={isShared ? 'tile-cells shared' : 'tile-cells'}>
        {sharing.map((tiled) => (
          <TileCell tiled={tiled} isShared={isShared} {...shown} />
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

/** The places of a chosen tab's settings: its fields' and its buttons'. */
function settingsTargets(settings: UiTileSettings): UiTargetId[] {
  return [...targetsOf(settings.columns), ...settings.buttons.map(({ target }) => target)];
}

/** The chosen tab's settings, the very ones drawn before wherever they are the same, so that a tile showing them is
 * drawn again only where they change. */
function useChosenSettings(chosen: UiTileSettings): UiTileSettings {
  const drawn = useRef<UiTileSettings | null>(null);
  drawn.current = withUnchangedParts(drawn.current, chosen);
  return drawn.current;
}

/** The tiles, the chosen one, where it shows its settings, given the chosen tab's and every place of them that the
 * cursor can be on. */
type TilesShown = { tabs: UiTabRow; chosen: UiTileSettings } & Omit<Shown, 'chosen'>;

export function PartTiles({ tabs, cursor, pictures, drag, chosen, slot }: TilesShown) {
  const { tiles, rows } = useTiles(tabs);
  const settings = useChosenSettings(chosen);
  return (
    <nav class={PART_TILES} style={{ '--tile-rows': rows.length }}>
      {tiles.map((sharing) => {
        const targets = sharing.map(({ tab }) => tab.target);
        const isChosen = sharing.some(({ tab }) => tab.is_chosen);
        const hasSettings = sharing.some(({ tab }) => tab.is_chosen && tab.tile?.has_settings);
        const places = hasSettings ? [...targets, ...settingsTargets(settings)] : targets;
        return (
          <ShownTile
            sharing={sharing}
            rows={rows}
            cursor={cursor !== null && places.includes(cursor) ? cursor : null}
            pictures={pictures}
            drag={dragOf(targets, drag)}
            chosen={hasSettings ? settings : null}
            slot={isChosen ? slot : null}
          />
        );
      })}
    </nav>
  );
}
