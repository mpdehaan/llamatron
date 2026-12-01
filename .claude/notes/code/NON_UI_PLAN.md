# Steps for the Code Outside the Tracker

The agreed steps of OTH-105, which mend what `NON_UI_REVIEW.md`, beside this file, found. Each is one to three
commits and says what changes, where, whether an export or a sound could change and how it is shown unchanged, what
it does to speed and how that is measured, its risk and its size. A step leaves this file in the change that
builds it, so that the file holds only what is still to build.

## The order

- The one change of an export: OTH-105.35.
- Last, since each ends in a report to the user: OTH-105.38, .39.

A step whose export or WAV differs, or that measures slower, is set aside and named, never forced through.

## What every step is held to

- Every export stays byte for byte the same, the version line aside (`T7`): `make compare` for each step of the
  comparison, and every example exported before and after and compared.
- A step that touches the backend also exports a WAV of every example that uses a built-in synth before and
  after, compared byte for byte.
- Nothing is slower (`B10`, `PR8`). The export's speed counts although nobody waits on an export: it runs the
  code the real-time paths share, so its time stands for theirs. A step that claims to be faster gives the export time of the largest example
  sets before and after; a backend step gives the headroom tool's numbers (`src/compare/src/headroom.rs`) before
  and after.
- The audio callback, the sender and the player's tick go on allocating nothing and waiting on no lock (`RU16`).
- Every check of `src/backend/src/engine/safety.rs` stays as it is.
- A touched function meets every rule (`S2`); where that would make a step large, the function is brought up in a
  commit of its own first.

## Decided with the user

- OTH-105.35 **An empty scene takes a bar in the MIDI file.** The MIDI export gives a scene with no clips one bar,
  as the Live set does, so that what follows it starts where it does there. Files: `src/exporters/src/midi.rs`.
  Output: the MIDI export of a song with an empty scene changes, recorded with
  `--record-approved-export-change` in its commit; every other export stays byte for byte the same. Speed: neutral.
  Risk: low. Size: small.

- OTH-105.38 **The Chord Scale row's choices checked.** Whether the doubled and tripled names in the row's list of
  choices leave a scale out or only repeat a text: read and run, nothing changed, and what is found brought to
  the user.

- OTH-105.39 **Setting reads measured.** After the steps that make the export faster, the time the export still
  spends reading settings by name is measured and brought to the user, each setting read most named, before
  anything is drawn up for settings read by place or for the set's sections as typed lists.

## Elsewhere

- A part's own unusual control, in place of `Control`'s variants that serve one part, comes with the tracker's
  controls (OTH-29.23).
- Several values named on one line, and what the named-values check reads, are settled in `S13`.
