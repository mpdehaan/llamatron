// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the page's glass shows, right under the path's strip (PageCaption.tsx).
// Arrange's glass, or a list's, lies under every details page; a details page's glass slides in over it
// when it opens and away when it closes; the slide never holds back an input, since every input goes to Rust as it
// comes and the glass that leaves takes no pointer. Each glass shows its page's legend at its foot, the one it had as
// it slides away. A dialog stands boxed inside the glass over them all, drawn on it, and may cover the legend (3537).
import { useRef, useState } from 'preact/hooks';
import { ARRIVING, GLASS_PAGE, LEAVING } from '../classNames';
import {
  type ClipPicture,
  type UiDetailsDescription,
  type UiDragDescription,
  type UiLegendDescription,
  type UiPageDescription,
  UiPageDescriptionLooks,
  type UiPathDescription,
  type UiSubwindowDescription,
} from '../generated/descriptions';
import { Details } from '../looks/Details';
import { Look } from '../looks/Look';
import type { PicturesByPart } from '../widgets/PartTiles';
import { Legend } from './Legend';
import { Subwindow } from './Subwindow';

type Frame = {
  path: UiPathDescription | null;
  page: UiPageDescription | null;
  pictures: Record<string, ClipPicture>;
  partPictures: PicturesByPart;
  legend: UiLegendDescription | null;
  subwindow: UiSubwindowDescription | null;
  drag: UiDragDescription | null;
};

/** A page's glass in the look it was described in, with the legend at its foot as the page left it. */
type Shown<Page> = { page: Page; legend: UiLegendDescription | null };

export function PageFrame({ path, page, pictures, partPictures, legend, subwindow, drag }: Frame) {
  const details = page?.look === UiPageDescriptionLooks.Details ? page : null;
  const under = useRef<Shown<UiPageDescription> | null>(null);
  const before = useRef<Shown<UiDetailsDescription> | null>(null);
  const leaving = useRef<Shown<UiDetailsDescription> | null>(null);
  const [, settle] = useState(0);
  if (page && !details) {
    under.current = { page, legend };
  }
  if (details) {
    leaving.current = null;
  } else if (before.current) {
    leaving.current = before.current;
  }
  before.current = details && { page: details, legend };
  const left = () => {
    leaving.current = null;
    settle((count) => count + 1);
  };
  return (
    <>
      <div class="glass">
        <div class={GLASS_PAGE}>
          {under.current && <Look page={under.current.page} pictures={pictures} drag={details ? null : drag} />}
        </div>
        <Legend legend={under.current?.legend ?? null} />
      </div>
      {details && (
        <div class={`glass ${ARRIVING}`} key="details">
          <div class={GLASS_PAGE}>
            <Details details={details} depth={path?.parts.length} pictures={partPictures} drag={drag} />
          </div>
          <Legend legend={legend} />
        </div>
      )}
      {leaving.current && (
        <div class={`glass ${LEAVING}`} onAnimationEnd={left}>
          <div class={GLASS_PAGE}>
            <Details details={leaving.current.page} pictures={partPictures} />
          </div>
          <Legend legend={leaving.current.legend} />
        </div>
      )}
      <Subwindow subwindow={subwindow} />
    </>
  );
}
