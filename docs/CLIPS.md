# Clips

A clip plays one or more patterns on a track, in a scene. Use the clip page to
change how they play there without changing the patterns.

![A clip's page](screenshots/clip_patterns.png)

## Clip Page

On Arrange, double click a clip, or press `ENTER` or `J` on it. The bar with the
llama shows the clip after its scene and its track. Click one to
show its page, and click the clip to come back. The page opens in the notes of
the clip's first pattern. Over the notes are the clip's patterns, its buttons,
and the fields of the pattern shown.

Clip settings, Fades, Chords, Arp, Style, Phrasing and Timing each open a window
of settings of the clip, which `ESC`, its X or a click outside closes. The button
of a generator is lit while the generator is on, and Style or Timing while any
of its parts is on. A drum voice's clip has no Chords, Style or Phrasing, and a
kit's has Clip settings, Fades and Timing alone. In a narrow window the buttons
are pictures without words. Point at one to see its name.

| Window | What it is for |
| --- | --- |
| Clip settings | The clip's name, how it repeats, and its scale and velocity. See [Clip Settings](#clip-settings). |
| Fades | Fades the clip in and out, on top of its scene's fades. See [Fades](SCENES.md#fades). |
| Chords, Arp, Style, Timing, Phrasing | Generators built into the clip, off by default. Turn one on with Enabled. Style and Timing have a switch in the heading of each of their boxes in place of it. One that is on replaces the track's of the same kind. See [Generators](GENERATORS.md). |

![The window Fades over a clip's page](screenshots/clip_fades.png)

## The Clip's Patterns

Pattern list shows the clip's patterns in a row, in the order they play. Each
is a box with its name, joined to a box with its [count](#pattern-lists), such as
`riff` and `x3`. The lighter one is the pattern whose notes are under the row.
Those are edited as on the pattern's own page. See
[Pattern Page](PATTERNS.md#pattern-page). Where the row is too long for its
place, a black arrow at its end shows the next pattern with each click.

Up from the notes goes to the fields over them, and then to the row. Left and
Right go along the names and the counts to `+ Pattern`, and on to the buttons.

| Where | Key | What it does |
| --- | --- | --- |
| A name | `ENTER` | Shows the pattern's notes |
| A name | `N` | Renames the pattern, in every clip that plays it |
| A name | `Bksp` | Removes the pattern from the clip. A clip needs at least one. |
| A name | `M` | Picks up the pattern, to move it. `Left` and `Right` carry it along the row, `ENTER` drops it there and `ESC` puts it back. |
| A count | `[`, `]` or a number | Sets how many times the pattern plays in a row, from 1 to 99 |
| `+ Pattern` | `ENTER` | Adds an existing pattern of the track's kind, or a new blank one by the name typed. `Ctrl+N` does the same anywhere on the page. |
| Any | `L` | Listens to the clip, over and over, until `L` is pressed again |

| Where | Mouse | What it does |
| --- | --- | --- |
| A name | Click | Shows the pattern's notes |
| A name | Double click | Renames the pattern |
| A pattern in the sidebar | Drag onto a name | Puts the pattern in the clip at that place |
| A pattern in the sidebar | Drag onto `+ Pattern` | Puts the pattern last |
| A name | Drag onto another name | Moves the pattern to that place |
| A name | Drag onto `+ Pattern` | Moves the pattern last |

While a pattern is dragged, a heavy bar between two patterns shows where it would
go. Over the arrow at an end of a long row it scrolls the row. A pattern of
another kind than the track's cannot go in. `ESC` puts the pattern back.

A pattern picked up with `M` shows its new place at each press, and the clip
plays as before until it is dropped. No other key works until then, but
`Ctrl+T`, `F1` and the keys that change the type size. A click drops it too,
except on a button. A click on a key in the legend does what that key does.

Play at the top plays the clip too, over and over, on the clip's page and on the
pages of its instrument and its patterns, and Stop stops it. The clip sounds as
it does in its scene. When the clip's instrument cannot sound, nothing plays and
a message over the page says why: its Engine is Off, its MIDI device is not
chosen or not connected, or it plays through FluidSynth and that is not
installed.

## Clip Settings

The button Clip settings on the clip's page opens this window.

![The window Clip settings](screenshots/clip_settings.png)

| Setting | What it does |
| --- | --- |
| Name | A name for the clip, shown on Arrange. By default it is the pattern's name. `Bksp` clears it. |
| Repeat | How many times the clip plays, from 1 to 9999. It is then silent until the scene ends. |
| Loop | Plays the clip until the scene ends. |
| Follow action | What happens after the clip plays live. See [Follow Action](#follow-action). |
| Morph to, Morph direction | A pattern to change into. These show when Repeat is above 1. See [Morphing](#morphing). |
| Scale | A scale for this clip, in place of the scene's. `Bksp` goes back to the scene's, shown as `A Minor (from scene)`. |
| Grab track | A track to take notes from. See [Grabbing Notes](#grabbing-notes). `Bksp` sets none. |
| Velocity | How loud the clip is, from 0% to 200%. The default is 100%. See [Velocity](SCENES.md#velocity). |

## Pattern Lists

A clip can play several patterns one after another. Each has a count from 1 to
99, the times it plays in a row, such as a riff with a count of 3 and then an
answer. A pattern can be listed more than once. Repeat counts the whole list.
Patterns of different kinds cannot be mixed in one clip.

Arrange shows the first pattern and how many others there are, such as
`riff-a +3`.

## Morphing

A clip that repeats can change gradually from its pattern into another one.
Set Repeat above 1, choose a pattern with Morph to, and choose where the
change starts with Morph direction. `left`, `right` and `middle` are the
choices.

The second pattern is looped or cut to the clip's length. It plays in its own
Step order. CC values also morph. Grab steps in the second pattern are
ignored.

## Grabbing Notes

A clip can play another track's notes with its own rhythm, such as a pad that
follows the bass.

1. Open the clip, and click [Advanced](PATTERNS.md#advanced) under its notes.
2. In the row Grab, press `Space` or click on each step that should grab. A step
   with no note can grab too.
3. Click Clip settings, and choose the track to grab from with Grab track.

Each grab step plays the note that the other track started most recently. A
step keeps its own note if the other track has not played yet. Grabs use the
other track's notes after its generators have run, so grabbing from an
arpeggio takes the arpeggio's notes.

If the other track plays a chord, the step takes its root. If the step has a
chord of its own, that chord is built on the grabbed note. When the bass plays
D and the step's chord is minor seven, the step plays D, F, A and C. The chords
named "from the scale" add notes from the clip's scale.

A track can grab from a track that also grabs. Two tracks cannot grab from
each other, and the clip page says which clips to change.

## Follow Action

Follow action sets what happens in live playback when the clip finishes.
Exports ignore it.

| Choice | What happens |
| --- | --- |
| "With Scene" | The clip below starts when the whole scene is done. |
| "Next" | The clip below starts as soon as this clip's repeats are done. |
| "Off" | Nothing starts, and the track is silent until something is launched. |

A new clip copies Follow action from the
[Song Settings](MODEL.md#song-settings) tab. A later change there does not
change the clip. `Bksp` copies it from the song again.

A scene is done when every clip that does not loop has finished. A scene whose
clips all loop plays until something else is launched. If the scene below has
Launch together on, the whole scene starts and everything above it stops.
