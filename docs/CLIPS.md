# Clips

A clip plays one or more patterns on a track, in a scene. Use the clip page to
change how they play there without changing the patterns.

![The Settings tab of a clip's page](screenshots/clip_settings.png)

## Clip Settings

On Arrange, double click a clip, or press `ENTER` on it. The line over the page
shows the clip with its scene, its track and its instrument. Click one to show
its page, and click the clip to come back. The page opens on its Settings tab.

**Settings tab**

Under the clip's Name, the PATTERNS list stands first, with the ORDER and
PLAYING settings beside it. Down from Name goes to the first pattern, and Up
from there back to Name. Up and Down move along the list. Left and Right move
between the list and the settings.

| Key | What it does |
| --- | --- |
| `Ctrl+N`, or `ENTER` on `+ Add` | Adds an existing pattern of the track's kind, or a new blank one by the name typed |
| `ENTER` or `J` | Opens the pattern. `ESC` comes back to the clip on the pattern's row. |
| `Bksp` | Removes the pattern from the clip. A clip needs at least one. |
| `M` | Picks up the pattern, to move it. `Up` and `Down` carry it along the list, `ENTER` drops it there and `ESC` puts it back. |
| `L` | Listens to the clip, over and over, until `L` is pressed again |

| Where | Mouse | What it does |
| --- | --- | --- |
| A pattern in the sidebar | Drag onto a row | Puts the pattern in the clip's list at that row's place |
| A pattern in the sidebar | Drag onto `+ Add` | Puts the pattern last in the clip's list |
| A row of the list | Drag onto another row | Moves the pattern to that row's place |
| A row of the list | Drag onto `+ Add` | Moves the pattern last |

While a pattern is dragged, a heavy bar between two rows shows where it would
go. A pattern of another kind than the track's cannot go in. `ESC` puts the
pattern back.

A pattern picked up with `M` shows where it stands at each press, and the clip
plays as before until it is dropped. No other key works until then, but
`Ctrl+T`, `F1` and the keys that change the type size. A click drops it too,
except on a button. A click on a key in the legend does what that key does.

Play at the top plays the clip too, over and over, on the clip's page and on the
pages of its instrument and its patterns, and Stop stops it. The clip sounds as
it does in its scene. When the clip's instrument cannot sound, nothing plays and
a message over the page says why: its Engine is Off, its MIDI device is not
chosen or not connected, or it plays through FluidSynth and that is not
installed.

| Setting | What it does |
| --- | --- |
| Name | A name for the clip, shown on Arrange and used in Live. By default it is the pattern's name. `Bksp` clears it. |
| Pattern order | The order in which several patterns play. See [Pattern Lists](#pattern-lists). |
| Step direction | The direction each pattern's steps play. By default it is the pattern's own, shown as `forward (from pattern)`. |
| Repeat | How many times the clip plays, from 1 to 9999. It is then silent until the scene ends. |
| Loop | Plays the clip until the scene ends. |
| Morph to, Morph direction | A pattern to change into. These show when Repeat is above 1. See [Morphing](#morphing). |
| Follow action | What happens after the clip plays live. See [Follow Action](#follow-action). |
| Scale | A scale for this clip, in place of the scene's. `Bksp` goes back to the scene's, shown as `A Minor (from scene)`. |
| Grab track | A track to take notes from. See [Grabbing Notes](#grabbing-notes). `Bksp` sets none. |
| Velocity | How loud the clip is, from 0% to 200%. The default is 100%. See [Velocity and Velocity Ramps](SCENES.md#velocity-and-velocity-ramps). |

**Other tabs**

The first box of each of these tabs says what the tab does.

| Tab | What it is for |
| --- | --- |
| Velocity Ramps | Fading the clip in and out. See [Velocity and Velocity Ramps](SCENES.md#velocity-and-velocity-ramps). |
| Shapes | Density and Articulate over the clip. A shape set here replaces the scene's. |
| Reset Draws | The draws to start again when the clip starts. See [Draws](DRAWS.md#reset-draws-on-a-scene-and-a-clip). |
| Chords, Arp, Accompaniment, Musician, Timing, Phrasing | Generators built into the clip, off by default. Turn one on with Enabled, or with a click on the square after the name of its tab: `□` is off, and `▣` is on. One that is on replaces the track's of the same kind. A drum track's clips have no Chords, Accompaniment or Phrasing tab, and a kit's no Arp. |
| More Generators | Other generators. See [More Generators](#more-generators). |

Where some tabs do not fit, a black arrow at the right end of the row shows the
next one with each click, and one at the left end the one before.

## More Generators

The built-in generators run first, in the order of their tabs. The More
Generators list runs next, then the scene's, then the track's. See
[Generators](GENERATORS.md).

![A clip's More Generators tab](screenshots/clip_more_generators.png)

## Pattern Lists

A clip can play several patterns one after another, such as a riff three times
and then an answer. A pattern can be listed more than once. Repeat counts the
whole list. Patterns of different kinds cannot be mixed in one clip.

Arrange shows the first pattern and how many others there are, such as
`riff-a +3`.

Pattern order changes the order each time the list plays. Every pattern plays
once each time. For a list of `a`, `b` and `c`:

| Pattern order | First time | Second time |
| --- | --- | --- |
| forward | a b c | a b c |
| reverse a | a c b | a c b |
| reverse b | c b a | c b a |
| alternate | a b c | c b a |
| pendulum | a b c | b a c |
| random | random | random again |
| first, then random | a, then random | a, then random again |

Restart When or Stop When on a step restarts or stops the whole list.

## Morphing

A clip that repeats can change gradually from its pattern into another one.
Set Repeat above 1, choose a pattern with Morph to, and choose where the
change starts with Morph direction. `left`, `right` and `middle` are the
choices.

The second pattern is looped or cut to the clip's length. It plays in the
clip's Step direction if one is set, and otherwise in its own. CC values also
morph. Grab steps in the second pattern are ignored.

## Grabbing Notes

A clip can play another track's notes with its own rhythm, such as a pad that
follows the bass.

1. In the pattern, turn on the Grab row for the steps that should grab.
2. On the clip page, choose a track with Grab track.

Each grab step plays the note that the other track started most recently. A
step keeps its own note if the other track has not played yet. Grabs use the
other track's notes after its generators have run, so grabbing from an
arpeggio takes the arpeggio's notes.

If the other track plays a chord, the step takes its root. If the step has a
chord of its own, that chord is built on the grabbed note. When the bass plays
D and the step's chord is `m7`, the step plays D, F, A and C. The chords `3`
to `13` add notes from the clip's scale. The track's Transpose still applies.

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

By default it comes from Follow action on the
[Set tab](MODEL.md#set-tab), shown as `With Scene (from set)`.

A scene is done when every clip that does not loop has finished. A scene whose
clips all loop plays until something else is launched. If the scene below has
Launch together on, the whole scene starts and everything above it stops.
