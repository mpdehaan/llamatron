// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the last input told, in a small box on the line of the legend, in the middle of the page, until the next input:
// the one line at the foot of every page with no button but the legend's own; it takes no key and no press.
import { STATUS } from '../classNames';
import type { StatusMessage } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { CutPath } from '../widgets/CutText';

/** The message, a refusal in reverse video with its mark; nothing where nothing is told. */
export function MessageBox({ status }: { status: StatusMessage | null }) {
  return status?.text ? (
    <div class={status.is_refusal ? `${STATUS} refusal` : STATUS}>
      {status.is_refusal && <Icon icon={ICONS.refusal} />}
      <CutPath text={status.text} />
    </div>
  ) : null;
}
