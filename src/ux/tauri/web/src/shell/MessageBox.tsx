// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the last input told, in a small box at the foot of the page, in its middle, until the next input: the one line
// of every page with no button but the legend's own; it takes no key and no press.
import { STATUS } from '../classNames';
import type { GlassColor, StatusMessage } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { CutPath } from '../widgets/CutText';

/** The message in its color, a refusal in reverse video with its mark; nothing where nothing is told. */
export function MessageBox({ status, color }: { status: StatusMessage | null; color: GlassColor }) {
  return status?.text ? (
    <div class={status.is_refusal ? `${STATUS} refusal` : STATUS} data-glass={color}>
      {status.is_refusal && <Icon icon={ICONS.refusal} />}
      <CutPath text={status.text} />
    </div>
  ) : null;
}
