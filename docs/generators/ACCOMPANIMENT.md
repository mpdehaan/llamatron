# Accompaniment

Accompaniment turns written chords into a part under the tune. In guitar mode
it plays chords and notes as a guitar would, with a guitarist's fingerings and
a rhythm of strums, mutes, bass notes and picked strings. In strum mode it
strums each chord as it is written. In keys/band mode it plays each chord in a
style that keyboard players and bands use, such as oom-pah, stride or a
walking bass line. Any instrument can play the result.

## Applying the Generator

Turn on the Accompaniment tab of a clip or a track, or add an Accompaniment to
its Generators field. Write the chords in the clip, or put a [Chords](CHORDS.md)
progression before it to play a whole song from one written chord.

On a track that plays the built-in [Guitar](../synths/oscillators/GUITAR.md),
the track's Accompaniment is always on, with no switch, and starts on the
preset [as written](#presets). Its settings are also on the Guitar's page, on
the Style tab, under Playing style. Change them in either place. A clip can
still turn on its own Accompaniment, which then plays in place of the track's.

Chords from names another track whose chords the Accompaniment follows, in
guitar and keys/band mode. A chord in the clip then plays as the other track's
chord, and a single note plays as you wrote it. If the clip has any chord in
it, its chords say where the Accompaniment plays, and its rests are silent. If
the clip has no chord, only single notes or nothing at all, the Accompaniment
plays wherever nothing is written while a chord of the other track is down: a
guitar strums that chord with its bar, and a keys/band style plays its figure.
So an empty bass clip set to a walking bass walks through the chords of the
track it follows, and a guitar clip with only a lick in it is strummed around
the lick. The notes of an empty clip start at the pitch of the followed
track's first note.

Open `examples/learning/21_guitarify.yml` to hear twenty guitar styles, listed
in [Settings by Genre](#settings-by-genre).

## Modes

![The Accompaniment tab of a track](../screenshots/accompaniment.png)

| Mode | What it does |
| --- | --- |
| guitar | Chooses fingerings with the settings of [Style: Chords](#style-chords) and plays a rhythm with those of [Style: Strokes](#style-strokes). Either can be turned off. |
| keys/band | Plays each chord in the chosen [Style](#keysband-styles) |
| strum | [Strums](#style-strum) each chord as it is written |

By default, the Mode is guitar. Change it with `[` and `]` on the Mode field
of the Accompaniment's page or tab. The settings under the Mode change with
it. In guitar mode they are in two columns, Style: Chords and Style: Strokes.

## Presets

In guitar mode, Preset under the Mode sets the guitar up for a way of playing,
such as travis pick, gallop or four to the bar. Press `ENTER` on it to choose
one by name, type part of the name to narrow the list, or step through the
presets with `[` and `]`. `Ctrl+Z` takes back all of the presets stepped
through together.

The preset as written plays the notes and the chords as you wrote them, with
Shape chords and Play strokes off. Every other preset turns both on.

A preset writes the Bar. Most also set Tuning, Chord position, Strings played,
Single notes, Let ring, Spread and Fade to what suits the bar. These set none
of them: chug, disco, five beat, four stomps, offbeat stabs, pedal riff, power
groove, roll down, slow pick, and strum and click. No preset changes any other
setting, so a Capo or a track in Chords from stays.

Change any of the settings afterward to make the part your own. Preset is then
blank, and names the preset again when the settings are back. The settings of
most presets are listed in [Settings by Genre](#settings-by-genre). DADGAD
strum and open D strum are open G strum in those tunings.

On the track of a Guitar, a preset with a tuning, such as open G strum, tunes
the Guitar itself, and one `Ctrl+Z` takes back the preset and the tuning. A
preset without a tuning of its own leaves the Guitar in the tuning it is in. A
Guitar in Bass mode is not offered the presets of open tunings.

## Keys/Band Styles

| Setting | What it does |
| --- | --- |
| Style | The figure each chord becomes. Short beat chords is the default. |
| Chords from | A track whose chords the figure follows. With none, the figure follows the clip's own chords. |

Each chord of the clip becomes the figure, for as long as it lasts. A single
note plays as you wrote it, so you can put a lick between the chords: write a
bass's chord for three beats and a run on the fourth, and the walking bass
walks until your run and starts again with the next chord. Where the same
chord comes back after a lick, the figure continues from its place in the bar.
With Chords from set, you can write only the licks and no chord, and the
figure comes back on the next beat after each.

The figure sounds around the register of the written notes and as loud as the
loudest of them. It starts again at each bar line and at each change of chord.

| Style | What is heard |
| --- | --- |
| alberti bass | Lowest, highest, middle, highest note of the chord, in eighths |
| arpeggio down | The chord's notes falling from the octave to the root, in eighths |
| arpeggio up | The chord's notes rising from the root to the octave, in eighths |
| arpeggio up and down | The chord's notes rising to the tenth and falling back, in eighths |
| boom-chick | The low root on 1, the triad on 2, the low fifth on 3, the triad on 4 |
| hammered eighths | The triad with the root doubled on top, struck on every eighth |
| octave bass | The root on each beat and its octave, short, on each offbeat |
| oom-pah | The low root on 1, the low fifth on 3, a short triad on every offbeat |
| ostinato | The clip's first bar, repeated under every later chord and moved onto it |
| pumping eighths | The root on every eighth, the last before a new chord a half step from its root |
| quarter-note chords | The triad on every beat, held, with the root an octave lower on 1 and 3 |
| rocking broken chord | The triad's lower two notes, then its fifth, in eighths, over a low root and fifth |
| shell voicing | Root, third and seventh, held for the bar. The seventh is the one the key gives. |
| short beat chords | The triad and its octave together, short, on every beat |
| stride | Low roots in octaves on 1, the triad on 2, low fifths in octaves on 3, the triad on 4, played straight |
| two-feel | The root on 1 and the fifth below on 3 in half notes, with a pickup on 4 into the next root |
| walking bass | Root, third, fifth and sixth in quarters, the last beat before a new chord a half step from its root |

The walking bass, the two-feel and the pumping eighths lead into the next
chord's root, so they sound best over chords that change. Low figures turn
muddy below the C an octave under middle C. A keyboard figure with a low root,
such as stride or oom-pah, can clash with a bass part playing something else.

## Style: Strum

| Setting | What it does |
| --- | --- |
| Direction | "by the beat" strums down on beats and up between them, and is the default. "down", "up" and "down up" are the others. |
| Spread, Fade, Loose timing, Upstroke strings, Restart | The same as for [Style: Strokes](#style-strokes) |

The last Accompaniment in strum mode on a clip strums it, after every other
generator has played. Single notes are not strummed.

## Style: Chords

These settings choose notes that a hand can play, one on each string. C, E and
G become the open C chord, C E G C E.

| Setting | What it does |
| --- | --- |
| Chords from | A track whose chords the guitar plays. Each chord of the clip is moved onto the chord heard under it before it is fingered. With none, the clip's own chords are played. |
| Shape chords | Turns the fingerings on or off |
| Tuning | Standard, half step down, whole step down, drop D, drop C sharp, drop C, open G, open D, open E or DADGAD. See [Tuning on a Guitar](#tuning-on-a-guitar). |
| Chord position | Where the hand is as it shapes a chord. "open" uses open strings and the first three frets. A number from 1 to 12 uses that fret and the three above. |
| Capo | The fret of a capo |
| Strings played | How many strings are played, from 3 to 6, counted from the highest |
| Single notes | What to do with a step of one note. "leave", "power chord", "scale chord", "octave", "third above" or "double stop", which adds the note a fourth below. |
| Color | How chords are voiced. "as written", "add 9", "sus 2", "sus 4" or "no third". |

With too few strings for a chord, the fifth is left out first.

On a track of the built-in Guitar there are two positions. Chord position is
the hand's place for the chords that the style shapes. The Guitar's own
[Position](../synths/oscillators/GUITAR.md#where-each-note-is-played) is its
place for the notes that you write by hand. So a guitar can strum open chords
and play a tune around the fifth fret between them.

### Tuning on a Guitar

The track's Accompaniment has no Tuning on a track of the Guitar: it plays in
the Tuning of the Guitar's Hardware tab, and its shapes change with it.

A clip's own Accompaniment has a Tuning, which shows the Guitar's, such as
"standard (from Guitar)", until you choose another. The clip is then played on
strings tuned that way, its chords and the tune written in it alike: in drop D
the lowest string sounds an open D. The next clip is in the Guitar's tuning
again. A string that still rings where one clip ends rings on at its pitch.

## Style: Strokes

These settings play a bar of strokes over and over on the chords of the clip. A
chord that no stroke falls on is struck once, where it starts, with the bar's
next stroke.

Single notes between the chords are not strummed. Each plays where you wrote
it, for as long as you wrote it, so you can write a tune, a fill or a riff
between chords. The cell that a note starts in sets its accent, whether it is
picked down or up, and whether it is muted. While a single note sounds, a
chord ringing under it is strummed on the other strings. Single notes under
[Style: Chords](#style-chords) makes chords of them, which are strummed.

| Setting | What it does |
| --- | --- |
| Play strokes | Turns the strokes on or off |
| Bar | The rhythm, written in the [bar editor](#bar-editor) |
| Let ring | Lets strings ring until they are played again or the chord ends. When it is off, every string stops at the next stroke. |
| Spread | The time between strings in a strum, in milliseconds |
| Fade | How much quieter the last string is, up to 50% |
| Loose timing | How much the timing varies, up to 50% |
| Upstroke strings | How many strings an upstroke plays, or "all" |
| Approach | Slides into each new chord. "off", "from below" or "from above". |
| Restart | When the bar starts over, and in strum mode when the strums' count of downs and ups starts over. See [Restart](../GENERATORS.md#restart). |

## Bar Editor

A bar is a row of 1 to 32 cells, each with its stroke and an accent, all of
one length. Cells without an accent play softer than accented ones. An upstroke
is played a little lighter than a downstroke.

Press `ENTER` on Bar, or double click it, to edit the bar on a page of its
own. It opens on the bar the Accompaniment plays, which by default is a folk
strum. The page names the cells' length, and the line under it the cursor's
cell, such as `cell 3: down, accented`. The cells' numbers stand over a Stroke
row of the strokes' marks and an Accent row. `ESC` goes back.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the cells |
| `[`, `]` | Step the cell's stroke through the strokes below |
| `Space` or `ENTER` | Accents the cell, or takes its accent off. A click on the cursor's cell does the same. |
| `I` | Inserts a cell that plays nothing |
| `D` | Removes a cell, never the last |
| `S` | Cell length: makes the cells the next length of 1/4, 1/8, 1/16, 1/12 and 1/32, after the last the first |
| `R` | Ready-made bar: chooses a ready-made bar from a list, marked on the one the bar plays, and writes its strokes, accents and length |

Each edit is one undo step.

| Stroke | Drawn | What plays |
| --- | :---: | --- |
| nothing | `—` | Nothing new. Ringing strings continue. |
| down | `↓` | Every string, low to high |
| up | `↑` | The top strings, high to low |
| mute | `x` | Every string, short and quiet |
| stab | `!` | Every string, loud and cut short |
| bass | `B` | The lowest string |
| muted bass | `b` | The lowest string, short and softer |
| alt bass | `A` | The chord's fifth, or the second lowest string |
| squeal | `^` | A short, loud note two octaves above the lowest; on the [Guitar](../synths/oscillators/GUITAR.md#techniques), a pinched harmonic at the lowest note's fret |
| string 1 to string 4 | `1` to `4` | One string, counted from the highest |

The ready-made bars are the bars of the [presets](#presets), by name. Choosing
one replaces the bar and changes no other setting. For a rolled chord, use roll
up or roll down with Let ring on.

## Settings by Genre

These are the examples in `examples/learning/21_guitarify.yml`, one to a
scene after the first, which strums the chords as written. Settings not
listed are at their defaults.

| Genre | Example Name | Guitar | BPM | Preset | Style: Chords | Style: Strokes |
| --- | --- | --- | --- | --- | --- | --- |
| country | porch | steel | 100 | boom-chick | | Bar: boom-chick, 8 cells of 1/8 |
| country | thumb and fingers | steel | 92 | travis pick | | Bar: travis pick, 8 cells of 1/8<br>Let ring: on |
| bluegrass | crosspick | steel | 121 | crosspick | | Bar: crosspick, 8 cells of 1/8<br>Let ring: on |
| jazz | four to the bar | jazz | 127 | four to the bar | Chord position: fret 3<br>Strings played: 4 | Bar: four to the bar, 4 cells of 1/4<br>Spread: 4 ms |
| blues | open g | steel | 81 | open G strum | Tuning: open G | Bar: folk strum, 8 cells of 1/8<br>Let ring: on<br>Spread: 14 ms |
| rock and roll | backbeat eighths | clean | 146 | backbeat eighths | Single notes: power chord | Bar: backbeat eighths, 8 cells of 1/8<br>Spread: 2 ms |
| surf | tremolo | clean | 144 | tremolo | Chord position: fret 5 | Bar: tremolo, 16 cells of 1/16 |
| folk | campfire | steel | 92 | folk strum | | Bar: folk strum, 8 cells of 1/8 |
| folk rock | chime | clean | 112 | chime | | Bar: chime, 8 cells of 1/8<br>Let ring: on |
| soul | backbeat | clean | 100 | backbeat | Chord position: fret 4<br>Strings played: 4 | Bar: backbeat, 8 cells of 1/8<br>Spread: 3 ms |
| funk | scratch | muted | 96 | scratch | Chord position: fret 6<br>Strings played: 4 | Bar: scratch, 16 cells of 1/16<br>Spread: 2 ms |
| singer-songwriter | harp | nylon | 77 | roll up | | Bar: roll up, 8 cells of 1/8<br>Let ring: on |
| hard rock | arena | overdriven | 115 | arena | Single notes: power chord | Bar: arena, 8 cells of 1/8<br>Let ring: on<br>Spread: 2 ms |
| punk | three chords loud | distortion | 177 | all down | Single notes: power chord | Bar: all down, 8 cells of 1/8<br>Spread: 2 ms<br>Fade: 0 |
| metal | gallop | distortion | 144 | gallop | Single notes: power chord | Bar: gallop, 16 cells of 1/16<br>Spread: 2 ms<br>Fade: 0 |
| metal | thrash | distortion | 183 | thrash | Single notes: power chord | Bar: thrash, 16 cells of 1/16<br>Spread: 2 ms<br>Fade: 0 |
| metal | low and slow | distortion | 67 | whole notes | Tuning: drop D<br>Single notes: power chord | Bar: whole notes, 4 cells of 1/4<br>Let ring: on<br>Spread: 2 ms<br>Fade: 0 |
| alternative | quiet loud | overdriven | 106 | pick, then strum | | Bar: pick, then strum, 32 cells of 1/8<br>Let ring: on |
| blues | shuffle | clean | 115 | shuffle | Strings played: 4 | Bar: shuffle, 12 cells of 1/12<br>Spread: 4 ms |
| finale | last chord | steel | 88 | | | Bar: custom, 32 cells of 1/8<br>Let ring: on |

A bar listed as custom was written in the bar editor, and is no preset's.
