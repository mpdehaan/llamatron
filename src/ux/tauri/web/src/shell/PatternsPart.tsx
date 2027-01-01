// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the window of the set's patterns shows between its title and its buttons: at the left the list that sorts the
// patterns, under the buttons of what it sorts them by; at the right the box that searches them, over a tile for each
// pattern found, drawn as a clip is on Arrange, and the facts of the one that the cursor is on.
import { memo } from 'preact/compat';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { send } from '../bridge';
import { CURSOR } from '../classNames';
import {
  type ClipPicture as Picture,
  type UiAddingButton,
  type UiDragDescription,
  type UiListDescription,
  type UiPatternFacts,
  type UiPatternsPart,
  type UiPatternTile,
  type UiTargetId,
  type UiTextBox,
  UiUserInputKinds,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { BoxButtons } from '../widgets/BoxButtons';
import { ClipTile, Name } from '../widgets/ClipTile';
import { boxMarks } from '../widgets/dragMarks';
import { fitAndWatch } from '../widgets/fitting';
import { GlassTable } from '../widgets/GlassTable';
import { BoxPlayHead } from '../widgets/PlayHead';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { AREA_END } from '../widgets/scrolling';
import { KeysBox } from './DialogBox';

/** A tile's class, which gives its size to a copy of it on the pointer too. */
const PATTERN_TILE = 'pattern-tile';
/** How many times the line crosses a tile while its pattern plays once. */
const TILE_PASSES = 1;

type UiTileShown = { tile: UiPatternTile; picture: Picture | undefined; hint: string; marks: string };

function Tile({ tile, picture, hint, marks }: UiTileShown) {
  const line = (
    <>
      <Name text={tile.name} target={tile.rename} />
      <span class="marks">
        <Icon icon={ICON_DRAWINGS[tile.icon]} />
      </span>
    </>
  );
  return (
    <ClipTile
      classes={`clip-cell ${PATTERN_TILE} ${marks}`}
      target={tile.target}
      light={tile.light}
      play={tile.play}
      hint={hint}
      picture={picture}
      line={line}
    >
      {tile.light !== null && <BoxPlayHead light={tile.light} passes={TILE_PASSES} />}
    </ClipTile>
  );
}

/** A tile, drawn again only where its description, its picture or its marks are others than before. */
const ShownTile = memo(Tile);

/** A place that adds, its words in the type of names. */
function Adding({ button, classes, cursor }: { button: UiAddingButton; classes: string; cursor: UiTargetId | null }) {
  return (
    <div class={button.target === cursor ? `${classes} ${CURSOR}` : classes} data-target={button.target}>
      <span class="name">{button.title}</span>
    </div>
  );
}

/** How many columns the room has for tiles, which Rust moves the cursor up and down by. */
function columnsOf(area: HTMLElement): number {
  return getComputedStyle(area).gridTemplateColumns.split(' ').length;
}

type UiTilesShown = { part: UiPatternsPart; pictures: Record<string, Picture>; drag: UiDragDescription | null };

function Tiles({ part, pictures, drag }: UiTilesShown) {
  const area = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const tiles = area.current;
    if (!tiles) {
      return undefined;
    }
    return fitAndWatch(tiles, () => {
      send({ kind: UiUserInputKinds.TilesRoom, columns: columnsOf(tiles) });
    });
  }, []);
  return (
    <ScrollFrame
      frame={{ class: 'pattern-tiles' }}
      area={{ class: 'arrange-grid' }}
      areaRef={area}
      cursor={part.cursor}
      end={AREA_END.Anywhere}
    >
      {part.tiles.map((tile) => (
        <ShownTile
          key={tile.name}
          tile={tile}
          picture={pictures[tile.name]}
          hint={part.play_hint}
          marks={boxMarks(tile.target, part.cursor, drag)}
        />
      ))}
      {part.new_pattern && <Adding button={part.new_pattern} classes="add" cursor={part.cursor} />}
    </ScrollFrame>
  );
}

/** Two lines about what the cursor is on. */
function Facts({ facts }: { facts: UiPatternFacts }) {
  return (
    <div class="pattern-facts">
      <div>
        <span class="name">{facts.name}</span>
        {facts.facts}
      </div>
      <div>{facts.uses}</div>
    </div>
  );
}

type UiPatternsShown = UiTilesShown & { list: UiListDescription; box: UiTextBox; isUnderQuestion: boolean };

export function PatternsPart({ part, list, box, isUnderQuestion, pictures, drag }: UiPatternsShown) {
  return (
    <>
      <div class="pattern-lists">
        <BoxButtons buttons={part.views} cursor={part.cursor} />
        <ScrollFrame frame={{ class: 'pattern-rows' }} cursor={list.cursor} end={AREA_END.Anywhere}>
          <GlassTable list={list} cursor={list.cursor} drag={drag} />
          {part.add_group && <Adding button={part.add_group} classes="table-row" cursor={part.cursor} />}
        </ScrollFrame>
      </div>
      <div class="found-patterns">
        <div class="pattern-search">
          <KeysBox box={box} hasKeys={part.has_search_keys && !isUnderQuestion} placeholder={part.search_placeholder} />
          <span class="name">{part.heading}</span>
        </div>
        <Tiles part={part} pictures={pictures} drag={drag} />
        <Facts facts={part.facts} />
      </div>
    </>
  );
}
