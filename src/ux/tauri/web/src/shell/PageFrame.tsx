// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the page's part of the glass shows, under the line over the page (ContextBar.tsx).
// Arrange's glass, or a list's, lies under every details page; a details page's glass slides in over it
// when it opens, and the very same glass, nothing on it drawn again, slides away when it closes; the slide never delays
// an input, since every input goes to Rust as it comes and the glass that leaves takes no pointer. Each glass shows its
// page's legend at its foot, the one it had as it slides away, and is drawn again only where what it shows is another
// than before. The squares beside the legend are over them all, at one spot. A dialog is boxed inside the glass over them
// all, drawn on it, and may cover the legend and its squares (3537).
import { memo } from 'preact/compat';
import { useRef, useState } from 'preact/hooks';
import { ARRIVING, GLASS_PAGE, LEAVING } from '../classNames';
import {
  type ClipPicture,
  type UiDetailsDescription,
  type UiDragDescription,
  type UiLegendDescription,
  type UiPageDescription,
  UiPageDescriptionLooks,
  type UiSubwindowDescription,
  type VisitId,
} from '../generated/descriptions';
import { Details } from '../looks/Details';
import { Look } from '../looks/Look';
import type { PicturesByPart } from '../widgets/PartTiles';
import { Legend, LegendSquares } from './Legend';
import { Subwindow } from './Subwindow';

type Frame = {
  visit: VisitId | undefined;
  page: UiPageDescription | null;
  pictures: Record<string, ClipPicture>;
  partPictures: PicturesByPart;
  legend: UiLegendDescription | null;
  subwindow: UiSubwindowDescription | null;
  drag: UiDragDescription | null;
};

/** A page's glass in the look it was described in, with the legend at its foot as the page left it. */
type Shown<Page> = { page: Page; legend: UiLegendDescription | null };

/** A details page's glass: which opening of a page it shows, how many glasses opened before it left the last one, which
 * tells it from one that opens while another slides away, and whether it slides away. */
type DetailsGlass = Shown<UiDetailsDescription> & { visit: VisitId | undefined; opening: number; isLeaving: boolean };

/** What each glass shows, drawn again only where it is another than before. */
const ShownLook = memo(Look);
const ShownDetails = memo(Details);
const ShownLegend = memo(Legend);

/** The glass of the details page shown, or of the last one shown while it slides away, given the one before it. */
function nextGlass(
  before: DetailsGlass | null,
  shown: (Shown<UiDetailsDescription> & Pick<DetailsGlass, 'visit'>) | null,
): DetailsGlass | null {
  if (!shown) {
    return before && { ...before, isLeaving: true };
  }
  const opening = before?.isLeaving ? before.opening + 1 : (before?.opening ?? 0);
  return { ...shown, opening, isLeaving: false };
}

export function PageFrame({ visit, page, pictures, partPictures, legend, subwindow, drag }: Frame) {
  const details = page?.look === UiPageDescriptionLooks.Details ? page : null;
  const under = useRef<Shown<UiPageDescription> | null>(null);
  const over = useRef<DetailsGlass | null>(null);
  const [, settle] = useState(0);
  if (page && !details) {
    under.current = { page, legend };
  }
  over.current = nextGlass(over.current, details && { page: details, legend, visit });
  const glass = over.current;
  const left = () => {
    over.current = null;
    settle((count) => count + 1);
  };
  return (
    <>
      <div class="glass">
        <div class={GLASS_PAGE}>
          {under.current && <ShownLook page={under.current.page} pictures={pictures} drag={details ? null : drag} />}
        </div>
        <ShownLegend legend={under.current?.legend ?? null} />
      </div>
      {glass && (
        <div
          class={`glass ${glass.isLeaving ? LEAVING : ARRIVING}`}
          key={glass.opening}
          data-visit={glass.visit}
          onAnimationEnd={glass.isLeaving ? left : undefined}
        >
          <div class={GLASS_PAGE}>
            <ShownDetails
              details={glass.page}
              visit={glass.visit}
              pictures={partPictures}
              drag={glass.isLeaving ? null : drag}
            />
          </div>
          <ShownLegend legend={glass.legend} />
        </div>
      )}
      <LegendSquares squares={legend?.squares ?? []} />
      <Subwindow subwindow={subwindow} />
    </>
  );
}
