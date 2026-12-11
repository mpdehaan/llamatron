// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How the page is built into dist/, which the program embeds when it compiles. The fonts' folder is copied whole, so
// each font ships with its license file.
import preact from '@preact/preset-vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [preact()],
  publicDir: 'fonts',
  build: { target: 'safari16', outDir: 'dist', emptyOutDir: true },
});
