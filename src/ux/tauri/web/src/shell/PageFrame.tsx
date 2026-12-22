// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page region: the path on a strip of glass, a circle in the stripe's color, then a part for each page open from Arrange to the one shown, each part's
// name underlined, a click on it showing its page (3381 A), the strip there on every page, so that nothing under it
// moves from page to page and the glass keeps its top line (the user, 2026-12-14); and the glass, right under it.
// Arrange's glass, or a list's, lies under every details page; a details page's glass slides in over it
// when it opens and away when it closes; the slide never holds back an input, since every input goes to Rust as it
// comes and the glass that leaves takes no pointer. Each glass shows its page's legend at its foot, the one it had as
// it slides away. A dialog stands boxed inside the glass over them all, drawn on it, and may cover the legend (3537).
import { Fragment } from 'preact';
import { useRef, useState } from 'preact/hooks';
import { ARRIVING, GLASS_PAGE, GLASS_STACK, LEAVING, PAGE_CAPTION } from '../classNames';
import {
  KeyRegionValues,
  type UiDetailsDescription,
  type UiDragDescription,
  type UiLegendDescription,
  type UiPageDescription,
  UiPageDescriptionLooks,
  type UiPathDescription,
  type UiSubwindowDescription,
} from '../generated/descriptions';
import { Icon, ICON_DRAWINGS } from '../icons';
import { Details } from '../looks/Details';
import { Look } from '../looks/Look';
import { ColorDot } from './ColorDot';
import { Legend } from './Legend';
import type { PageColor } from './pageColor';
import { Subwindow } from './Subwindow';

type Frame = {
  path: UiPathDescription | null;
  color: PageColor;
  page: UiPageDescription | null;
  legend: UiLegendDescription | null;
  subwindow: UiSubwindowDescription | null;
  drag: UiDragDescription | null;
};

/** The path: a circle in the color the top bar's stripe shows (3394); then each part its words before its name, its
 * name, or the picture shown in its place with the name under the pointer, which a click on shows its page, and its
 * words after, the separator between two parts. */
function Path({ path, color }: { path: UiPathDescription | null; color: PageColor }) {
  return (
    <div class={PAGE_CAPTION}>
      {path && <ColorDot color={color} />}
      {path?.parts.map((part, at) => (
        <Fragment key={part.target}>
          {at > 0 && <span class="path-separator">{path.separator}</span>}
          <span class="path-part">
            {part.caption.label && <span>{part.caption.label}</span>}
            <span class="path-link" data-target={part.target} title={part.caption.icon ? part.caption.name : undefined}>
              {part.caption.icon ? <Icon icon={ICON_DRAWINGS[part.caption.icon]} /> : part.caption.name}
            </span>
            {part.caption.after && <span>{part.caption.after}</span>}
          </span>
        </Fragment>
      ))}
    </div>
  );
}

/** A page's glass in the look it was described in, with the legend at its foot as the page left it. */
type Shown<Page> = { page: Page; legend: UiLegendDescription | null };

export function PageFrame({ path, color, page, legend, subwindow, drag }: Frame) {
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
    <main class="page-frame" data-keys={KeyRegionValues.Page}>
      <Path path={path} color={color} />
      <div class={GLASS_STACK}>
        <div class="glass">
          <div class={GLASS_PAGE}>{under.current && <Look page={under.current.page} drag={drag} />}</div>
          <Legend legend={under.current?.legend ?? null} />
        </div>
        {details && (
          <div class={`glass ${ARRIVING}`} key="details">
            <div class={GLASS_PAGE}>
              <Details details={details} depth={path?.parts.length} drag={drag} />
            </div>
            <Legend legend={legend} />
          </div>
        )}
        {leaving.current && (
          <div class={`glass ${LEAVING}`} onAnimationEnd={left}>
            <div class={GLASS_PAGE}>
              <Details details={leaving.current.page} />
            </div>
            <Legend legend={leaving.current.legend} />
          </div>
        )}
        <Subwindow subwindow={subwindow} />
      </div>
    </main>
  );
}
