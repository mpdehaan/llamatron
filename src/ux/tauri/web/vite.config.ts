// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How the page is built, which the program embeds when it compiles: into dist_app/ for llamatron, and into dist/ with
// the tests' door (`npm run build-for-tests`). The fonts' folder is copied whole, so each font ships with its license
// file.
import preact from '@preact/preset-vite';
import { defineConfig } from 'vite';

export default defineConfig(({ mode }) => ({
  plugins: [preact()],
  publicDir: 'fonts',
  build: { target: 'safari16', outDir: mode === 'test' ? 'dist' : 'dist_app', emptyOutDir: true },
}));
