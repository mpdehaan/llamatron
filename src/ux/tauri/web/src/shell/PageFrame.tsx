// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the page's part of the glass shows, under the line over the page (ContextBar.tsx).
// Arrange's glass, or a list's, lies under every details page, whose own glass covers it. Each glass shows its page's
// legend at its foot, and is drawn again only where what it shows is another than before. The squares beside the legend
// are over them all, at one spot. A dialog is drawn over them all, centered on the window, and may cover the legend and
// its squares (3537).
import { memo } from 'preact/compat';
import { useRef } from 'preact/hooks';
import { GLASS_PAGE } from '../classNames';
import {
  type ClipPicture,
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
type Shown = { page: UiPageDescription; legend: UiLegendDescription | null };

/** What each glass shows, drawn again only where it is another than before. */
const ShownLook = memo(Look);
const ShownDetails = memo(Details);
const ShownLegend = memo(Legend);

export function PageFrame({ visit, page, pictures, partPictures, legend, subwindow, drag }: Frame) {
  const details = page?.look === UiPageDescriptionLooks.Details ? page : null;
  const under = useRef<Shown | null>(null);
  if (page && !details) {
    under.current = { page, legend };
  }
  return (
    <>
      <div class="glass">
        <div class={GLASS_PAGE}>
          {under.current && <ShownLook page={under.current.page} pictures={pictures} drag={details ? null : drag} />}
        </div>
        <ShownLegend legend={under.current?.legend ?? null} />
      </div>
      {details && (
        <div class="glass" data-visit={visit}>
          <div class={GLASS_PAGE}>
            <ShownDetails details={details} visit={visit} pictures={partPictures} drag={drag} />
          </div>
          <ShownLegend legend={legend} />
        </div>
      )}
      <LegendSquares squares={legend?.squares ?? []} />
      <Subwindow subwindow={subwindow} />
    </>
  );
}
