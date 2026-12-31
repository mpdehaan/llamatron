# Style

Style turns written chords into a part under the tune. In guitar mode
it plays chords and notes as a guitar would, with a guitarist's fingerings and
a rhythm of strums, mutes, bass notes and picked strings. In strum mode it
strums each chord as it is written. In keys/band mode it plays each chord in a
style that keyboard players and bands use, such as oom-pah, stride or a
walking bass line. In voice leading mode it plays each chord close to the one
before. Any instrument can play the result.

## Applying the Generator

Open [Style](../GENERATORS.md#using-a-generator) on a clip or a track, turn on
Enabled and choose a [Mode](#modes). In guitar mode, the boxes Chords and
Strokes each have a switch of their own, and choosing one of the
[Presets](#presets) turns on Enabled and both of them. Everything is off by
default. Write the chords in the clip, or let [Chords](CHORDS.md)
make them: Style plays what comes out of Chords, so with AutoChord on it plays
the chords made from your single notes, and with Follow Progression on it plays
the chords of the track you follow. A Style that is on in a clip plays in place
of the track's.

Open `examples/learning/21_guitarify.yml` to hear twenty guitar styles, listed
in [Settings by Genre](#settings-by-genre), and
`examples/learning/05_voice_leading.yml` to hear the same chords in root
position, inverted by hand and with voice leading.

## Modes

![The window Style of a track](../screenshots/style.png)

| Mode | What it does |
| --- | --- |
| guitar | Chooses fingerings with the settings of [Chords](#guitar-chords) and plays a rhythm with those of [Strokes](#guitar-strokes). Each has its own switch, and works without the other. |
| keys/band | Plays each chord in the chosen [Style](#keysband-styles) |
| strum | [Strums](#strum) each chord as it is written |
| voice leading | Plays each chord close to the one before. See [Voice Leading](#voice-leading). |

By default, the Mode is guitar. Change it with `[` and `]` on the Mode field.
The boxes under the Mode change with it.

## Presets

In guitar mode, Preset under the Mode sets the guitar up for a way of playing,
such as travis pick, gallop or four to the bar. Press `ENTER` on it to choose
one by name, type part of the name to narrow the list, or step through the
presets with `[` and `]`. `Ctrl+Z` takes back all of the presets stepped
through together.

The preset as written plays the notes and the chords as you wrote them, with
the switches of Chords and Strokes off. Every other preset turns both on. A
preset chosen while Enabled is off turns it on.

A preset writes the Bar. Many also set Tuning, Chord position, Strings played,
Single notes, Let ring, Spread and Fade to what suits the bar. The others, such
as chug, half notes and full scratch, do not change these, so a bar can be
tried with the sound that is already set. No preset changes any other setting,
so a Capo stays.

Change any of the settings afterward to make the part your own. Preset is then
blank, and names the preset again when the settings are back. The settings of
many presets are listed in [Settings by Genre](#settings-by-genre). The presets
dadgad strum and open d strum are open g strum in those tunings.

On the track of a Guitar, a preset with a tuning, such as open g strum, tunes
the Guitar itself, and one `Ctrl+Z` takes back the preset and the tuning. A
preset without a tuning of its own leaves the Guitar in the tuning it is in. A
Guitar in Bass mode is not offered the presets of open tunings.

## Keys/Band Styles

Choose a Style, then change any of the other settings to fit it to your song.
The list of styles has four parts: Keyboard, Bass, Horns and strings, and
Lead. Type part of a name to shorten it.

Figure length, Subdivision and Lead-in show what the chosen style does until
you set them. Settings that the chosen style does not use are gray.

Where a style strikes a chord, it plays every note that the chord has and no
other, so a chord written as C E G A is played with its A. A few styles, such as
shell voicing and funk stabs, play their own notes of the chord.

The box Chords sets how the chords themselves are played:

| Setting | What it does |
| --- | --- |
| Voice leading, Keep root in bass | The same as in [Voice Leading](#voice-leading). Off, every chord starts on its root. |

The box Style sets what is made of them:

| Setting | What it does |
| --- | --- |
| Style | The figure each chord becomes. Short beat chords is the default. |
| Figure length | How many bars the figure plays before it starts over: 1, 2 or 4. A figure of two or four bars can be cut short. For ostinato, this is how many of the clip's first bars repeat. |
| Lowest note, Highest note | The range of the figure. A note outside it moves by an octave or more. |
| Subdivision | The steps the figure plays in: eighths, sixteenths or triplets. In sixteenths, a figure of eighths plays twice as fast. |
| Lead-in | What the figure plays just before the root of the next chord: nothing, one note a half step or a scale step from it, or a run of two or three notes of the scale. |
| Follow by | For ostinato, how the first bars move to each chord. See [Follow Progression](CHORDS.md#follow-progression). |

Each chord of the clip becomes the figure, for as long as it lasts. A single
note plays as you wrote it, so you can put a lick between the chords: write a
bass's chord for three beats and a run on the fourth, and the walking bass
walks until your run and starts again with the next chord. Where the same
chord comes back after a lick, the figure continues from its place in the bar.

The figure sounds around the register of the written notes and as loud as the
loudest of them. It starts again at each bar line and at each change of chord.

The walking bass, the two-feel, the pumping eighths and the roots with runs
lead into the next chord's root, so they sound best over chords that change.
Low figures turn muddy below the C an octave under middle C. A keyboard figure
with a low root, such as stride or oom-pah, can clash with a bass part. Raise
Lowest note to move its low notes up an octave or more.

### Keyboard

| Style | What is heard |
| --- | --- |
| 3+3+2 | The triad on 1, the and of 2, and 4 |
| accented eighths | The triad on every eighth, loudest on 1 and 3, with soft offbeats |
| alberti bass | Lowest, highest, middle, highest note of the chord, in eighths |
| anticipated | The triad on 1 and on the and of 3 |
| arpeggio down | The chord's notes falling from the octave to the root, in eighths |
| arpeggio up | The chord's notes rising from the root to the octave, in eighths |
| arpeggio up and down | The chord's notes rising to the tenth and falling back, in eighths |
| beat 1 | A short triad on 1, then silence |
| boom-chick | The low root on 1, the triad on 2, the low fifth on 3, the triad on 4 |
| charleston | The triad on 1 for a beat and a half, then short on the and of 2 |
| chord and echo | The triad on 1, and softly again on the and of 3 |
| fifths and sixths | Root and fifth twice, root and sixth twice, in eighths |
| fourth to third | The chord on 1 with a fourth in place of its third, and with its third on 3 |
| funk stabs | The third and seventh together, very short, on three sixteenths of the bar |
| half notes | The triad on 1 and 3 |
| hammered eighths | The triad with the root doubled on top, struck on every eighth |
| high eighths | The triad an octave up on every eighth, louder on the beats |
| high whole notes | The triad an octave up, held for the bar |
| low beats, high offbeats | A soft root and third on every beat, and a short triad an octave up between the beats |
| neighbor chord | Over a low root, the triad on 1, the fourth and sixth in place of its third and fifth on the and of 2, and the triad again on 4 |
| octave walk | A two-bar bass walk in eighths, each note low and then an octave up |
| offbeat stabs | A short triad on the and of every beat |
| oom-pah | The low root on 1, the low fifth on 3, a short triad on every offbeat |
| ostinato | The clip's first bar, repeated under every later chord and moved onto it |
| quarter notes | The triad on every beat, louder on 1 and 3 |
| quarter-note chords | The triad on every beat, held, with the root an octave lower on 1 and 3 |
| rocking broken chord | The triad's lower two notes, then its fifth, in eighths, over a low root and fifth |
| rolling sixteenths | Lowest, middle, highest, middle note of the chord, in sixteenths |
| shell voicing | Root, third and seventh, held for the bar. The seventh is the one the key gives. |
| short beat chords | The triad and its octave together, short, on every beat |
| single notes | A riff of the root, its octave, the root, the third and the fifth, with a gap after beat 1 |
| sixteenth stabs | Short triads in sixteenths, grouped 3+3+2, twice a bar |
| split hands | The low root on 1 and 3, and the triad on 1, the and of 2, and 4 |
| stride | Low roots in octaves on 1, the triad on 2, low fifths in octaves on 3, the triad on 4, played straight |
| triplet chords | The triad on every triplet, louder on 2 and 4 |
| whole notes | The triad, held for the bar |
| wide arpeggio | Root, fifth, octave, tenth and back, in triplets |
| with chord answer | A riff of the root and its octave, and the triad on the and of 4 |

### Bass

| Style | What is heard |
| --- | --- |
| 3+3+2 | The root on 1, the fifth on the and of 2 and on 4 |
| accented eighths | The root on every eighth, louder on 1 and 3 |
| after the kick | The root on the three sixteenths after each beat, and nothing on the beat |
| anticipated bass | Nothing on 1, the fifth on the and of 2, and the octave on 4 |
| ascending quarters | Root, third, fifth, sixth |
| ballad | The root on 1 and 3, then the third and the fifth in eighths |
| descending quarters | Octave, lowered seventh, sixth, fifth |
| dotted quarters | The root on 1 and the fifth on 3, each a beat and a half long |
| eighths up and down | Root, third, fifth, sixth, octave and back, in eighths |
| eighths with octave | The root on every eighth, but its octave on 4 |
| even octaves | The root and its octave by turns, in even eighths |
| funk | The root on 1 and the and of 2, its octave on 3, the fifth on the and of 4 |
| gallop | An eighth and two sixteenths on the root, on every beat |
| half notes | The root on 1, the fifth on 3 |
| locked to kick | The root on 1, the and of 2, and 3 |
| low whole notes | The root an octave lower, held for the bar |
| octave bass | The root on each beat and its octave, short, on each offbeat |
| octave riff | The root on 1, its octave on the and of 2, the lowered seventh on 3, the fifth on 4 |
| offbeat eighths | The root, short, on the and of every beat |
| pumping eighths | The root on every eighth, the last before a new chord a half step from its root |
| quarter notes | The root on every beat, louder on 1 and 3 |
| rising to octave | The root, then the fifth on 3 and 4, then the octave on the and of 4 |
| root, fifth, sixth | The root, the fifth on 3, the sixth on 4, then the fifth |
| roots with runs | The root held, then a run along the scale into the next chord |
| run in bar 4 | The half notes for three bars, then root, third, fifth and sixth in the fourth |
| sixteenths | The root on every sixteenth, louder on the beats |
| sixteenths with octaves | Sixteenths on the root, an octave up for the second half of 2 and of 4 |
| triplet walk | Root, third, fifth and sixth, each struck again on the last triplet of its beat |
| two-bar funk | The root on 1, then octave, lowered seventh and fifth late in the bar, with soft roots in the second bar |
| two-bar walk | Root, third, fifth, sixth, then lowered seventh, sixth, fifth, third, in quarters |
| two-bar walk in eighths | The two-bar walk with every note struck twice |
| two-feel | The root on 1 and the fifth below on 3 in half notes, with a pickup on 4 into the next root |
| up to fifth | The root twice, the third, the fifth on 3, the sixth, the fifth |
| up to octave | The root, the fifth, the sixth, the octave on 3, the sixth, the fifth |
| walking bass | Root, third, fifth and sixth in quarters, the last beat before a new chord a half step from its root |
| whole notes | The root, held for the bar |
| with pickups | The dotted quarters, with a soft repeat on the and of 2 and of 4 |

In a line, the sixth or the lowered seventh changes to a note of the chord
where it would clash with one. Over a major seventh chord, a line plays the
major seventh.

### Horns and Strings

| Style | What is heard |
| --- | --- |
| background riff | The triad on the and of 1, then held from 2 |
| call and response | Nothing for two beats, then the triad on 3, the and of 3, and 4 |
| high note | The root alone, two octaves up, held for the bar |
| high octaves | The root and its octave, an octave above the chord, held for the bar |
| into beat 3 | The triad on the and of 2 and on 3 |
| into beat 4 | The triad an octave up on the and of 3 and on 4 |
| repeated 3+3+2 | The triad in short eighths, louder on 1, the and of 2, and 4 |
| root and fifth | The root and its fifth, held for the bar |
| two-bar riff | Fifth, sixth and octave, then sixth and fifth in the second bar |
| two-bar stabs | The triad short on 1 and the and of 2, then on the and of 2 and of 4 in the second bar |

### Lead

| Style | What is heard |
| --- | --- |
| end of phrase | The octave on 4 |
| falling | The octave on 3, the fifth on 4 |
| rising | The fifth on 3, the octave on 4 |
| short pickup | The fifth and the sixth in eighths from 3, the octave on 4 |

## Strum

In strum mode, the box Chords has the switch and the settings of
[Voice Leading](#voice-leading), and the box Strokes sets how each chord is
strummed:

| Setting | What it does |
| --- | --- |
| Direction | "by the beat" strums down on beats and up between them, and is the default. "down", "up" and "down up" are the others. |
| Spread, Fade, Loose timing, Upstroke strings | The same as for a guitar's [Strokes](#guitar-strokes) |

A Style in strum mode strums a clip after every other generator has played. Single notes are not strummed.

## Voice Leading

Chords in root position jump. With voice leading, the first chord plays as
written, and each one after uses the inversion and octave that moves its notes
least. After C, G plays with its B at the bottom. Single notes do not change.

The mode voice leading does only this. In the modes strum and keys/band, turn
on Voice leading in the box Chords, which is off by default.

| Setting | What it does |
| --- | --- |
| Lowest note, Highest note | The range that the chords are played in. A note outside it moves by an octave or more. |
| Keep root in bass | Leaves the lowest note of each chord where it is and moves only the notes above it. It is off by default. |

## Guitar: Chords

These settings choose notes that a hand can play, one on each string. C, E and
G become the open C chord, C E G C E. With this box off, the chords have the
notes that you wrote.

| Setting | What it does |
| --- | --- |
| Tuning | Standard, half step down, whole step down, drop D, drop C sharp, drop C, open G, open D, open E or DADGAD. See [Tuning on a Guitar](#tuning-on-a-guitar). |
| Capo | The fret of a capo |
| Chord position | Where the hand is as it shapes a chord. "open" uses open strings and the first three frets. A number from 1 to 12 uses that fret and the three above. |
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

The track's Style has no Tuning on a track of the Guitar: it plays in
the Tuning of the Guitar's Hardware tab, and its shapes change with it.

A clip's own Style has a Tuning, which shows the Guitar's, such as
"standard (from Guitar)", until you choose another. The clip is then played on
strings tuned that way, its chords and the tune written in it alike: in drop D
the lowest string sounds an open D. The next clip is in the Guitar's tuning
again. A string that still rings where one clip ends rings on at its pitch.

## Guitar: Strokes

These settings play a bar of strokes over and over on the chords of the clip. A
chord that no stroke falls on is struck once, where it starts, with the bar's
next stroke. Where the bar has a muted bass as a new chord starts, the whole
chord is struck there, so that every change of chord is heard. C to F in a
gallop is the C chord, muted notes, the F chord, muted notes. A bar that only
picks single strings begins again on each new chord, so that its bass note is
heard. With this box off, each chord sounds once, for as long as it was written.

Single notes between the chords are not strummed. Each plays where you wrote
it, for as long as you wrote it, so you can write a tune, a fill or a riff
between chords. The cell that a note starts in sets its accent, whether it is
picked down or up, and whether it is muted. While a single note sounds, a
chord ringing under it is strummed on the other strings. Single notes under
[Chords](#guitar-chords) makes chords of them, which are strummed.

| Setting | What it does |
| --- | --- |
| Bar | The rhythm, written in the [bar editor](#bar-editor) |
| Let ring | Lets strings ring until they are played again or the chord ends. When it is off, every string stops at the next stroke. |
| Spread | The time between strings in a strum, in milliseconds |
| Fade | How much quieter the last string is, up to 50% |
| Loose timing | How much the timing varies, up to 50% |
| Upstroke strings | How many strings an upstroke plays, or "all" |
| Approach | Slides into each new chord. "off", "from below" or "from above". |

## Bar Editor

A bar is a row of 1 to 32 cells, each with its stroke and an accent, all of
one length. Cells without an accent play softer than accented ones. An upstroke
is played a little lighter than a downstroke.

Press `ENTER` on Bar, or double click it, to edit the bar on a page of its
own. It opens on the bar the Style plays, which by default is a folk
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
| string 1 to string 6 | `1` to `6` | One string, counted from the highest |
| sixth | `S` | Every string, low to high, the chord's fifth raised to its sixth |

The ready-made bars are the bars of the [presets](#presets), by name. Choosing
one replaces the bar and changes no other setting. For a rolled chord, use roll
up or roll down with Let ring on.

## Settings by Genre

These are the examples in `examples/learning/21_guitarify.yml`, one to a
scene after the first, which strums the chords as written. Settings not
listed are at their defaults.

| Genre | Example Name | Guitar | BPM | Preset | Chords | Strokes |
| --- | --- | --- | --- | --- | --- | --- |
| country | porch | steel | 100 | boom-chick | | Bar: boom-chick, 8 cells of 1/8 |
| country | thumb and fingers | steel | 92 | travis pick | | Bar: travis pick, 8 cells of 1/8<br>Let ring: on |
| bluegrass | crosspick | steel | 121 | crosspick | | Bar: crosspick, 8 cells of 1/8<br>Let ring: on |
| jazz | four to the bar | jazz | 127 | four to the bar | Chord position: fret 3<br>Strings played: 4 | Bar: four to the bar, 4 cells of 1/4<br>Spread: 4 ms |
| blues | open g | steel | 81 | open g strum | Tuning: open G | Bar: folk strum, 8 cells of 1/8<br>Let ring: on<br>Spread: 14 ms |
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
