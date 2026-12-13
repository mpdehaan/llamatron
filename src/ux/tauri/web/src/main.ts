// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page: the window's description, asked for once and then after every input, drawn as it is given.
import '../styles/tokens.css';
import '../styles/glass.css';
import '../styles/shell.css';
import '../styles/widgets.css';
import '../styles/boot.css';
import { apply } from './apply';
import { connect } from './bridge';
import { openDoor } from './end_to_end/door';
import { listenForInputs } from './input';
import { watchLights } from './lights';
import { listenForBoot } from './shell/Boot';

listenForBoot();
listenForInputs();
openDoor();
void connect((description) => {
  apply(description);
  watchLights();
});
