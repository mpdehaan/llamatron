# Clips

A clip is what a track plays in a scene: a pattern, and the settings that
change how the pattern plays there. This page covers the clip page.

![The Clip page](screenshots/clip.svg)

## Clips on Arrange

A clip sits where a scene's row and a track's column meet on Arrange, so the
clip page's crumb pairs the two, such as `ARRANGE › clip: (verse, bass)`. The
crumbs say where `ESC` goes back to: the pattern editor opened with `J` from a
clip reads `ARRANGE › pattern: bass line` when opened from Arrange,
`ARRANGE › clip: (verse, bass) › pattern: bass line` from the clip page, and
`PATTERNS › bass line` only from the Patterns page.

## Clip Settings

The clip page shows the clip's Name and its list of Patterns, then a box of
tabs holding the rest of its settings, then a Listen button. The tabs are
Settings, Velocity, Shapes and Reset Draws, then the generators in the order
the clip runs them: Chords, Arp, Guitarify, Timing and Phrasing, the built-in
generators, and last More Generators, whose generators run after every
built-in, on what the built-ins made.

The tabs work as on every settings page
([Keyboard Control](GETTING_STARTED.md#keyboard-control)). `Tab` goes to the
row of tabs from anywhere on the page, and the tab chosen stays chosen on the
next clip page. Where the tabs are wider than the box, `<` and `>` stand at
the ends for the hidden tabs. The box keeps the height of its tallest tab, so
choosing a tab moves nothing below it.

| Setting | What it does |
| --- | --- |
| Name | A name of the clip's own, shown on the grid and used for the clip in Live and in the clip tree's file names. Without one, the clip goes by its pattern's name. `Bksp` clears it. |
| Patterns | The patterns the clip plays, one after another, as one long pattern (Pattern Lists, below); a clip of 1 pattern is a list of 1. `A` (add pattern), or `ENTER` on `+ (New)`, adds at the end a pattern the set has, of the clip's kind, or a new blank one named after the track. `Bksp` takes the pattern under the cursor out of the list, deleting no pattern, though a clip always keeps one. `M` (move pattern) picks it up, `↑` and `↓` carry it, and `ENTER`, `ESC` or `M` drops it, one undo step. `ENTER` or `J` (jump to pattern) opens it in the pattern editor, and `ESC` comes back. |
| Listen | A button under the box that does what `L` (Listen) does: plays the clip in real time as its scene would, with its generators, grabs, scale and direction, over and over until `L` or the button is pressed again, the page is left or a song is played from Arrange. When the clip's track has no instrument, a list asks which of the set's instruments to listen through, for this listening alone, except on a drum track, which plays General MIDI's drum kit in [FluidSynth](FLUIDSYNTH.md) where installed. While no track of the song plays through an instrument that can sound, the clip plays through General MIDI in FluidSynth, the piano, or the drum kit for drums. See [Playing Live](PLAYING_LIVE.md). |

The Settings tab has two columns. Order says how the clip plays its patterns:

| Setting | What it does |
| --- | --- |
| Pattern order | Which pattern of the list comes next, each pass through the list (Pattern Lists, below). |
| Step direction | Overrides the play direction of the steps inside each pattern of the list, and of the pattern the clip morphs to. `Bksp` goes back to each pattern's own direction, shown as `forward (from pattern)` or the like, or `(from each pattern)` for a list of several. |
| Repeat | How many times the clip plays its whole list, 1 to 9999, before staying silent while the scene's other clips finish. |
| Loop | Plays the clip until the scene's longest clip that doesn't loop is done. `Space` or `ENTER` toggles it. |
| Morph to | With Repeat above 1, a second pattern to change into across the repeats. |
| Morph direction | `left`, `right` or `middle`: where the change sweeps in from. |
| Follow action | What the clip does in real-time playback when it finishes (Follow Action, below). `ENTER` chooses. A clip that sets none shows the set's default, such as `With Scene (from set)`. |

Playing holds the rest:

| Setting | What it does |
| --- | --- |
| Scale | A scale of the clip's own, which wins over the scene's and the song's, so one track can play in another key or mode. `ENTER` picks one, and `Bksp` goes back to the scene's, shown with where it comes from, such as `A Minor (from scene)`. |
| Grab track | Another track in the scene, whose notes the pattern's Grab steps play. `Bksp` sets none. |

The other tabs:

| Tab | What it holds |
| --- | --- |
| Velocity | Across its top, the clip's Velocity: how loud it plays, as a percentage, stacking on its scene's, its track's and its instrument's, blank being 100%. Under it, Velocity Ramp In and Velocity Ramp Out, like the Scene page's, which fade this clip in and out; each ramp field set here wins over the scene's. See [Velocity and Velocity Ramps](SCENES.md#velocity-and-velocity-ramps). |
| Shapes | Density and Articulate, like the Scene page's, shaping this clip across its own length. A shape set here wins over the scene's, and a generator the clip runs wins over both. |
| Reset Draws | A Reset toggle for each draw that holds a value in the song, which sends the draw back to its first slot as the clip starts, on its scene's first play alone. See [Draws](DRAWS.md#reset-draws-on-a-scene-and-a-clip). |
| Chords, Arp, Guitarify, Timing, Phrasing | The clip's built-in generators, one of each, with the settings of the generator's own page: Enabled first, then its Mode where it has one, then its columns. A built-in is off until Enabled is on; its tab shows `●` after its name while on and a dim `○` while off. A clip's built-in that is on stands in for its track's of the same kind. They run in that order, all before the clip's list of generators. `ENTER` on a part, such as the Arp's Offsets, opens that part's page on the clip's built-in. See [Generators](GENERATORS.md). |
| Generators | On the More Generators tab, the Generators field: the set's generators the clip runs, in order, each shown with its kind, such as `Chain: fills, Timing: rolls`. `ENTER` opens the list, where `A` adds any of the set's generators, a chain among them, `M` moves one and `Bksp` takes one out; `Bksp` on the field clears them all. A clip runs its own list first, then its scene's, then its track's. See [Generators](GENERATORS.md) and [Chain](generators/CHAIN.md). |

## Pattern Lists

A riff-based song is often a few bars in different orders: the riff three
times and an answer, or three bars of a beat and a fill. A clip's list of
patterns writes that down. The patterns play one after another as one long
pattern, each at its own step size and in its own direction, and Repeat
counts passes through the whole list. A pattern may be listed more than once,
and is named, never copied, so a change to it is heard everywhere it is
listed. Drum patterns and patterns of notes never share a list. On Arrange, a
clip of several patterns shows its first pattern and a count of the others,
such as `riff-a +3`.

Pattern order chooses which pattern comes next. Every order plays every entry
once a pass, so a pass always lasts the same time. The names are the pattern
directions, each meaning for whole patterns what it means for steps. For a
list of `a`, `b`, `c`:

| Pattern order | First pass | Second pass |
| --- | --- | --- |
| forward | a b c | a b c |
| reverse a | a c b | a c b |
| reverse b | c b a | c b a |
| alternate | a b c | c b a |
| pendulum | a b c | b a c |
| random | drawn | drawn again |
| first, then random | a, then the others drawn | a, then drawn again |

A Restart When or Stop When statement on a step of any pattern in the list
acts on the whole list: the list starts over, or the clip stops.

## Morphing

Morph to and Morph direction appear only when Repeat is above 1, and setting
Repeat back to 1 removes the morph. The pattern morphed to is looped or cut to
the clip's length, and follows the clip's Direction when the clip has one,
otherwise its own, so a clip set to `eitherway` can finish its morph playing
the second pattern backwards. A pattern with no notes morphs too, carrying its
CC values across. The pattern morphed to never grabs.

## Grabbing Notes

Grab track works like a step sequencer's note grab, changing only the steps
the pattern's Grab row marks. Each marked step plays the note the other track
most recently started, at or before that step: the note it is playing, or the
last it played if silent. If the other track hasn't played yet, the step keeps
its own note, or stays silent if it has none.

When the other track plays a chord, the step takes the chord's root, the note
it was built on, whatever its inversion or voice leading. A grab step with
nothing on its Chord row plays that note; one with a chord plays the chord
with the grabbed note at the bottom: when the bass plays D and the step's
chord is `m7`, the step plays D, F, A and C. The scale chords, `3` to `13`,
add notes of the clip's scale above the grabbed note. A grab hears the other
track after its chains run, so grabbing from an arpeggiated track takes the
arpeggio's notes. Every other step, and everything else about the clip, such
as its rhythm and velocity, stays the clip's own, and the grabbing track's
transpose still applies.

Because grabbing is set on the clip, one pattern can grab from different
tracks in different clips. A clip can grab from a track that grabs from
another, but never in a circle: the clip page refuses a grab that would close
one and says which clips to change, pasting a clip drops such a grab, and a
set file with a circle stops exporting with a message naming the tracks.

## Follow Action

Follow action is Live's word: what a clip does in real-time playback when it
finishes. No export reads it.

- "With Scene" starts the clip directly below when the whole scene is done.
- "Next" starts the clip directly below as soon as this clip's own repeats
  end, whatever the rest of the scene is doing.
- "Off" starts nothing, so the track falls silent until something launches it.

A scene is done when every clip in it that doesn't loop has finished its
repeats. A looping clip loops until the scene below starts, so a scene whose
every clip loops plays until something else is started. When the scene below
has Launch together on, a start reaching any of its clips launches the whole
scene and stops everything still playing in the scene above. A clip that sets
nothing shows the File/Global page's Follow action, under Defaults, as its
own.

## Clip Chains

A clip's sections set its own shapes, over its scene's. A strum comes from a
[Guitarify](generators/GUITARIFY.md) in Strum mode in the clip's chains.

`ENTER` on a clip's Generators field opens the list of generators the clip
runs, where `A` adds one:

![A clip's chains](screenshots/chain_list.svg)
