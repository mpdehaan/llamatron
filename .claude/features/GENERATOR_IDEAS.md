# Generator Ideas

Wanted work on the generators: the chains a clip, a track or a scene runs, and the built-in generators.
The rules every ideas file follows are in `.claude/rules/COMMUNICATION.md`, "The ideas files and the queue".

## How Generators Work

- GEN-2 **A generator as a self-contained plugin**: Its strings, key bindings, editor page, help, limits, file names, tools,
  screenshots and tests in its own folder; a design from what removing Euclid touched.
- GEN-3 **Chains as a kind of generator**: A clip, a scene and a track list generators, not chains, and a chain becomes a meta
  generator whose settings are a list of generators already defined; chains and plain generators mix in one list; a file that
  lists chains is read as before and written byte for byte the same; Chains is no longer a button of the main screen nor an
  object in the documents; a generator is made and assigned straight from the clip page's list. A discussion first, on how to
  do it safely.
- GEN-4 **A generator's preview**; the MIDI import on classical music (a discussion).
- GEN-5 **Pattern generators on the Patterns page**: Tools on the Patterns page that write a new pattern, or fill one in, from a
  few choices: a melody, a bassline, a chord progression, a drum beat and so on. They'd be different from today's
  generators, which change a clip at render time in a chain: these would write ordinary steps into a pattern once, which can
  then be edited by hand like any other. They'd live beside the clip generators in `src/engine/src/generators`, or in a
  package of their own for pattern mutators. Making them intuitive will take some thought, so nothing is decided yet.
  Questions to settle first: - **Where they live.** A key on the Patterns page that makes a new pattern, a key in the
  pattern editor that fills in or rewrites the rows under the cursor, or both. - **How few choices are enough.** Something
  like "bassline, 16 steps, follows these chords" is easy to pick, but every extra setting makes the dialog harder to use. -
  **Trying again.** A generated pattern is rarely right the first time, so generating again with another seed, and undoing,
  should each be one key. - **Following the song.** Writing degrees rather than notes keeps a generated pattern following
  the scale, as everything else does. A bassline or melody could also take its chords from another pattern, the way a grab
  takes notes from a track.
- GEN-6 **Gauges for a stutter and the groove editor**: steps that go up and down by so many points read better as gauges than
  numbers, as the offsets editor's signed gauge does; the groove editor's cells, signed percentages, drawn with the same
  gauge, and a stutter, which llamatron does not have yet, as the same kind of row. Sketches first, drawn the way the pattern
  editor's were.

## New Generators

- GEN-7 **Math**: a generator for the last place in a track's chain on the Track page, perhaps a column of its own, that
  works out rules on what has played: a comparison (a modulator or a draw rising above, or falling below, a level)
  firing a trigger, such as striking the last note played again, restarting a filter's or an envelope's sweep, or
  restarting a modulator, and the pattern's draws firing the same triggers. How it is modeled is a discussion.
- GEN-8 **ChordToNote**, bass lines from a track's chords (`choose_note`: lowest, highest, random); with it a **Transpose** generator
  (octaves, semitones, scale degrees), with a mockup.
- GEN-9 **The Harmonizer**: each harmonizer is one voice, in the scale, exact half steps, voice-led, or later chord tones; Delay, one
  of the time settings with "(none)" as its default, makes a canon or a round (Canon, once a generator of its own, is this
  Delay: the clip repeated a number of steps later, moved along the scale and quieter); "Follow the melody's rhythm" (the
  default) or "Keep this track's rhythm"; its lead track named on the generator, as the Hocket does, to be asked when built.
- GEN-10 **Drop 2 and drop 2 and 4 chord voicings**: Asked for by a user: drop 2 and drop 2 and 4 voicings, where the second note
  from the top of a close chord, or the second and the fourth, is dropped an octave. Details are not settled and need a
  discussion: whether they are a choice in the Chord Selector that the pattern editor's chord key opens, beside the
  inversions; whether they are a setting of the Chords generator's voicing; or both, and how they meet inversions and voice
  leading.
