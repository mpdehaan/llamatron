// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A picture printed under the glass (UX-96), one way wherever it stands: drawn smooth in its solid shades at the lower
// right of its area, behind everything the area shows; on a page with the page's kind in words, in the glass's own type
// and full ink, standing inside the bottom of the picture, and shown only while it covers none of the page's text, so
// that it never covers a field: where the page leaves it no room, it is left out.
import type { RefObject } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { ARTWORK_DRAWINGS } from '../artwork';
import { GAUGE, PART_PANEL, TOGGLE } from '../classNames';
import type { Artwork as Picture, PageArtwork as Labelled } from '../generated/descriptions';

/** The class that marks the artwork, whose own words the room it needs leaves out. */
export const ARTWORK_CLASS = 'artwork';

/** The places a picture stands in: the sidebar's square, and a page's wider box with its words. */
const PLACES = { Sidebar: 'sidebar-artwork', Page: 'page-artwork' } as const;

/** The picture alone, scaled to the width the style sheet gives it, its height following. */
export function ArtworkDrawing({ picture }: { picture: Picture }) {
  const drawing = ARTWORK_DRAWINGS[picture];
  const clipId = (at: number) => `artwork-${picture}-${at}`;
  return (
    <svg class="artwork-drawing" viewBox={`0 0 ${drawing.width} ${drawing.height}`} aria-hidden="true">
      <defs>
        {drawing.clips.map((clip, at) => (
          <clipPath id={clipId(at)}>
            <path d={clip} />
          </clipPath>
        ))}
      </defs>
      {drawing.shapes.map((shape) => (
        <path
          d={shape.d}
          class={`${shape.tone} ${shape.line ? 'stroked' : 'filled'}`}
          stroke-width={shape.line?.width}
          data-round={shape.line?.isRound || undefined}
          clip-path={shape.clip === null ? undefined : `url(#${clipId(shape.clip)})`}
        />
      ))}
    </svg>
  );
}

/** A sidebar mode's picture, at the foot of its list and behind it. */
export function SidebarArtwork({ picture }: { picture: Picture }) {
  return (
    <div class={`${ARTWORK_CLASS} ${PLACES.Sidebar}`}>
      <ArtworkDrawing picture={picture} />
    </div>
  );
}

/** Whether two boxes share any room. */
function isOverlapping(one: DOMRect, other: DOMRect): boolean {
  return one.left < other.right && other.left < one.right && one.top < other.bottom && other.top < one.bottom;
}

/** What an area shows besides its texts: each shape of its drawings and icons, its text boxes, toggles and gauges, and
 * the panel under a page's tiles. */
const SHOWN = `svg:not(.artwork-drawing) *, input, .${TOGGLE}, .${GAUGE}, .${PART_PANEL}`;

/** The boxes of every text an area shows outside the artwork, and of everything else it shows, each measured only when it
 * is asked for. */
function* shownBoxes(area: HTMLElement): Generator<DOMRect, void> {
  const texts = document.createTreeWalker(area, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  for (let text = texts.nextNode(); text; text = texts.nextNode()) {
    if (text.parentElement?.closest(`.${ARTWORK_CLASS}`) || !text.textContent?.trim()) {
      continue;
    }
    range.selectNodeContents(text);
    yield* range.getClientRects();
  }
  for (const element of area.querySelectorAll(SHOWN)) {
    yield element.getBoundingClientRect();
  }
}

/** Whether the artwork has room on its page: whether it is inside its area and covers none of what the page shows, the
 * first thing it would cover being the answer. */
function hasRoom(artwork: HTMLElement): boolean {
  const area = artwork.parentElement;
  if (!area) {
    return false;
  }
  const own = artwork.getBoundingClientRect();
  if (own.top < area.getBoundingClientRect().top) {
    return false;
  }
  for (const box of shownBoxes(area)) {
    if (isOverlapping(box, own)) {
      return false;
    }
  }
  return true;
}

/** Whether the artwork has room, asked again after every drawing of the page and whenever the page's area changes
 * size. */
function useRoom(artwork: RefObject<HTMLElement | null>): boolean {
  const [isRoomy, setRoomy] = useState(false);
  useLayoutEffect(() => {
    const element = artwork.current;
    if (element) {
      setRoomy(hasRoom(element));
    }
  });
  useLayoutEffect(() => {
    const area = artwork.current?.parentElement;
    if (!area) {
      return undefined;
    }
    const watcher = new ResizeObserver(() => {
      if (artwork.current) {
        setRoomy(hasRoom(artwork.current));
      }
    });
    watcher.observe(area);
    return () => {
      watcher.disconnect();
    };
  }, []);
  return isRoomy;
}

/** A page's picture with the page's kind in words, at the page's lower right, shown where it has room. */
export function PageArtwork({ artwork }: { artwork: Labelled }) {
  const box = useRef<HTMLDivElement>(null);
  const isRoomy = useRoom(box);
  return (
    <div class={`${ARTWORK_CLASS} ${PLACES.Page}`} ref={box} data-unseen={isRoomy ? undefined : true}>
      <ArtworkDrawing picture={artwork.picture} />
      <span class="artwork-label">{artwork.label}</span>
    </div>
  );
}
