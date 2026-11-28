# Scenes

A scene is a row of Arrange: the clips that play together, with settings for
the whole section. This page covers the Scene page.

![The Scene page](screenshots/scene.svg)

## Scene Length

A scene starts all its clips together and has no length of its own: it lasts
as long as its longest clip that doesn't loop, times the scene's repeats.

## Scene Settings

On Arrange, `ENTER` on a scene's name opens the Scene page.

Under the Name, a box of tabs holds the rest, with the clip page's keys
([Clips](CLIPS.md#clip-settings)): Settings, with Playing (Section, Repeat,
Launch together, Scale, Groove, Tempo); Velocity, the Velocity field across
its top and the two ramps as columns under it; Tempo Ramps; Shapes; Reset
Draws, the draws the scene starts afresh
([Draws](DRAWS.md#reset-draws-on-a-scene-and-a-clip)); and More Generators,
the Generators field. A scene has no built-in generators.

| Setting | What it does |
| --- | --- |
| Name | The scene's name. |
| Section | The kind of section the scene is, such as verse, chorus or solo, chosen from a list, or `(none)`. It changes nothing about how the scene plays. |
| Scale | A scale for the scene's clips in place of the song's. `Bksp` goes back to the song's. |
| Groove | A groove for the scene's clips in place of the song's, or `off` to play them straight whatever the song or a track chooses. A track's own groove wins over the scene's, but not over the scene's `off`. `Bksp` goes back to the song's. |
| Tempo | The percentage of the song's tempo the scene plays at, 10% to 400%, shown with the tempo it makes, such as `125% (150 BPM)`. 100% is the song's tempo; no tempo is slower than 20 BPM or faster than 999, Live's limits. `Bksp` goes back to the song's. Changing the song's tempo moves every scene with it. |
| Repeat | Plays the whole scene this many times, 1 to 999. |
| Generators | The generators every clip of the scene runs, after each clip's own, edited as a clip's are. See [Generators](GENERATORS.md). |
| Launch together | For real-time playback only, on by default: when a clip above sends a start to any clip of this scene, every clip of the scene starts together. When off, each clip starts only when the clip directly above sends a start, and Arrange marks the scene with `┆` after its name. `Space` or `ENTER` toggles it. See [Playing Live](PLAYING_LIVE.md). |
| Ramp In, Ramp Out | On the Tempo Ramps tab, two columns that move the tempo gradually at the scene's start and end. See [Tempo Ramps](#tempo-ramps). |
| Velocity | On the Velocity tab, across its top: how loud every clip of the scene plays, 0% to 200%. Blank is 100%. See [Velocity and Velocity Ramps](#velocity-and-velocity-ramps). |
| Ramp In, Ramp Out | On the Velocity tab, two columns under the Velocity that fade the scene in from its start and out to its end. See [Velocity and Velocity Ramps](#velocity-and-velocity-ramps). |
| Density, Articulate | On the Shapes tab, columns each with a Start, End, Over and Then that shape every clip of the scene across the whole scene, unless a clip sets its own shape or a generator in its chains does. See [Shapes](generators/SHAPES.md). |

The page shows how long the scene lasts, and any problem, such as every clip
looping. Turning on a loop that leaves a scene with no clip that ends opens a
Scene loop errors dialog naming the scenes to fix, as does exporting while any
scene is in that state.

## Tempo Ramps

A band easing into a song, a DJ set creeping a few beats a minute faster over
ten minutes, a last chorus slowing to a stop: each is a tempo that moves
gradually. On the Tempo Ramps tab, Ramp In starts at the scene's first bar,
and Ramp Out is counted back from its last bar. Without a ramp, a scene plays
at one tempo throughout.

Each column, Ramp In and Ramp Out, holds Start, End and Over:

| Setting | What it does |
| --- | --- |
| Start | The percentage of the scene's tempo the ramp starts from, 10% to 400%, shown with the tempo it makes. The scene's tempo is the Tempo field's, or else the song's. Blank is 100%, the scene's tempo. |
| End | The percentage of the scene's tempo the ramp reaches. Blank is 100%. |
| Over | How many bars the ramp takes, 1 to 9999. Blank, there is no ramp. |

A ramp needs its bars and a start or an end; `Bksp` makes a field blank. The
tempo changes at every step, the set's step size, a sixteenth note unless
changed, so a ramp is a slope, never a stair of bars: a note mid-bar is
already a little faster than the one before, and a ramp of 1 BPM over 64 bars
is as smooth as one of 40 BPM over 2. A scene that repeats counts its bars
across all its repeats, so one ramp runs once through the whole scene. Where
the two ramps overlap, Ramp In wins. Between them the scene plays at its own
tempo, and neither changes anything after the scene: the next scene starts at
its own tempo, so a tempo that should stay where a ramp took it is set as the
next scene's Tempo.

In an example scenario, a song plays at 120 and a scene of 8 bars sets Ramp
In's Start to 50% and Over to 2, and Ramp Out's End to 75% and Over to 1. The
scene starts at 60, reaches 120 as bar 3 starts, plays bars 3 to 7 at 120,
and slows through bar 8 to end at 90. A first scene that builds slowly might
ramp from 50% to 100% over all its bars.

`examples/by_genre/electronic/minimal_techno.yml` climbs from 126 to 132
across its last five scenes, each scene's Tempo Ramp In taking all its bars to
reach the tempo the next scene starts at, and its last scene's Tempo Ramp Out
slows the final 2 bars to a stop.

The song's, each scene's and each clip's length on Arrange are measured
through the ramps, as are the MIDI files, the WAV file and real-time playback.
A Live set follows a ramp in Arrangement View only: see
[Exporting](EXPORTING.md#export-contents).

## Velocity and Velocity Ramps

A band plays a verse quietly and a chorus loudly, a song fades in from
nothing, a last chorus fades away. A scene's Velocity plays every note of the
scene at that percentage of its written velocity, so accents and soft notes
keep their proportions: 100% is as written, 50% half as hard, 0% as soft as a
note can be, and above 100% harder, each note stopping at the top MIDI
velocity.

Velocities stack: an instrument's, a track's, a scene's and a clip's each
scale what the one before gives, as faders on a mixer. In an example scenario,
a scene at 80% holds a clip at 50%, so the clip plays at 40% of what is
written; 0% anywhere is silence.

The two ramps are the fades. On the Velocity tab, Ramp In starts at the
scene's first bar and Ramp Out is counted back from its last. Each is a
percentage of the level the clip plays at, so a ramp from 0% to 100% fades in
from silence to that level, whatever it is.

Each column, Ramp In and Ramp Out, holds Start, End and Over:

| Setting | What it does |
| --- | --- |
| Start | The percentage of the level the ramp starts from, 0% to 200%. Blank is 100%, the level itself. |
| End | The percentage of the level the ramp reaches. Blank is 100%. |
| Over | How many bars the ramp takes, 1 to 9999. Blank, there is no ramp. |

A ramp needs its bars and a start or an end. Between the ramps the scene plays
at its Velocity; where they overlap, the ramp in wins. A scene that repeats
counts a ramp's bars across all its repeats, as a tempo ramp does.

In an example scenario, a scene of 8 bars has Velocity at 80%, Ramp In's Start
at 0% and Over at 2, and Ramp Out's End at 50% and Over at 1. The scene fades
in from silence to 80% across its first 2 bars, plays bars 3 to 7 at 80%, and
falls to 40%, half its 80%, through bar 8.

A clip has the same seven fields on its clip page. The clip's Velocity stacks
on the scene's, blank being 100%. Each ramp field a clip sets wins over the
scene's, since two fades together would fade twice, and a ramp field left
blank takes the scene's, shown as `50% (from scene)`. A clip's ramp with its
own bars counts them over the clip's own play: from where it starts, and back
from where it ends, which for a looping clip is the end of the scene.

A [Shapes](generators/SHAPES.md) generator's Swell, in a clip's chains, scales
the same notes again, on top of the scene's and the clip's velocity, so one
Shapes generator can add accents or a shape of its own to many clips.

In `examples/learning/14_bolero_swell.yml`, each scene's Velocity Ramp In
starts near where the scene before ended, for one long crescendo:

![A scene's Velocity tab, with its Velocity Ramp
In](screenshots/scene_swell.svg)

How loud a velocity sounds is up to the instrument: some synth presets ignore
velocity, and then none of this is heard.

## Section Shapes

The Scene page's sections shape every clip of the scene over its length. In
`examples/by_genre/electronic/edm_density.yml`, the intro's Density ramps from
25 to 100 across the scene, filling in to a build:

![A scene's Shapes tab, with its Density](screenshots/scene_density.svg)
