# Clips

A clip is one cell of Arrange: what one track plays during one scene. It does
not hold notes itself. It plays one or more patterns, and it decides how they
are played in this place, such as how many times, in which scale, how loud,
and through which generators. That split is what lets one bass pattern serve a
whole song, played quietly in the intro, in another scale in the
bridge and as an arpeggio in the chorus, because each of those is a different
clip of the same pattern and none of them changes its notes.

A clip's page is also where most writing happens, since it shows the notes of
its pattern and plays them as they will sound in the song.

![A clip's page](screenshots/clip_patterns.png)

## Clip Page

To open a clip, double click it on Arrange, or press `ENTER` on it. The page
shows the notes of the clip's first pattern, which are written and changed
here exactly as on a [pattern's own page](PATTERNS.md#pattern-page). Note
that the notes belong to the pattern, so a change is heard in every clip that
plays it. `L` plays the clip over and over as it sounds in its scene.

Everything that belongs to the clip alone is behind the buttons above the
notes:

| Button | What it is for |
| --- | --- |
| Clip settings | The clip's name, its scale and velocity, and how it repeats. See [Clip Settings](#clip-settings). |
| Fades | Fades the clip in and out. See [Fades](SCENES.md#fades). |
| Chords, Arp, Style, Timing | The clip's own [generators](GENERATORS.md), which change how its notes are played. One that is turned on here is used in place of the track's generator of the same kind. |

A drum voice's clip has no Chords or Style, and a drum kit's clip has only
Clip settings, Fades and Timing.

## Pattern Lists

A clip does not have to play a single pattern. It can play several in a row,
each a number of times, which is how a phrase longer than one pattern is built
from short pieces: a riff three times and then an answer, or three bars of a
beat and a fill. The patterns are listed above the notes in the order they
play, each with its count, such as `riff` `x3`.

| To | Do this |
| --- | --- |
| Show a pattern's notes | Click its name |
| Add a pattern | Click `+ Pattern`, and choose a pattern or make a new one |
| Set how often it plays | Click its count and type a number from 1 to 99, or press `[` and `]` on it |
| Change the order | Drag a name along the row |
| Remove a pattern | `Bksp` on its name. A clip needs at least one. |

The same pattern can be in the list more than once, so a riff, an answer and
the riff again need only two patterns.

## Clip Settings

![The window Clip settings](screenshots/clip_settings.png)

| Setting | What it does |
| --- | --- |
| Name | A name for the clip on Arrange. By default it is the pattern's name. |
| Scale | A scale for this clip, in place of the scene's. |
| Grab track | A track to take notes from. See [Grabbing Notes](#grabbing-notes). |
| Velocity | How loud the clip is, from 0% to 200%. See [Velocity](SCENES.md#velocity). |
| Repeat | How many times the clip plays its list of patterns, from 1 to 9999. After that it is silent until the scene ends. |
| Loop | Plays the clip until the scene ends. |
| Follow action | What happens after the clip in live playing. See [Follow Action](#follow-action). |
| Morph to, Morph direction | A pattern to change into. These show when Repeat is above 1. See [Morphing](#morphing). |

`Bksp` on a setting sets it back to its default.

Repeat and Loop decide how long the clip plays, and through it how long the
scene lasts ([Scene Length](SCENES.md#scene-length)). A drum beat that should
simply keep going for as long as the section lasts is a clip on Loop, and the
melody that defines how long the section is has a Repeat.

## Morphing

Morphing turns one pattern gradually into another over the repeats of a clip.
It suits music that develops slowly, where a beat or a bass line should arrive
somewhere new over sixteen bars without the listener hearing the moment it
changed. Give the clip a Repeat above 1, choose the pattern it should become
with Morph to, and with each repeat a little more of that pattern replaces the
first one. Morph direction chooses where the change begins, at the `left` end
of the pattern, at the `right` end or in the `middle`.

If the second pattern is shorter or longer than the clip, it is looped or cut
to fit, and CC values morph along with the notes. A morph can be heard in
`examples/learning/16_techno_morph.yml`.

## Grabbing Notes

Grabbing lets one track borrow its pitches from another while keeping a
rhythm of its own. A pad can then restate whatever note the bass is on, or a
stab can double the arpeggio's current note, and neither has to be rewritten
when the bass line changes.

1. Open the clip, and click [Advanced](PATTERNS.md#advanced) under its notes.
2. In the row Grab, turn on each step that should grab. A step with no note
   can grab too.
3. Click Clip settings, and choose the track to grab from with Grab track.

Each step that grabs plays the note that the other track started most
recently. That note is taken after the other track's generators have run, so
grabbing from an arpeggiated track takes the arpeggio's notes and not the
chord under it, and when the other track plays a plain chord the step takes
its root.

A grabbing step can have a chord of its own, which is then built on the note
it grabbed. When the bass plays D and the step's chord is minor seven, the
step plays D, F, A and C, so a pad can follow the bass with full chords.

Two tracks cannot grab from each other.

## Follow Action

In live playing, something has to happen when a clip has played all of its
repeats, and Follow action says what. Used well, it lets a song go on by itself for
a while: a fill that hands over to the next beat, or a column of clips that
steps down the song unattended. Exports ignore it,
since they play the scenes in order.

| Choice | What happens |
| --- | --- |
| "With Scene" | The clip below starts when the whole scene is done. |
| "Next" | The clip below starts as soon as this clip's repeats are done. |
| "Off" | Nothing starts, and the track is silent until something is launched. |

A new clip gets the Follow action that the
[Song Settings](MODEL.md#song-settings) name, so a song that should always
play one way needs it set only once.

A scene counts as done when every clip in it that does not loop has finished.
If the scene below has Launch together on, a follow action starts that whole
scene and stops everything above it, which keeps the sections of a song from
overlapping. [Playing Live](PLAYING_LIVE.md) has more on this.
