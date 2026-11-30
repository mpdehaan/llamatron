# Demo Ideas

Wanted demos and examples. `.claude/format/EXAMPLES.md` says how examples are made.
The rules every ideas file follows are in `.claude/rules/COMMUNICATION.md`, "The ideas files and the queue".

## Synth Demos

Each made with its engine; no artist named in a title or name, a homage's inspiration kept in its notes.

- DEM-1 **Engines and effects under each synth demo**: on the synth demos' page, under each demo, a checkbox list of every
  engine the demo uses and, apart from it, of every effect it uses, if any; kept current as synth demos are added or
  changed.

## Other Demos

- DEM-18 **The concept examples on the built-in generators**: reworked onto the built-in generators, every export byte for
  byte the same, with the same scenes, tracks and clips.
- DEM-19 **The homages rewritten**, all 49: true to the style of each work, its chords and its sections' order kept, no melody of it
  referenced; Phrasing on the leads; a lift in last choruses; the verse ceiling; Voice leading on keyboard and pad chords; new
  hooks where weak; a pilot first, Phrasing's mechanics settled first. With it, a discussion of whether the new phrasing and
  melody engines would make them better, whether they use the original songs' progressions correctly, and which are worth
  making again.

## More Demo Ideas

- DEM-14 **Features the demos underuse**: a report of which
  features each set in `examples/` uses, and which none or only one does, so a feature without a demo is a candidate for a
  new demo or for a scene in an existing one. Run once, no set used: conditions, a pattern's own time signature, a
  scene's chains, a track's chains, clip names, a clip's scale, a song seed, or several songs. One set alone used each of:
  slides, register sets, register binding, a pattern's direction, a clip's shapes, register resets, a scene's groove, muted
  tracks, a track's groove, drifts, inversions and glides, with a few more the tool lists. The existing demos stay as they
  are; the gaps are for the new demo below. ### A demo of several songs in one set A new demo set that covers what no other
  demo does: it holds several songs, uses clip names, gives a song a seed, plays in time signatures other than 4/4, and
  gives at least one pattern a time signature of its own. Its purpose is mostly coverage, but it has to be musically
  interesting rather than chaff: the songs are in one genre, still to choose, and the point of putting them in one set is
  that they share patterns intelligently, the way a set of songs for one concert would, with a pattern playing in more than
  one song, perhaps at another tempo, scale or time signature, and with each song adding patterns of its own. It should use
  plenty of the other features too, chosen because the music wants them, like the other demos do. Nothing in `examples/`
  plays in 3/4 or 6/8 yet, so at least one song should. It gets an entry in `docs/DEMOS.md`, a description that says what to
  keep when changing it, and a place in `HAND_WRITTEN` in `src/tracker/tests/every_set_plays.rs`. The genre and the tunes are to be decided with the user first.
- DEM-16 **Demo videos, recorded by Claude in batches**: The user's idea: Claude says which videos would help the documents, and
  better, asks the user and then records them itself in a batch, for the user to upload to YouTube; then the user asks
  Claude to scan the channel, and Claude asks where each video should go before linking it. The batch includes every demo
  song recorded with a visualizer mode chosen at random, one video each. What it would take: -
  `user_scripts/record.sh` already records a set with `--visualizer` or `--clips`, through FluidSynth
  (`--fluidsynth`) or a DAW. A batch is a script that walks the examples, picks a mode at random for each (saying which, so
  a take can be repeated, and leaving out `cycle` unless asked), and records them one after another into
  `output/recordings/`, with a list of each file, its set and its mode. - The recordings need the screen and the audio set
  up as `docs/RECORDING.md` says, so the batch stops at the first failure rather than recording silence, and asks before
  starting, since it takes each song's length in real time (about three minutes each, so over an hour for every demo). -
  Questions to put to the user first: FluidSynth or a DAW for the sound; the clips, a visualizer or both for each song;
  which songs; the window size. - Scanning the channel reads its public video list from YouTube, which no test or script
  does (tests never fetch anything); Claude reads it in the conversation, matches titles to sets, and proposes each link as
  new text for the user to confirm, by the rules for the user's documents. - Other videos worth recording: each chapter's
  page being used (Patterns, the piano roll, Arrange playing live with edits heard), the MIDI import, and an export opened
  in Live. The videos already on the channel, and where they are linked: - `https://www.youtube.com/watch?v=yt9NffJ1HF4`:
  the visualizers playing a song. `README.md` and `docs/VISUALIZERS.md`. - `https://www.youtube.com/watch?v=JAswLZ8CGzk`:
  navigating around the tracker, an early build, so the program has changed since and will go on changing. `docs/GUIDE.md`.
  - `https://www.youtube.com/watch?v=zcIWxtHWwtQ`: The Entertainer played in real time, with no live editing and no cursor
  moving. `docs/DEMOS.md`. The user will say when more demos are uploaded, and which demos they show.