- GEN-11 **Bassify: a generator that plays a clip's chords as a bass player would**: The user asks whether, beside Guitarify, a
  Bassify is needed and what it would do. To discuss before anything is built. Claude's first thoughts, to bring as
  proposals: a bass has no chord to strum, so its two halves would be which note of the chord is played and how the bar is
  filled. Notes: root, fifth, octave, third, an approach note a step or a half step before the next chord, a walk through
  the scale, all kept in a bass's range on four or five strings. A bar of cells as Guitarify's, with its own strokes: root,
  fifth, octave, approach, a ghost (dead) note, a slide in, a rest, and a note held or cut short. Ready-made bars by style:
  roots in eighths, root and fifth on one and three, a walking four, octaves on the off-beats, a reggae bar that leaves beat
  one empty, a funk sixteenth bar with ghosts, a gallop, an acid bar. It would let a row of chords become a bass line with
  no bass pattern written, and give the wizard's bass player a generator to set rather than notes to write. What it
  overlaps: the Progression generator already moves a figure through chords, and the wizard's bass player already writes
  lines, so the questions are whether Bassify replaces either or sits beside them, and whether a bar of strokes is the right
  picture for a bass.
- GEN-12 **A humanize generator**: A generator, beside the arpeggiators
  and Drift, that makes a part sound played by a person rather than a machine: small random changes
  to each note's velocity, its timing a little early or late, and perhaps its gate a little longer or shorter, each within a
  range the composer sets, with a seed like an arp's so that a take can be repeated. Drift's Vel+= with a small range does
  the velocity part slowly, trigger by trigger; humanize works note by note, which is what a player's hands do. What it
  needs: a settings class and an editor like the others, and a place in the render. Velocity can change on a finished clip's
  sounds in a chain, as generators work today, but timing can't: the groove moves notes in `src/engine/src/timing.rs` after
  the render, so humanized timing would either be applied there, as a per-note random groove, or the chain would need to
  move a note's start, which no generator does yet. Undecided: the ranges and their defaults, whether timing is in ticks,
  milliseconds or a share of a step, whether it stays inside a groove's cell so that notes keep their order, and whether a
  drum track wants different defaults from a melody. `mainstreet_hoedown.yml` is the first song it would suit.
- GEN-16 **Velocity and CC offsets on the Arpeggiator's steps**: The Arpeggiator's grid of steps gets two more rows beside its
  offsets: a velocity row adding to or taking from each step's velocity, so an arpeggio fades or swells across its steps,
  and a CC row adding to or taking from one CC, chosen on the Arpeggiator's page (only one CC, the user's limit), so a
  filter can open across the figure. At least in the pattern grid, the user's words: the arpeggiator's own grid of steps
  first. To decide: the ranges, what a CC row sends where the clip sends no value of that CC (a value to add
  to).
- GEN-17 **Inversions for AutoChord**: AutoChord, the Chords generator's mode that turns single notes into chords, choosing an
  inversion for the chords it builds, beyond the root position and Note on top it has.
- GEN-18 **Transforms that enrich a melody**: Ways to make a basic melody or part richer, each one a choice the user makes, and
  repeatable with a seed: - passing tones and neighbor tones between melody notes; - chord extensions, turning triads into
  sevenths, ninths and more; - syncopation, swing, and moving notes ahead of the beat; - ornaments such as trills, turns and
  grace notes; - octave doubling, and a harmony line in thirds or sixths; - reharmonizing a chord progression with
  substitute chords. Some of these could be generators that run in a chain at render time, so that the plain pattern stays
  as written and the transform can be turned off. Others could be pattern mutators, which rewrite a pattern's steps once, so
  they can be edited afterwards. Either way, nothing is generated unless the user asks, and what comes out is ordinary
  patterns and settings.
- GEN-23 **Guitarify presets**: on the Guitarify page, presets for most of its settings, taken from the Guitarify demo, beside
  the ready-made bars `R` reaches.
