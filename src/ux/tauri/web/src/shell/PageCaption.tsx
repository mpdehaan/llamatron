// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The strip of glass over the page, there on every page, so that nothing under it moves from page to page and the glass
// keeps its top line: at its left the path, a part for each page open from Arrange to the one shown, and at its right end
// the status. The styles give each its room (shell.css): a text there is no room for is cut with "…".
import { Fragment } from 'preact';
import { CUT_TEXT, PAGE_CAPTION, PATH, STATUS, STATUS_ROOM, STATUS_SEPARATOR } from '../classNames';
import type { StatusMessage, UiPathDescription } from '../generated/descriptions';
import { ICONS, ICON_DRAWINGS, Icon } from '../icons';
import { CutText } from '../widgets/CutText';
import { ColorDot } from './ColorDot';
import type { PageColor } from './pageColor';

/** The path: a circle in the page's color (3394); then each part its words before its name, its name underlined, or the
 * picture shown in its place with the name under the pointer, which a click on shows its page (3381 A), and its words
 * after, the separator between two parts; the whole path under the pointer. */
function Path({ path, color }: { path: UiPathDescription; color: PageColor }) {
  return (
    <span class={PATH} title={path.text}>
      <ColorDot color={color} />
      {path.parts.map((part, at) => (
        <Fragment key={part.target}>
          {at > 0 && <span class="path-separator">{path.separator}</span>}
          <span class="path-part">
            {part.caption.label && <span class={`${CUT_TEXT} path-label`}>{part.caption.label}</span>}
            <span
              class={`${CUT_TEXT} path-link`}
              data-target={part.target}
              title={part.caption.icon ? part.caption.name : undefined}
            >
              {part.caption.icon ? <Icon icon={ICON_DRAWINGS[part.caption.icon]} /> : part.caption.name}
            </span>
            {part.caption.after && <span class={`${CUT_TEXT} path-after`}>{part.caption.after}</span>}
          </span>
        </Fragment>
      ))}
    </span>
  );
}

/** The status: what the last input told, a refusal inverted with its mark. */
function Status({ status }: { status: StatusMessage }) {
  return (
    <span class={status.is_refusal ? `${STATUS} refusal` : STATUS}>
      {status.is_refusal && <Icon icon={ICONS.refusal} />}
      <CutText text={status.text} />
    </span>
  );
}

/** The room between the path and the status, holding the separator, which shows where the room is narrow. */
function StatusRoom({ separator }: { separator: string }) {
  return (
    <span class={STATUS_ROOM}>
      <span class={STATUS_SEPARATOR}>{separator}</span>
    </span>
  );
}

type Caption = { path: UiPathDescription | null; color: PageColor; status: StatusMessage | null };

export function PageCaption({ path, color, status }: Caption) {
  return (
    <div class={PAGE_CAPTION}>
      {path && <Path path={path} color={color} />}
      {status?.text && <StatusRoom separator={path?.status_separator ?? ''} />}
      {status?.text && <Status status={status} />}
    </div>
  );
}
